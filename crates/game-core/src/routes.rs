use axum::{Router, routing::get};
use tower_http::services::ServeDir;

use crate::{
    handlers::{cities, game_state, health, stream},
    state::SharedState,
};

pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/api/health", get(health::health_check))
        .route("/api/cities", get(cities::list_cities))
        .route("/api/state", get(game_state::get_game_state))
        .route("/api/stream", get(stream::sse_handler))
        .fallback_service(ServeDir::new("dist"))
        .with_state(state)
}
