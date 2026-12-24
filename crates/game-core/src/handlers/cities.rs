use crate::state::SharedState;
use axum::{Json, extract::State};
use shared::CitySummaryDTO;
use sqlx::Row;

pub async fn list_cities(State(state): State<SharedState>) -> Json<Vec<CitySummaryDTO>> {
    let rows = sqlx::query(
        "SELECT id, name, center_lat, center_lon, default_zoom FROM cities ORDER BY id",
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let cities = rows
        .into_iter()
        .map(|row| CitySummaryDTO {
            id: row.get("id"),
            name: row.get("name"),
            center_lat: row.get("center_lat"),
            center_lon: row.get("center_lon"),
            default_zoom: row.get("default_zoom"),
        })
        .collect();
    Json(cities)
}
