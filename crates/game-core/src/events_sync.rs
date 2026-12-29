use crate::state::SharedState;
use shared::EventsSummaryDTO;
use std::time::{Duration, Instant};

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
            let summary_url = format!("{}/summary", state.events_url);
            match state.http_client.get(&summary_url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(summary) = resp.json::<EventsSummaryDTO>().await {
                        let mut w = state.world.write().await;
                        if !w.events_up {
                            println!("events-service is UP - Circuit Breaker is closed!");
                        }
                        w.events_up = true;
                        w.consecutive_failures = 0;
                        w.circuit_open_until = None;
                        w.cached_events = summary;
                    }
                }
                _ => {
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
