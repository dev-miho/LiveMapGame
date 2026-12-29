use axum::{
    Router,
    routing::{get, post},
};
use tower_http::services::ServeDir;

use crate::{
    handlers::{cities, game_state, health, positions, stream},
    state::SharedState,
};

pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/api/health", get(health::health_check))
        .route("/api/cities", get(cities::list_cities))
        .route("/api/cities/{id}/map", get(cities::get_city_map))
        .route("/api/state", get(game_state::get_game_state))
        .route("/api/stream", get(stream::sse_handler))
        .route("/api/simulation/mode", post(positions::set_mode))
        .route("/internal/simulation/config", get(positions::get_sim_config))
        .route("/internal/positions/batch", post(positions::ingest_positions))
        .fallback_service(ServeDir::new("dist"))
        .with_state(state)
}
