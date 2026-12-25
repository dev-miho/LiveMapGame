use shared::{RareItemDTO, TeamScoreDTO};
use sqlx::PgPool;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;
pub type SharedState = Arc<AppState>;

pub struct WorldState {
    pub events_up: bool,
    pub consecutive_failures: u32,
    pub circuit_open_until: Option<Instant>,
    pub cached_scores: Vec<TeamScoreDTO>,
    pub cached_rare_items: Vec<RareItemDTO>,
}

pub struct AppState {
    pub db: PgPool,
    pub http_client: reqwest::Client,
    pub events_url: String,
    pub world: RwLock<WorldState>,
}
impl AppState {
    pub fn new(db: PgPool, events_url: String) -> SharedState {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap();

        let world = WorldState {
            events_up: true,
            consecutive_failures: 0,
            circuit_open_until: None,
            cached_scores: Vec::new(),
            cached_rare_items: Vec::new(),
        };

        Arc::new(Self {
            db,
            http_client,
            events_url,
            world: RwLock::new(world),
        })
    }
}
