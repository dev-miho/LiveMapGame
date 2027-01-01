use serde::{Deserialize, Serialize};
use serde_json::json;
use shared::{LandmarkDTO, SeedMapBundleDTO, TerritoryMapDTO};
use sqlx::postgres::PgPoolOptions;
use std::{collections::HashMap, f64::consts::PI, fs, path::Path, time::Duration};

struct CitySpec {
    id: &'static str,
    min_lat: f64,
    min_lon: f64,
    max_lat: f64,
    max_lon: f64,
    max_seeds: usize,
    min_seed_dist: f64,
    max_landmarks: usize,
}

const CITIES: &[CitySpec] = &[
    CitySpec {
        id: "skopje",
        min_lat: 41.922,
        min_lon: 21.298,
        max_lat: 42.075,
        max_lon: 21.578,
        max_seeds: 38,
        min_seed_dist: 0.0042,
        max_landmarks: 70,
    },
    CitySpec {
        id: "bitola",
        min_lat: 40.992,
        min_lon: 21.288,
        max_lat: 41.066,
        max_lon: 21.382,
        max_seeds: 22,
        min_seed_dist: 0.0028,
        max_landmarks: 42,
    },
    CitySpec {
        id: "ohrid",
        min_lat: 41.080,
        min_lon: 20.768,
        max_lat: 41.158,
        max_lon: 20.848,
        max_seeds: 22,
        min_seed_dist: 0.0028,
        max_landmarks: 45,
    },
    CitySpec {
        id: "tetovo",
        min_lat: 41.974,
        min_lon: 20.922,
        max_lat: 42.040,
        max_lon: 21.018,
        max_seeds: 22,
        min_seed_dist: 0.0028,
        max_landmarks: 40,
    },
    CitySpec {
        id: "kumanovo",
        min_lat: 42.098,
        min_lon: 21.668,
        max_lat: 42.166,
        max_lon: 21.768,
        max_seeds: 22,
        min_seed_dist: 0.0028,
        max_landmarks: 40,
    },
];

#[derive(Deserialize)]
struct OverpassResponse {
    elements: Vec<OsmElement>,
}

