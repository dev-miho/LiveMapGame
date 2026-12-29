use crate::state::SharedState;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use shared::{CityMapDataDTO, CitySummaryDTO, LandmarkDTO, TerritoryMapDTO};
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

pub async fn get_city_map(
    Path(city_id): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<CityMapDataDTO>, StatusCode> {
    let c_row = sqlx::query(
        "SELECT id, name, center_lat, center_lon, default_zoom FROM cities WHERE id = $1",
    )
    .bind(&city_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let city = CitySummaryDTO {
        id: c_row.get("id"),
        name: c_row.get("name"),
        center_lat: c_row.get("center_lat"),
        center_lon: c_row.get("center_lon"),
        default_zoom: c_row.get("default_zoom"),
    };

    let t_rows = sqlx::query(
        "SELECT id, city_id, name, is_generated_fallback, polygon_geojson, owner_team_id FROM territories WHERE city_id = $1",
    )
    .bind(&city_id)
    .fetch_all(&state.db)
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
            owner_team_id: r.get("owner_team_id"),
        })
        .collect();

    let l_rows = sqlx::query(
        "SELECT id, city_id, name, category, lat, lon, is_generated_fallback FROM landmarks WHERE city_id = $1",
    )
    .bind(&city_id)
    .fetch_all(&state.db)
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

    Ok(Json(CityMapDataDTO {
        city,
        territories,
        landmarks,
    }))
}
