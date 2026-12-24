use sqlx::PgPool;
use std::sync::Arc;

pub type SharedState = Arc<AppState>;

pub struct AppState {
    pub db: PgPool,
}
impl AppState {
    pub fn new(db: PgPool) -> SharedState {
        Arc::new(Self { db })
    }
}
