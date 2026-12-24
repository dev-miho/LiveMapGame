use crate::{
    spawner::now_ms,
    state::{self, SharedState},
};
use axum::{
    Json,
    extract::{Path, State},
};
use redis::AsyncCommands;
use shared::{ClaimRareRequest, ClaimRareResponse, RareItemDTO};

pub async fn list_rare_items(State(state): State<SharedState>) -> Json<Vec<RareItemDTO>> {
    let mut conn = state.scores.clone();
    let now = now_ms();
    let active_ids: Vec<String> = conn.smembers("rare:active").await.unwrap_or_default();
    let mut items = Vec::new();
    for id in active_ids {
        let key = format!("rare:item:{id}");
        let raw: Option<String> = conn.get(&key).await.unwrap_or(None);
        match raw.and_then(|s| serde_json::from_str::<RareItemDTO>(&s).ok()) {
            Some(mut item) if item.expires_at_ms > now => {
                item.ttl_sec = (item.expires_at_ms - now) / 1000;
                items.push(item);
            }
            _ => {
                let _: () = conn.srem("rare:active", &id).await.unwrap_or(());
            }
        }
    }
    Json(items)
}

pub async fn claim_rare_item(
    Path(id): Path<String>,
    State(state): State<SharedState>,
    Json(req): Json<ClaimRareRequest>,
) -> Json<ClaimRareResponse> {
    let mut conn = state.scores.clone();
    let key = format!("rare:item:{id}");
    let Some(json_str): Option<String> = conn.get(&key).await.unwrap_or(None) else {
        return Json(ClaimRareResponse {
            claimed: false,
            bonus_awarded: 0,
        });
    };
    let deleted: usize = conn.del(&key).await.unwrap_or(0);
    let _: () = conn.srem("rare:active", &id).await.unwrap_or(());
    if deleted == 1 {
        let item: RareItemDTO = serde_json::from_str(&json_str).unwrap();
        let _: () = conn
            .zincr("scores:global", &req.team_id, item.bonus)
            .await
            .unwrap();
        let city_key = format!("scores:city:{}", item.city_id);
        let _: () = conn
            .zincr(&city_key, &req.team_id, item.bonus)
            .await
            .unwrap();
        return Json(ClaimRareResponse {
            claimed: true,
            bonus_awarded: item.bonus,
        });
    }
    Json(ClaimRareResponse {
        claimed: false,
        bonus_awarded: 0,
    })
}
