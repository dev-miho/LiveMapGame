use crate::map;
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    CityMapDataDTO, CitySummaryDTO, GameStateDTO, ModeSwitchRequest, RareItemDTO, SimulationMode,
};
use wasm_bindgen::{JsCast, closure::Closure};

pub fn load_initial_cities(set_cities: WriteSignal<Vec<CitySummaryDTO>>) {
    spawn_local(async move {
        if let Ok(resp) = Request::get("/api/cities").send().await {
            if let Ok(list) = resp.json::<Vec<CitySummaryDTO>>().await {
                set_cities.set(list);
            }
        }
        load_city_map("skopje").await;
    });
}

pub async fn load_city_map(city_id: &str) {
    let url = format!("/api/cities/{city_id}/map");
    if let Ok(resp) = Request::get(&url).send().await {
        if let Ok(data) = resp.json::<CityMapDataDTO>().await {
            map::draw_city_map(data);
        }
    }
}

pub fn switch_simulation_mode(mode: SimulationMode) {
    spawn_local(async move {
        if let Ok(body) = serde_json::to_string(&ModeSwitchRequest { mode }) {
            let _ = Request::post("/api/simulation/mode")
                .header("Content-Type", "application/json")
                .body(body)
                .unwrap()
                .send()
                .await;
        }
    });
}

pub fn start_sse_stream(
    current_city: ReadSignal<String>,
    show_heatmap: ReadSignal<bool>,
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

                    map::update_territory_owners(&snap.territory_owners);

                    if show_heatmap.get_untracked() {
                        let empty = Vec::new();
                        let cells = snap.heatmap.get(&active_city).unwrap_or(&empty);
                        map::update_heatmap(cells);
                    } else {
                        map::update_heatmap(&[]);
                    }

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
