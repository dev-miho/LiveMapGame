
use shared::{TeamScoreDTO, ScoresDeltaDTO};
use crate::state::SharedState;
use axum::{Json,extract::State};
use redis::AsyncCommands;

pub async fn get_scores(State(state):State<SharedState>) -> Json<Vec<TeamScoreDTO>>{
    let mut conn = state.scores.clone();
    let pairs: Vec<(String, i64)> = conn
        .zrevrange_withscores("scores:global", 0, -1)
        .await
        .unwrap_or_default();

    let list = pairs.into_iter().
            map(|(team_id, score)| TeamScoreDTO {team_id,score}).collect();
    Json(list)
}

pub async fn add_score (State(state):State<SharedState>, Json(payload):Json<ScoresDeltaDTO>) -> &'static str {
    let mut conn = state.scores.clone();

    let _: () = conn
        .zincr("scores:global", &payload.team_id, payload.points)
        .await
        .unwrap();

    let city_key = format!("scores:city:{}", payload.city_id);
    let _: () = conn
        .zincr(&city_key, &payload.team_id, payload.points)
        .await
        .unwrap();

    "score added"
}