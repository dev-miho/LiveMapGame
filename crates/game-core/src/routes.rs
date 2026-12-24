use axum::{Router, routing::get};

use crate::{
    handlers::{cities, health},
    state::SharedState,
};
pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/api/health", get(health::health_check))
        .route("/api/cities", get(cities::list_cities))
        .with_state(state)
}
