use axum::{Json, extract::State};
use shared::GameStateDTO;

use crate::state::SharedState;

pub async fn get_game_state(State(state): State<SharedState>) -> Json<GameStateDTO> {
    Json(state.build_state_dto().await)
}
