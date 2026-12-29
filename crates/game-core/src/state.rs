use crate::spatial::SpatialIndex;
use shared::{EventsSummaryDTO, GameStateDTO, ServiceHealthDTO, SimulationMode};
use sqlx::PgPool;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::sync::{RwLock, broadcast};

pub type SharedState = Arc<AppState>;

pub struct WorldState {
    pub mode: SimulationMode,
    pub events_up: bool,
    pub consecutive_failures: u32,
    pub circuit_open_until: Option<Instant>,
    pub cached_events: EventsSummaryDTO,
    pub active_bots: usize,
    pub territory_owners: HashMap<String, Option<String>>,
    pub landmark_cooldowns: HashMap<String, Instant>,
    pub heatmap: HashMap<String, Vec<[f64; 3]>>,
}

pub struct AppState {
    pub db: PgPool,
    pub http_client: reqwest::Client,
    pub events_url: String,
    pub spatial: SpatialIndex,
    pub world: RwLock<WorldState>,
    pub sse_tx: broadcast::Sender<Arc<String>>,
    pub active_spectators: AtomicUsize,
}

impl AppState {
    pub fn new(
        db: PgPool,
        events_url: String,
        spatial: SpatialIndex,
        initial_owners: HashMap<String, Option<String>>,
    ) -> SharedState {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_millis(800))
            .build()
            .unwrap();

        let (sse_tx, _) = broadcast::channel(32);

        let world = WorldState {
            mode: SimulationMode::Weekday,
            events_up: true,
            consecutive_failures: 0,
            circuit_open_until: None,
            cached_events: EventsSummaryDTO::default(),
            active_bots: 0,
            territory_owners: initial_owners,
            landmark_cooldowns: HashMap::new(),
            heatmap: HashMap::new(),
        };

        Arc::new(Self {
            db,
            http_client,
            events_url,
            spatial,
            world: RwLock::new(world),
            sse_tx,
            active_spectators: AtomicUsize::new(0),
        })
    }

    pub async fn build_state_dto(&self) -> GameStateDTO {
        let w = self.world.read().await;
        let spectators = self.active_spectators.load(Ordering::Relaxed);

        let (events_status, banner, rare_items) = if w.events_up {
            ("UP".to_string(), None, w.cached_events.rare_items.clone())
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
            mode: w.mode,
            health: ServiceHealthDTO {
                game_core: "UP".to_string(),
                events_service: events_status,
                error_banner: banner,
                active_bots: w.active_bots,
                active_spectators: spectators,
            },
            scores: w.cached_events.scores.clone(),
            city_scores: w.cached_events.city_scores.clone(),
            rare_items,
            territory_owners: w.territory_owners.clone(),
            recent_captures: w.cached_events.recent_captures.clone(),
            heatmap: w.heatmap.clone(),
        }
    }
}
