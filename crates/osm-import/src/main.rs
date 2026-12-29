use serde::{Deserialize, Serialize};
use serde_json::json;
use shared::{LandmarkDTO, SeedMapBundleDTO, TerritoryMapDTO};
use sqlx::{Row, postgres::PgPoolOptions};
use std::{collections::HashMap, fs, path::Path, time::Duration};

struct CitySpec {
    id: &'static str,
    min_lat: f64,
    min_lon: f64,
    max_lat: f64,
    max_lon: f64,
}

const CITIES: &[CitySpec] = &[
    CitySpec { id: "skopje", min_lat: 41.965, min_lon: 21.360, max_lat: 42.030, max_lon: 21.500 },
    CitySpec { id: "bitola", min_lat: 41.010, min_lon: 21.305, max_lat: 41.050, max_lon: 21.360 },
    CitySpec { id: "ohrid", min_lat: 41.100, min_lon: 20.780, max_lat: 41.140, max_lon: 20.830 },
    CitySpec { id: "tetovo", min_lat: 41.990, min_lon: 20.945, max_lat: 42.025, max_lon: 20.995 },
    CitySpec { id: "kumanovo", min_lat: 42.115, min_lon: 21.690, max_lat: 42.150, max_lon: 21.745 },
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

    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed connecting to Postgres");

    sqlx::migrate!("../../migrations")
        .run(&db)
        .await
        .expect("Migrations failed");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(35))
        .user_agent("finki-sda-live-map-game/1.0")
        .build()
        .unwrap();

    fs::create_dir_all("data/cities").unwrap();
    let only_city = std::env::args().nth(1);

    if only_city.as_deref() != Some("--export-only") {
        for spec in CITIES {
            if let Some(ref filter) = only_city {
                if spec.id != filter {
                    continue;
                }
            }
            println!("Importing OSM data for {}...", spec.id);
            let elements = fetch_city_osm(&client, spec).await;

            let mut seeds: Vec<Seed> = Vec::new();
            let mut landmarks: Vec<(String, String, String, f64, f64, bool)> = Vec::new();
            let mut roads: Vec<Vec<[f64; 2]>> = Vec::new();

            for el in elements {
                let name = el
                    .tags
                    .get("name:en")
                    .or_else(|| el.tags.get("name"))
                    .cloned();

                if let Some(place) = el.tags.get("place") {
                    if matches!(place.as_str(), "suburb" | "quarter" | "neighbourhood") {
                        if let (Some(lat), Some(lon), Some(n)) = (el.lat, el.lon, name.clone()) {
                            let too_close = seeds
                                .iter()
                                .any(|s| (s.lat - lat).abs() < 0.002 && (s.lon - lon).abs() < 0.002);
                            if !too_close && seeds.len() < 16 {
                                seeds.push(Seed {
                                    name: n,
                                    lat,
                                    lon,
                                    is_fallback: false,
                                });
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
                    .map(|v| v == "attraction")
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
                        if landmarks.len() < 35 {
                            let lm_name =
                                name.unwrap_or_else(|| format!("{} #{}", cat, el.id % 1000));
                            let lm_id = format!("{}-lm-{}", spec.id, el.id);
                            landmarks.push((lm_id, lm_name, cat.to_string(), lat, lon, false));
                        }
                    }
                }

                if el.el_type == "way" && el.tags.contains_key("highway") && el.geometry.len() >= 2
                {
                    let line: Vec<[f64; 2]> = el.geometry.iter().map(|p| [p.lat, p.lon]).collect();
                    roads.push(line);
                }
            }

            if seeds.len() < 6 {
                let rows = 3;
                let cols = 3;
                for r in 0..rows {
                    for c in 0..cols {
                        let lat = spec.min_lat
                            + (r as f64 + 0.5) * (spec.max_lat - spec.min_lat) / rows as f64;
                        let lon = spec.min_lon
                            + (c as f64 + 0.5) * (spec.max_lon - spec.min_lon) / cols as f64;
                        let too_close = seeds
                            .iter()
                            .any(|s| (s.lat - lat).abs() < 0.003 && (s.lon - lon).abs() < 0.003);
                        if !too_close {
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
            while landmarks.len() < 12 {
                let s = &seeds[landmarks.len() % seeds.len()];
                let lat = s.lat + ((fb_idx as f64 * 0.0013) % 0.004) - 0.002;
                let lon = s.lon + ((fb_idx as f64 * 0.0017) % 0.004) - 0.002;
                landmarks.push((
                    format!("{}-fb-lm-{}", spec.id, fb_idx),
                    format!("{} Landmark {}", s.name, fb_idx),
                    "simulated".to_string(),
                    lat,
                    lon,
                    true,
                ));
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

            sqlx::query("DELETE FROM territories WHERE city_id = $1")
                .bind(spec.id)
                .execute(&db)
                .await
                .unwrap();
            sqlx::query("DELETE FROM landmarks WHERE city_id = $1")
                .bind(spec.id)
                .execute(&db)
                .await
                .unwrap();

            let polys = build_voronoi_polygons(spec, &seeds);
            for (idx, (seed, ring)) in seeds.iter().zip(polys.into_iter()).enumerate() {
                let tid = format!("{}-t-{}", spec.id, idx + 1);
                let geojson = json!({
                    "type": "Polygon",
                    "coordinates": [ring]
                });

                sqlx::query(
                    "INSERT INTO territories (id, city_id, name, is_generated_fallback, polygon_geojson) VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(&tid)
                .bind(spec.id)
                .bind(&seed.name)
                .bind(seed.is_fallback)
                .bind(geojson)
                .execute(&db)
                .await
                .unwrap();
            }

            for (id, name, cat, lat, lon, is_fb) in &landmarks {
                sqlx::query(
                    "INSERT INTO landmarks (id, city_id, name, category, lat, lon, is_generated_fallback) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(id)
                .bind(spec.id)
                .bind(name)
                .bind(cat)
                .bind(lat)
                .bind(lon)
                .bind(is_fb)
                .execute(&db)
                .await
                .unwrap();
            }

            println!(
                "  -> {}: {} territories, {} landmarks, {} roads",
                spec.id,
                seeds.len(),
                landmarks.len(),
                roads.len()
            );
            tokio::time::sleep(Duration::from_millis(1500)).await;
        }
    }

    export_seed_bundle(&db).await;
}

async fn export_seed_bundle(db: &sqlx::PgPool) {
    let t_rows = sqlx::query(
        "SELECT id, city_id, name, is_generated_fallback, polygon_geojson FROM territories ORDER BY id",
    )
    .fetch_all(db)
    .await
    .unwrap_or_default();

    let territories = t_rows
        .into_iter()
        .map(|r| TerritoryMapDTO {
            id: r.get("id"),
            city_id: r.get("city_id"),
            name: r.get("name"),
            is_generated_fallback: r.get("is_generated_fallback"),
            polygon_geojson: r.get("polygon_geojson"),
            owner_team_id: None,
        })
        .collect();

    let l_rows = sqlx::query(
        "SELECT id, city_id, name, category, lat, lon, is_generated_fallback FROM landmarks ORDER BY id",
    )
    .fetch_all(db)
    .await
    .unwrap_or_default();

    let landmarks = l_rows
        .into_iter()
        .map(|r| LandmarkDTO {
            id: r.get("id"),
            city_id: r.get("city_id"),
            name: r.get("name"),
            category: r.get("category"),
            lat: r.get("lat"),
            lon: r.get("lon"),
            is_generated_fallback: r.get("is_generated_fallback"),
        })
        .collect();

    let bundle = SeedMapBundleDTO {
        territories,
        landmarks,
    };
    let out_path = Path::new("data/cities/seed_map_data.json");
    fs::write(out_path, serde_json::to_string(&bundle).unwrap()).unwrap();
}

async fn fetch_city_osm(client: &reqwest::Client, s: &CitySpec) -> Vec<OsmElement> {
    let bbox = format!("{},{},{},{}", s.min_lat, s.min_lon, s.max_lat, s.max_lon);
    let roads_filter = if s.id == "skopje" {
        "primary|secondary|tertiary|pedestrian"
    } else {
        "primary|secondary|tertiary|residential|pedestrian"
    };
    let query = format!(
        "[out:json][timeout:30];(node[\"place\"~\"suburb|quarter|neighbourhood\"]({bbox});node[\"historic\"~\"monument|memorial\"]({bbox});node[\"tourism\"=\"attraction\"]({bbox});way[\"leisure\"=\"park\"]({bbox});way[\"highway\"~\"{roads_filter}\"]({bbox}););out body geom;"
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
    let mut result = Vec::with_capacity(seeds.len());

    for (i, si) in seeds.iter().enumerate() {
        let mut poly = vec![
            (spec.min_lon, spec.min_lat),
            (spec.max_lon, spec.min_lat),
            (spec.max_lon, spec.max_lat),
            (spec.min_lon, spec.max_lat),
        ];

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
