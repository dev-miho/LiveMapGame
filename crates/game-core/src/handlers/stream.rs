use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::{Stream, StreamExt};
use std::{convert::Infallible, sync::atomic::Ordering};
use tokio_stream::wrappers::BroadcastStream;

use crate::state::SharedState;

struct SpectatorGuard(SharedState);

impl Drop for SpectatorGuard {
    fn drop(&mut self) {
        self.0.active_spectators.fetch_sub(1, Ordering::Relaxed);
    }
}

pub async fn sse_handler(
    State(state): State<SharedState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    state.active_spectators.fetch_add(1, Ordering::Relaxed);
    let guard = SpectatorGuard(state.clone());
    let rx = state.sse_tx.subscribe();

    let stream = BroadcastStream::new(rx).filter_map(move |msg| {
        let _keep = &guard;
        async move {
            match msg {
                Ok(json_arc) => Some(Ok(Event::default()
                    .event("snapshot")
                    .data(json_arc.as_str()))),
                Err(_) => None,
            }
        }
    });

    Sse::new(stream).keep_alive(KeepAlive::default())
}
