use axum::{Router, routing::get};

use crate::{
    handlers::{cities, game_state, health},
    state::SharedState,
};
pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/api/health", get(health::health_check))
        .route("/api/cities", get(cities::list_cities))
        .route("/api/state", get(game_state::get_game_state))
        .with_state(state)
}
