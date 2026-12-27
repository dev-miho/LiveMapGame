use shared::{RareItemDTO, TeamScoreDTO};
use std::time::{Duration, Instant};

use crate::state::SharedState;

pub async fn run_events_sync(state: SharedState) {
    let mut interval = tokio::time::interval(Duration::from_secs(1));

    loop {
        interval.tick().await;

        let can_call = {
            let w = state.world.read().await;
            match w.circuit_open_until {
                Some(until) => Instant::now() >= until,
                None => true,
            }
        };

        if can_call {
            match fetch_from_events_service(&state).await {
                Ok((scores, rare_items)) => {
                    let mut w = state.world.write().await;
                    if !w.events_up {
                        println!("events-service is UP - Circuit Breaker is closed!");
                    }
                    w.events_up = true;
                    w.consecutive_failures = 0;
                    w.circuit_open_until = None;
                    w.cached_scores = scores;
                    w.cached_rare_items = rare_items;
                }
                Err(_) => {
                    let mut w = state.world.write().await;
                    w.consecutive_failures += 1;

                    if w.consecutive_failures >= 3 {
                        if w.events_up {
                            println!(
                                "events-service is DOWN - Circuit Breaker open (Graceful Degradation)"
                            );
                        }
                        w.events_up = false;
                        w.circuit_open_until = Some(Instant::now() + Duration::from_secs(5));
                    }
                }
            }
        }

        let dto = state.build_state_dto().await;
        if let Ok(json_str) = serde_json::to_string(&dto) {
            let _ = state.sse_tx.send(std::sync::Arc::new(json_str));
        }
    }
}

async fn fetch_from_events_service(
    state: &SharedState,
) -> Result<(Vec<TeamScoreDTO>, Vec<RareItemDTO>), reqwest::Error> {
    let scores_url = format!("{}/scores", state.events_url);
    let rares_url = format!("{}/rare-items", state.events_url);

    let scores = state
        .http_client
        .get(&scores_url)
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<TeamScoreDTO>>()
        .await?;

    let rare_items = state
        .http_client
        .get(&rares_url)
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<RareItemDTO>>()
        .await?;

    Ok((scores, rare_items))
}
