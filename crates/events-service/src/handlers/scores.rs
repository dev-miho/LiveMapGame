use crate::{spawner::now_ms, state::SharedState};
use axum::{Json, extract::State};
use redis::AsyncCommands;
use shared::{
    CaptureEventDTO, EventsSummaryDTO, RareItemDTO, ScoreBatchDTO, ScoresDeltaDTO, TeamScoreDTO,
};
use std::collections::HashMap;

const CITY_IDS: &[&str] = &["skopje", "bitola", "ohrid", "tetovo", "kumanovo"];

pub async fn get_scores(State(state): State<SharedState>) -> Json<Vec<TeamScoreDTO>> {
    let mut conn = state.scores.clone();
    let pairs: Vec<(String, i64)> = conn
        .zrevrange_withscores("scores:global", 0, -1)
        .await
        .unwrap_or_default();

    let list = pairs
        .into_iter()
        .map(|(team_id, score)| TeamScoreDTO { team_id, score })
        .collect();
    Json(list)
}

pub async fn add_score(
    State(state): State<SharedState>,
    Json(payload): Json<ScoresDeltaDTO>,
) -> &'static str {
    let mut conn = state.scores.clone();

    let _: () = conn
        .zincr("scores:global", &payload.team_id, payload.points)
        .await
        .unwrap_or(());

    let city_key = format!("scores:city:{}", payload.city_id);
    let _: () = conn
        .zincr(&city_key, &payload.team_id, payload.points)
        .await
        .unwrap_or(());

    "score added"
}

pub async fn add_scores_batch(
    State(state): State<SharedState>,
    Json(batch): Json<ScoreBatchDTO>,
) -> &'static str {
    let mut conn = state.scores.clone();

    for delta in batch.deltas {
        let _: () = conn
            .zincr("scores:global", &delta.team_id, delta.points)
            .await
            .unwrap_or(());
        let city_key = format!("scores:city:{}", delta.city_id);
        let _: () = conn
            .zincr(&city_key, &delta.team_id, delta.points)
            .await
            .unwrap_or(());
    }

    for cap in batch.captures {
        if let Ok(raw) = serde_json::to_string(&cap) {
            let _: isize = conn.lpush("captures:recent", raw).await.unwrap_or(0);
            let _: () = conn.ltrim("captures:recent", 0, 49).await.unwrap_or(());
        }
    }

    "batch added"
}

pub async fn get_summary(State(state): State<SharedState>) -> Json<EventsSummaryDTO> {
    let mut conn = state.scores.clone();
    let now = now_ms();

    let active_ids: Vec<String> = conn.smembers("rare:active").await.unwrap_or_default();
    let mut rare_items = Vec::new();
    for id in active_ids {
        let key = format!("rare:item:{id}");
        let raw: Option<String> = conn.get(&key).await.unwrap_or(None);
        match raw.and_then(|s| serde_json::from_str::<RareItemDTO>(&s).ok()) {
            Some(mut item) if item.expires_at_ms > now => {
                item.ttl_sec = (item.expires_at_ms - now) / 1000;
                rare_items.push(item);
            }
            _ => {
                let _: () = conn.srem("rare:active", &id).await.unwrap_or(());
            }
        }
    }

    let global_pairs: Vec<(String, i64)> = conn
        .zrevrange_withscores("scores:global", 0, -1)
        .await
        .unwrap_or_default();
    let scores = global_pairs
        .into_iter()
        .map(|(team_id, score)| TeamScoreDTO { team_id, score })
        .collect();

    let mut city_scores = HashMap::new();
    for city_id in CITY_IDS {
        let key = format!("scores:city:{city_id}");
        let pairs: Vec<(String, i64)> = conn
            .zrevrange_withscores(&key, 0, -1)
            .await
            .unwrap_or_default();
        let list = pairs
            .into_iter()
            .map(|(team_id, score)| TeamScoreDTO { team_id, score })
            .collect();
        city_scores.insert((*city_id).to_string(), list);
    }

    let cap_raw: Vec<String> = conn
        .lrange("captures:recent", 0, 19)
        .await
        .unwrap_or_default();
    let recent_captures: Vec<CaptureEventDTO> = cap_raw
        .into_iter()
        .filter_map(|s| serde_json::from_str(&s).ok())
        .collect();

    Json(EventsSummaryDTO {
        scores,
        city_scores,
        rare_items,
        recent_captures,
    })
}
