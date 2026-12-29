use geo::{Contains, LineString, Point, Polygon};
use rstar::{AABB, RTree, RTreeObject};
use sqlx::{PgPool, Row};
use std::collections::HashMap;

pub struct IndexedLandmark {
    pub id: String,
    pub city_id: String,
    pub lat: f64,
    pub lon: f64,
}

impl RTreeObject for IndexedLandmark {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_point([self.lon, self.lat])
    }
}

pub struct IndexedTerritory {
    pub id: String,
    pub city_id: String,
    pub name: String,
    pub polygon: Polygon<f64>,
    pub bbox: AABB<[f64; 2]>,
}

impl RTreeObject for IndexedTerritory {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        self.bbox
    }
}

pub struct SpatialIndex {
    landmark_tree: RTree<IndexedLandmark>,
    territory_tree: RTree<IndexedTerritory>,
    pub territories_meta: Vec<(String, String, String)>,
}

impl SpatialIndex {
    pub async fn load_from_db(db: &PgPool) -> (Self, HashMap<String, Option<String>>) {
        let lm_rows = sqlx::query("SELECT id, city_id, lat, lon FROM landmarks")
            .fetch_all(db)
            .await
            .unwrap_or_default();

        let landmarks: Vec<IndexedLandmark> = lm_rows
            .into_iter()
            .map(|r| IndexedLandmark {
                id: r.get("id"),
                city_id: r.get("city_id"),
                lat: r.get("lat"),
                lon: r.get("lon"),
            })
            .collect();

        let t_rows = sqlx::query(
            "SELECT id, city_id, name, polygon_geojson, owner_team_id FROM territories",
        )
        .fetch_all(db)
        .await
        .unwrap_or_default();

        let mut territories = Vec::new();
        let mut territories_meta = Vec::new();
        let mut owners = HashMap::new();

        for r in t_rows {
            let id: String = r.get("id");
            let city_id: String = r.get("city_id");
            let name: String = r.get("name");
            let owner: Option<String> = r.get("owner_team_id");
            let geojson: serde_json::Value = r.get("polygon_geojson");

            owners.insert(id.clone(), owner);

            if let Some(poly) = parse_geojson_polygon(&geojson) {
                if let Some(bbox) = polygon_bbox(&poly) {
                    territories_meta.push((id.clone(), city_id.clone(), name.clone()));
                    territories.push(IndexedTerritory {
                        id,
                        city_id,
                        name,
                        polygon: poly,
                        bbox,
                    });
                }
            }
        }

        let index = Self {
            landmark_tree: RTree::bulk_load(landmarks),
            territory_tree: RTree::bulk_load(territories),
            territories_meta,
        };

        (index, owners)
    }

    pub fn landmarks_within_50m(&self, city_id: &str, lat: f64, lon: f64) -> Vec<&str> {
        let search_box =
            AABB::from_corners([lon - 0.0008, lat - 0.0006], [lon + 0.0008, lat + 0.0006]);
        self.landmark_tree
            .locate_in_envelope(&search_box)
            .filter(|lm| {
                lm.city_id == city_id && haversine_meters(lat, lon, lm.lat, lm.lon) < 50.0
            })
            .map(|lm| lm.id.as_str())
            .collect()
    }

    pub fn find_territory(&self, city_id: &str, lat: f64, lon: f64) -> Option<(&str, &str)> {
        let pt_env = AABB::from_point([lon, lat]);
        let pt = Point::new(lon, lat);

        for t in self.territory_tree.locate_in_envelope_intersecting(&pt_env) {
            if t.city_id == city_id && t.polygon.contains(&pt) {
                return Some((t.id.as_str(), t.name.as_str()));
            }
        }
        None
    }
}

pub fn haversine_meters(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0_f64;
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().atan2((1.0 - a).sqrt())
}

pub fn resolve_territory_owner(
    counts: &HashMap<String, u32>,
    previous_owner: Option<&str>,
) -> Option<String> {
    let mut sorted: Vec<(&String, &u32)> = counts.iter().filter(|(_, c)| **c > 0).collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    match sorted.as_slice() {
        [] => previous_owner.map(str::to_string),
        [(top_team, _)] => Some((*top_team).clone()),
        [(top_team, top_c), (_, second_c), ..] => {
            if top_c > second_c {
                Some((*top_team).clone())
            } else {
                previous_owner.map(str::to_string)
            }
        }
    }
}

fn parse_geojson_polygon(val: &serde_json::Value) -> Option<Polygon<f64>> {
    let ring = val.get("coordinates")?.get(0)?.as_array()?;
    let mut pts = Vec::with_capacity(ring.len());
    for coord in ring {
        let lon = coord.get(0)?.as_f64()?;
        let lat = coord.get(1)?.as_f64()?;
        pts.push((lon, lat));
    }
    if pts.len() < 3 {
        return None;
    }
    Some(Polygon::new(LineString::from(pts), Vec::new()))
}

fn polygon_bbox(poly: &Polygon<f64>) -> Option<AABB<[f64; 2]>> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for c in poly.exterior().coords() {
        min_x = min_x.min(c.x);
        min_y = min_y.min(c.y);
        max_x = max_x.max(c.x);
        max_y = max_y.max(c.y);
    }

    if min_x.is_finite() {
        Some(AABB::from_corners([min_x, min_y], [max_x, max_y]))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haversine_50m_threshold() {
        let d_close = haversine_meters(41.9981, 21.4254, 41.9984, 21.4254);
        assert!(d_close < 50.0);

        let d_far = haversine_meters(41.9981, 21.4254, 41.9991, 21.4254);
        assert!(d_far > 50.0);
    }

    #[test]
    fn test_majority_and_tie_rules() {
        let empty = HashMap::new();
        assert_eq!(resolve_territory_owner(&empty, None), None);
        assert_eq!(
            resolve_territory_owner(&empty, Some("red")),
            Some("red".to_string())
        );

        let mut tie = HashMap::new();
        tie.insert("red".to_string(), 10);
        tie.insert("blue".to_string(), 10);
        assert_eq!(
            resolve_territory_owner(&tie, Some("green")),
            Some("green".to_string())
        );

        tie.insert("blue".to_string(), 11);
        assert_eq!(
            resolve_territory_owner(&tie, Some("green")),
            Some("blue".to_string())
        );
    }
}
