use axum::{Router, routing::{get,}};

use crate::state::SharedState;
use crate::handlers::health::health_check;
use crate::handlers::scores::{add_score, get_scores};

pub fn create_router(state:SharedState) -> Router {
    Router::new()
        .route("/health",get(health_check))
        .route("/scores",get(get_scores).post(add_score))
        .with_state(state)

}