#[derive(Deserialize)]
struct OsmElement {
    #[serde(rename = "type")]
    el_type: String,
    id: i64,
    lat: Option<f64>,
    lon: Option<f64>,
    #[serde(default)]
    tags: HashMap<String, String>,
    #[serde(default)]
    geometry: Vec<OsmCoord>,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
struct OsmCoord {
    lat: f64,
    lon: f64,
}

struct Seed {
    name: String,
    lat: f64,
    lon: f64,
    is_fallback: bool,
}

#[tokio::main]
async fn main() {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://game:gamepass@127.0.0.1:5432/livemap".to_string());

    let db_opt = match PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(2))
        .connect(&db_url)
        .await
    {
        Ok(pool) => {
            let _ = sqlx::migrate!("../../migrations").run(&pool).await;
            Some(pool)
        }
        Err(_) => {
            println!("Local Postgres not reachable on {db_url}; exporting JSON bundle directly.");
            None
        }
    };

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(50))
        .user_agent("finki-sda-live-map-game/1.0")
        .build()
        .unwrap();

    fs::create_dir_all("data/cities").unwrap();
    let only_city = std::env::args().nth(1);

    let existing_bundle: Option<SeedMapBundleDTO> = fs::read_to_string("data/cities/seed_map_data.json")
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok());

    let mut all_territories: Vec<TerritoryMapDTO> = Vec::new();
    let mut all_landmarks: Vec<LandmarkDTO> = Vec::new();

    for spec in CITIES {
        if let Some(ref filter) = only_city {
            if filter != "--export-only" && spec.id != filter {
                if let Some(ref prev) = existing_bundle {
                    all_territories.extend(
                        prev.territories
                            .iter()
                            .filter(|t| t.city_id == spec.id)
                            .cloned(),
                    );
                    all_landmarks.extend(
                        prev.landmarks
                            .iter()
                            .filter(|l| l.city_id == spec.id)
                            .cloned(),
                    );
                }
                continue;
            }
        }

        println!("Importing expanded OSM data for {}...", spec.id);
        let elements = fetch_city_osm(&client, spec).await;

        let mut primary_places: Vec<(String, f64, f64)> = Vec::new();
        let mut suburban_places: Vec<(String, f64, f64)> = Vec::new();
        let mut landmarks: Vec<LandmarkDTO> = Vec::new();
        let mut roads: Vec<Vec<[f64; 2]>> = Vec::new();

        for el in elements {
            let name = el
                .tags
                .get("name:en")
                .or_else(|| el.tags.get("name"))
                .cloned();

            if let Some(place) = el.tags.get("place") {
                if let (Some(lat), Some(lon), Some(n)) = (el.lat, el.lon, name.clone()) {
                    if ellipse_norm(spec, lat, lon) <= 0.92 {
                        match place.as_str() {
                            "suburb" | "quarter" | "neighbourhood" => {
                                primary_places.push((n, lat, lon));
                            }
                            "village" => {
                                suburban_places.push((n, lat, lon));
                            }
                            _ => {}
                        }
                    }
                }
            }

            let landmark_cat = if el.tags.contains_key("historic") {
                Some("monument")
            } else if el.tags.get("leisure").map(|v| v == "park").unwrap_or(false) {
                Some("park")
            } else if el
                .tags
                .get("tourism")
                .map(|v| matches!(v.as_str(), "attraction" | "museum" | "viewpoint"))
                .unwrap_or(false)
            {
                Some("attraction")
            } else {
                None
            };

            if let Some(cat) = landmark_cat {
                let coord = if let (Some(lat), Some(lon)) = (el.lat, el.lon) {
                    Some((lat, lon))
                } else if !el.geometry.is_empty() {
                    let n = el.geometry.len() as f64;
                    let lat = el.geometry.iter().map(|p| p.lat).sum::<f64>() / n;
                    let lon = el.geometry.iter().map(|p| p.lon).sum::<f64>() / n;
                    Some((lat, lon))
                } else {
                    None
                };

                if let Some((lat, lon)) = coord {
                    if landmarks.len() < spec.max_landmarks && ellipse_norm(spec, lat, lon) <= 0.95 {
                        let too_close = landmarks
                            .iter()
                            .any(|l| (l.lat - lat).abs() < 0.0022 && (l.lon - lon).abs() < 0.0025);
                        if !too_close {
                            let lm_name =
                                name.unwrap_or_else(|| format!("{} #{}", cat, el.id % 1000));
                            let lm_id = format!("{}-lm-{}", spec.id, el.id);
                            landmarks.push(LandmarkDTO {
                                id: lm_id,
                                city_id: spec.id.to_string(),
                                name: lm_name,
                                category: cat.to_string(),
                                lat,
                                lon,
                                is_generated_fallback: false,
                            });
                        }
                    }
                }
            }

            if el.el_type == "way" && el.tags.contains_key("highway") && el.geometry.len() >= 2 {
                let line: Vec<[f64; 2]> = el
                    .geometry
                    .iter()
                    .filter(|p| ellipse_norm(spec, p.lat, p.lon) <= 1.02)
                    .map(|p| [p.lat, p.lon])
                    .collect();
                if line.len() >= 2 {
                    roads.push(line);
                }
            }
        }

        let mut seeds: Vec<Seed> = Vec::new();
        for (n, lat, lon) in primary_places.into_iter().chain(suburban_places.into_iter()) {
            if seeds.len() >= spec.max_seeds {
                break;
            }
            let too_close = seeds.iter().any(|s| {
                (s.lat - lat).abs() < spec.min_seed_dist
                    && (s.lon - lon).abs() < spec.min_seed_dist * 1.25
            });
            if !too_close {
                seeds.push(Seed {
                    name: n,
                    lat,
                    lon,
                    is_fallback: false,
                });
            }
        }

        if seeds.len() < 10 {
            let rows = 4;
            let cols = 4;
            for r in 0..rows {
                for c in 0..cols {
                    let lat = spec.min_lat
                        + (r as f64 + 0.5) * (spec.max_lat - spec.min_lat) / rows as f64;
                    let lon = spec.min_lon
                        + (c as f64 + 0.5) * (spec.max_lon - spec.min_lon) / cols as f64;
                    if ellipse_norm(spec, lat, lon) > 0.88 {
                        continue;
                    }
                    let too_close = seeds
                        .iter()
                        .any(|s| (s.lat - lat).abs() < 0.004 && (s.lon - lon).abs() < 0.005);
                    if !too_close && seeds.len() < spec.max_seeds {
                        seeds.push(Seed {
                            name: format!("Zone {}-{}", r + 1, c + 1),
                            lat,
                            lon,
                            is_fallback: true,
                        });
                    }
                }
            }
        }

        let mut fb_idx = 1;
        while landmarks.len() < 16 {
            let s = &seeds[landmarks.len() % seeds.len()];
            let lat = s.lat + ((fb_idx as f64 * 0.0013) % 0.004) - 0.002;
            let lon = s.lon + ((fb_idx as f64 * 0.0017) % 0.004) - 0.002;
            landmarks.push(LandmarkDTO {
                id: format!("{}-fb-lm-{}", spec.id, fb_idx),
                city_id: spec.id.to_string(),
                name: format!("{} Landmark {}", s.name, fb_idx),
                category: "simulated".to_string(),
                lat,
                lon,
                is_generated_fallback: true,
            });
            fb_idx += 1;
        }

        if roads.is_empty() {
            for s in &seeds {
                roads.push(vec![[s.lat - 0.004, s.lon], [s.lat + 0.004, s.lon]]);
                roads.push(vec![[s.lat, s.lon - 0.005], [s.lat, s.lon + 0.005]]);
            }
        }

        let roads_path = Path::new("data/cities").join(format!("{}_roads.json", spec.id));
        fs::write(&roads_path, serde_json::to_string(&roads).unwrap()).unwrap();

        let polys = build_voronoi_polygons(spec, &seeds);
        let mut city_territories = Vec::with_capacity(seeds.len());
        for (idx, (seed, ring)) in seeds.iter().zip(polys.into_iter()).enumerate() {
            let tid = format!("{}-t-{}", spec.id, idx + 1);
            let geojson = json!({
                "type": "Polygon",
                "coordinates": [ring]
            });
            city_territories.push(TerritoryMapDTO {
                id: tid,
                city_id: spec.id.to_string(),
                name: seed.name.clone(),
                is_generated_fallback: seed.is_fallback,
                polygon_geojson: geojson,
                owner_team_id: None,
            });
        }

        if let Some(ref db) = db_opt {
            sqlx::query("DELETE FROM territories WHERE city_id = $1")
                .bind(spec.id)
                .execute(db)
                .await
                .unwrap();
            sqlx::query("DELETE FROM landmarks WHERE city_id = $1")
                .bind(spec.id)
                .execute(db)
                .await
                .unwrap();

            for t in &city_territories {
                sqlx::query(
                    "INSERT INTO territories (id, city_id, name, is_generated_fallback, polygon_geojson) VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(&t.id)
                .bind(&t.city_id)
                .bind(&t.name)
                .bind(t.is_generated_fallback)
                .bind(&t.polygon_geojson)
                .execute(db)
                .await
                .unwrap();
            }

            for lm in &landmarks {
                sqlx::query(
                    "INSERT INTO landmarks (id, city_id, name, category, lat, lon, is_generated_fallback) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(&lm.id)
                .bind(&lm.city_id)
                .bind(&lm.name)
                .bind(&lm.category)
                .bind(lm.lat)
                .bind(lm.lon)
                .bind(lm.is_generated_fallback)
                .execute(db)
                .await
                .unwrap();
            }
        }

        println!(
            "  -> {}: {} territories, {} landmarks, {} roads",
            spec.id,
            city_territories.len(),
            landmarks.len(),
            roads.len()
        );

        all_territories.extend(city_territories);
        all_landmarks.extend(landmarks);
        tokio::time::sleep(Duration::from_millis(1500)).await;
    }

    let bundle = SeedMapBundleDTO {
        territories: all_territories,
        landmarks: all_landmarks,
    };
    let out_path = Path::new("data/cities/seed_map_data.json");
    fs::write(out_path, serde_json::to_string(&bundle).unwrap()).unwrap();
    println!(
        "Exported seed_map_data.json ({} territories, {} landmarks total).",
        bundle.territories.len(),
        bundle.landmarks.len()
    );
}

fn ellipse_norm(spec: &CitySpec, lat: f64, lon: f64) -> f64 {
    let clat = 0.5 * (spec.min_lat + spec.max_lat);
    let clon = 0.5 * (spec.min_lon + spec.max_lon);
    let ry = 0.5 * (spec.max_lat - spec.min_lat);
    let rx = 0.5 * (spec.max_lon - spec.min_lon);
    let nx = (lon - clon) / rx;
    let ny = (lat - clat) / ry;
    (nx * nx + ny * ny).sqrt()
}

fn city_boundary_polygon(spec: &CitySpec) -> Vec<(f64, f64)> {
    let clat = 0.5 * (spec.min_lat + spec.max_lat);
    let clon = 0.5 * (spec.min_lon + spec.max_lon);
    let ry = 0.5 * (spec.max_lat - spec.min_lat);
    let rx = 0.5 * (spec.max_lon - spec.min_lon);
    let vertices = 28;
    (0..vertices)
        .map(|k| {
            let angle = 2.0 * PI * (k as f64) / (vertices as f64);
            (clon + rx * angle.cos(), clat + ry * angle.sin())
        })
        .collect()
}

async fn fetch_city_osm(client: &reqwest::Client, s: &CitySpec) -> Vec<OsmElement> {
    let bbox = format!("{},{},{},{}", s.min_lat, s.min_lon, s.max_lat, s.max_lon);
    let roads_filter = if s.id == "skopje" {
        "primary|secondary|tertiary|unclassified|pedestrian"
    } else {
        "primary|secondary|tertiary|unclassified|residential|pedestrian"
    };
    let query = format!(
        "[out:json][timeout:45];(node[\"place\"~\"suburb|quarter|neighbourhood|village\"]({bbox});node[\"historic\"~\"monument|memorial|castle|archaeological_site\"]({bbox});node[\"tourism\"~\"attraction|museum|viewpoint\"]({bbox});way[\"leisure\"=\"park\"]({bbox});way[\"highway\"~\"{roads_filter}\"]({bbox}););out body geom;"
    );

    let res = client
        .post("https://overpass-api.de/api/interpreter")
        .body(query)
        .send()
        .await;

    match res {
        Ok(resp) if resp.status().is_success() => resp
            .json::<OverpassResponse>()
            .await
            .map(|r| r.elements)
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn build_voronoi_polygons(spec: &CitySpec, seeds: &[Seed]) -> Vec<Vec<[f64; 2]>> {
    let cos_lat = ((spec.min_lat + spec.max_lat) * 0.5).to_radians().cos();
    let boundary = city_boundary_polygon(spec);
    let mut result = Vec::with_capacity(seeds.len());

    for (i, si) in seeds.iter().enumerate() {
        let mut poly = boundary.clone();

        let xi = si.lon * cos_lat;
        let yi = si.lat;

        for (j, sj) in seeds.iter().enumerate() {
            if i == j {
                continue;
            }
            let xj = sj.lon * cos_lat;
            let yj = sj.lat;
            let dx = xj - xi;
            let dy = yj - yi;
            if dx * dx + dy * dy < 1e-12 {
                continue;
            }
            let mx = 0.5 * (xi + xj);
            let my = 0.5 * (yi + yj);

            poly = clip_half_plane(&poly, cos_lat, mx, my, dx, dy);
            if poly.is_empty() {
                break;
            }
        }

        let mut ring: Vec<[f64; 2]> = poly.iter().map(|&(lon, lat)| [lon, lat]).collect();
        if let Some(&first) = ring.first() {
            ring.push(first);
        }
        result.push(ring);
    }

    result
}

fn clip_half_plane(
    poly: &[(f64, f64)],
    cos_lat: f64,
    mx: f64,
    my: f64,
    dx: f64,
    dy: f64,
) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let eval = |(lon, lat): (f64, f64)| (lon * cos_lat - mx) * dx + (lat - my) * dy;

    for idx in 0..poly.len() {
        let a = poly[idx];
        let b = poly[(idx + 1) % poly.len()];
        let fa = eval(a);
        let fb = eval(b);

        if fa <= 0.0 {
            out.push(a);
        }
        if (fa <= 0.0 && fb > 0.0) || (fa > 0.0 && fb <= 0.0) {
            let t = -fa / (fb - fa);
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    out
}
