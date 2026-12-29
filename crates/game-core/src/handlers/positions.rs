use crate::{
    spatial::{haversine_meters, resolve_territory_owner},
    state::SharedState,
};
use axum::{Json, extract::State, http::StatusCode};
use shared::{
    CaptureEventDTO, ClaimRareRequest, ModeSwitchRequest, PositionBatchDTO, ScoreBatchDTO,
    ScoresDeltaDTO, SimulationConfigDTO,
};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LANDMARK_COOLDOWN: Duration = Duration::from_secs(15);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub async fn set_mode(
    State(state): State<SharedState>,
    Json(req): Json<ModeSwitchRequest>,
) -> StatusCode {
    let mut w = state.world.write().await;
    w.mode = req.mode;
    StatusCode::OK
}

pub async fn get_sim_config(State(state): State<SharedState>) -> Json<SimulationConfigDTO> {
    let w = state.world.read().await;
    let rare_items = if w.events_up {
        w.cached_events.rare_items.clone()
    } else {
        Vec::new()
    };
    Json(SimulationConfigDTO {
        mode: w.mode,
        target_bots: w.mode.target_bot_count(),
        rare_items,
    })
}

pub async fn ingest_positions(
    State(state): State<SharedState>,
    Json(batch): Json<PositionBatchDTO>,
) -> StatusCode {
    let now_inst = Instant::now();
    let ts_ms = now_ms();

    let active_rares = {
        let w = state.world.read().await;
        if w.events_up {
            w.cached_events.rare_items.clone()
        } else {
            Vec::new()
        }
    };

    let mut territory_counts: HashMap<String, HashMap<String, u32>> = HashMap::new();
    let mut heat_buckets: HashMap<String, HashMap<(i32, i32), u32>> = HashMap::new();
    let mut landmark_hits: Vec<(String, String, String)> = Vec::new();
    let mut rare_claims: Vec<(String, String)> = Vec::new();

    for pos in &batch.positions {
        let lat_b = (pos.lat * 1000.0).round() as i32;
        let lon_b = (pos.lon * 1000.0).round() as i32;
        *heat_buckets
            .entry(pos.city_id.clone())
            .or_default()
            .entry((lat_b, lon_b))
            .or_insert(0) += 1;

        for lm_id in state
            .spatial
            .landmarks_within_50m(&pos.city_id, pos.lat, pos.lon)
        {
            landmark_hits.push((lm_id.to_string(), pos.city_id.clone(), pos.team_id.clone()));
        }

        for rare in &active_rares {
            if rare.city_id == pos.city_id
                && haversine_meters(pos.lat, pos.lon, rare.latitude, rare.longitude) < 50.0
            {
                rare_claims.push((rare.id.clone(), pos.team_id.clone()));
            }
        }

        if let Some((tid, _)) = state.spatial.find_territory(&pos.city_id, pos.lat, pos.lon) {
            *territory_counts
                .entry(tid.to_string())
                .or_default()
                .entry(pos.team_id.clone())
                .or_insert(0) += 1;
        }
    }

    let mut score_map: HashMap<(String, String), i64> = HashMap::new();
    let mut captures: Vec<CaptureEventDTO> = Vec::new();
    let mut db_owner_updates: Vec<(String, String)> = Vec::new();

    let events_healthy = {
        let mut w = state.world.write().await;
        w.active_bots = batch.total_active_bots;

        for (city, grid) in heat_buckets {
            let cells = grid
                .into_iter()
                .map(|((la, lo), c)| [la as f64 / 1000.0, lo as f64 / 1000.0, c as f64])
                .collect();
            w.heatmap.insert(city, cells);
        }

        for (lm_id, city_id, team_id) in landmark_hits {
            let on_cooldown = w
                .landmark_cooldowns
                .get(&lm_id)
                .map(|last| now_inst.duration_since(*last) < LANDMARK_COOLDOWN)
                .unwrap_or(false);

            if !on_cooldown {
                w.landmark_cooldowns.insert(lm_id, now_inst);
                *score_map.entry((city_id, team_id)).or_insert(0) += 5;
            }
        }

        let cities_in_batch: HashSet<&str> =
            batch.positions.iter().map(|p| p.city_id.as_str()).collect();

        for (tid, city_id, tname) in &state.spatial.territories_meta {
            if !cities_in_batch.contains(city_id.as_str()) {
                continue;
            }

            let prev_owner = w.territory_owners.get(tid).and_then(|o| o.clone());
            let empty_map = HashMap::new();
            let counts = territory_counts.get(tid).unwrap_or(&empty_map);

            let new_owner = resolve_territory_owner(counts, prev_owner.as_deref());

            if new_owner != prev_owner {
                if let Some(ref winner) = new_owner {
                    captures.push(CaptureEventDTO {
                        city_id: city_id.clone(),
                        territory: tname.clone(),
                        new_team: winner.clone(),
                        old_team: prev_owner,
                        timestamp_ms: ts_ms,
                    });
                    *score_map
                        .entry((city_id.clone(), winner.clone()))
                        .or_insert(0) += 10;
                    db_owner_updates.push((tid.clone(), winner.clone()));
                }
                w.territory_owners.insert(tid.clone(), new_owner.clone());
            }

            if let Some(holder) = new_owner {
                *score_map.entry((city_id.clone(), holder)).or_insert(0) += 1;
            }
        }

        w.events_up
    };

    for (tid, winner) in db_owner_updates {
        let db = state.db.clone();
        tokio::spawn(async move {
            let _ = sqlx::query(
                "UPDATE territories SET owner_team_id = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(winner)
            .bind(tid)
            .execute(&db)
            .await;
        });
    }

    if events_healthy {
        rare_claims.dedup_by(|a, b| a.0 == b.0);
        for (rare_id, team_id) in rare_claims {
            let url = format!("{}/rare-items/{rare_id}/claim", state.events_url);
            let _ = state
                .http_client
                .post(&url)
                .json(&ClaimRareRequest { team_id })
                .send()
                .await;
        }

        if !score_map.is_empty() || !captures.is_empty() {
            let payload = ScoreBatchDTO {
                deltas: score_map
                    .into_iter()
                    .map(|((city_id, team_id), points)| ScoresDeltaDTO {
                        city_id,
                        team_id,
                        points,
                    })
                    .collect(),
                captures,
            };
            let url = format!("{}/scores/batch", state.events_url);
            let _ = state.http_client.post(&url).json(&payload).send().await;
        }
    }

    StatusCode::OK
}
