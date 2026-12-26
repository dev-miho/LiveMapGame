use axum::{Json, extract::State};
use shared::{GameStateDTO, ServiceHealthDTO};

use crate::state::SharedState;

pub async fn get_game_state(State(state): State<SharedState>) -> Json<GameStateDTO> {
    let w = state.world.read().await;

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

    Json(GameStateDTO {
        health: ServiceHealthDTO {
            game_core: "UP".to_string(),
            events_service: events_status,
            error_banner: banner,
        },
        scores: w.cached_scores.clone(),
        rare_items,
    })
}
