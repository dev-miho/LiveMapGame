use shared::{GameStateDTO, RareItemDTO, ServiceHealthDTO, TeamScoreDTO};
use sqlx::PgPool;
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::sync::{RwLock, broadcast};

pub type SharedState = Arc<AppState>;

pub struct WorldState {
    pub events_up: bool,
    pub consecutive_failures: u32,
    pub circuit_open_until: Option<Instant>,
    pub cached_scores: Vec<TeamScoreDTO>,
    pub cached_rare_items: Vec<RareItemDTO>,
    pub active_bots: usize,
}

pub struct AppState {
    pub db: PgPool,
    pub http_client: reqwest::Client,
    pub events_url: String,
    pub world: RwLock<WorldState>,
    pub sse_tx: broadcast::Sender<Arc<String>>,
    pub active_spectators: AtomicUsize,
}

impl AppState {
    pub fn new(db: PgPool, events_url: String) -> SharedState {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap();

        let (sse_tx, _) = broadcast::channel(32);

        let world = WorldState {
            events_up: true,
            consecutive_failures: 0,
            circuit_open_until: None,
            cached_scores: Vec::new(),
            cached_rare_items: Vec::new(),
            active_bots: 0,
        };

        Arc::new(Self {
            db,
            http_client,
            events_url,
            world: RwLock::new(world),
            sse_tx,
            active_spectators: AtomicUsize::new(0),
        })
    }

    pub async fn build_state_dto(&self) -> GameStateDTO {
        let w = self.world.read().await;
        let spectators = self.active_spectators.load(Ordering::Relaxed);

        let (events_status, banner, rare_items) = if w.events_up {
            ("UP".to_string(), None, w.cached_rare_items.clone())
        } else {
            (
                "DOWN".to_string(),
                Some(
                    "Events & Leaderboard service is temporarily offline. Live map continues."
                        .to_string(),
                ),
                Vec::new(),
            )
        };

        GameStateDTO {
            health: ServiceHealthDTO {
                game_core: "UP".to_string(),
                events_service: events_status,
                error_banner: banner,
                active_bots: w.active_bots,
                active_spectators: spectators,
            },
            scores: w.cached_scores.clone(),
            rare_items,
        }
    }
}
