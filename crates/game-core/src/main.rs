mod events_sync;
mod handlers;
mod routes;
mod spatial;
mod state;

use shared::SeedMapBundleDTO;
use spatial::SpatialIndex;
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use state::{AppState, SharedState};
use std::{fs, path::Path};

#[tokio::main]
async fn main() {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://game:gamepass@127.0.0.1:5432/livemap".to_string());
    let events_url = std::env::var("EVENTS_SERVICE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3001".to_string());
    let bind_addr =
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let data_dir =
        std::env::var("DATA_DIR").unwrap_or_else(|_| "data/cities".to_string());

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed connection to Postgres");

    sqlx::migrate!("../../migrations")
        .run(&db)
        .await
        .expect("Migrations Failed");

    seed_map_if_empty(&db, &data_dir).await;

    let (spatial, initial_owners) = SpatialIndex::load_from_db(&db).await;
    let state: SharedState = AppState::new(db, events_url, spatial, initial_owners);

    tokio::spawn(events_sync::run_events_sync(state.clone()));
    let app = routes::create_router(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    println!("game-core listening on http://{bind_addr}");
    axum::serve(listener, app).await.unwrap();
}

async fn seed_map_if_empty(db: &PgPool, data_dir: &str) {
    let _ = sqlx::query("UPDATE cities SET default_zoom = 12 WHERE id = 'skopje'")
        .execute(db)
        .await;

    let count: i64 = sqlx::query("SELECT COUNT(*)::BIGINT AS cnt FROM territories")
        .fetch_one(db)
        .await
        .map(|r| r.get("cnt"))
        .unwrap_or(0);

    if count > 0 {
        return;
    }

    let seed_path = Path::new(data_dir).join("seed_map_data.json");
    let Ok(raw) = fs::read_to_string(&seed_path) else {
        return;
    };
    let Ok(bundle) = serde_json::from_str::<SeedMapBundleDTO>(&raw) else {
        return;
    };

    for t in &bundle.territories {
        let _ = sqlx::query(
            "INSERT INTO territories (id, city_id, name, is_generated_fallback, polygon_geojson) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (id) DO NOTHING",
        )
        .bind(&t.id)
        .bind(&t.city_id)
        .bind(&t.name)
        .bind(t.is_generated_fallback)
        .bind(&t.polygon_geojson)
        .execute(db)
        .await;
    }

    for lm in &bundle.landmarks {
        let _ = sqlx::query(
            "INSERT INTO landmarks (id, city_id, name, category, lat, lon, is_generated_fallback) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO NOTHING",
        )
        .bind(&lm.id)
        .bind(&lm.city_id)
        .bind(&lm.name)
        .bind(&lm.category)
        .bind(lm.lat)
        .bind(lm.lon)
        .bind(lm.is_generated_fallback)
        .execute(db)
        .await;
    }
}
