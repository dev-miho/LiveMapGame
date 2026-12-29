use axum::{
    Router,
    routing::{get, post},
};

use crate::handlers::health;
use crate::handlers::rare_items;
use crate::handlers::scores;
use crate::state::SharedState;

pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/scores", get(scores::get_scores).post(scores::add_score))
        .route("/scores/batch", post(scores::add_scores_batch))
        .route("/summary", get(scores::get_summary))
        .route("/rare-items", get(rare_items::list_rare_items))
        .route("/rare-items/{id}/claim", post(rare_items::claim_rare_item))
        .with_state(state)
}
