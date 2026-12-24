use std::sync::Arc;

use redis::aio::ConnectionManager;
pub type SharedState =Arc<AppState>;

pub struct  AppState {
    pub scores: ConnectionManager,
}
impl AppState {
    pub fn new(scores: ConnectionManager) -> SharedState {
        Arc::new(Self { scores })
    }
}