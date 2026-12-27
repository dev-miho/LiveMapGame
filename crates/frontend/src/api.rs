use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{CitySummaryDTO, GameStateDTO, RareItemDTO};
use wasm_bindgen::{JsCast, closure::Closure};

use crate::map;

pub fn load_initial_cities(set_cities: WriteSignal<Vec<CitySummaryDTO>>) {
    spawn_local(async move {
        if let Ok(resp) = Request::get("/api/cities").send().await {
            if let Ok(list) = resp.json::<Vec<CitySummaryDTO>>().await {
                set_cities.set(list);
            }
        }
    });
}

pub fn start_sse_stream(
    current_city: ReadSignal<String>,
    set_game_state: WriteSignal<Option<GameStateDTO>>,
) {
    let Ok(es) = web_sys::EventSource::new("/api/stream") else {
        return;
    };

    let on_snapshot =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
            if let Some(txt) = ev.data().as_string() {
                if let Ok(snap) = serde_json::from_str::<GameStateDTO>(&txt) {
                    let active_city = current_city.get_untracked();
                    let city_rares: Vec<&RareItemDTO> = snap
                        .rare_items
                        .iter()
                        .filter(|r| r.city_id == active_city)
                        .collect();

                    map::render_rare_items(&city_rares);
                    set_game_state.set(Some(snap));
                }
            }
        });

    let _ = es.add_event_listener_with_callback("snapshot", on_snapshot.as_ref().unchecked_ref());
    on_snapshot.forget();
}
