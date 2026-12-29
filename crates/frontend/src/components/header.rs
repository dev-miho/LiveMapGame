use crate::{api, map};
use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{CitySummaryDTO, GameStateDTO, SimulationMode};

#[component]
pub fn Header(
    cities: ReadSignal<Vec<CitySummaryDTO>>,
    current_city: ReadSignal<String>,
    set_current_city: WriteSignal<String>,
    show_heatmap: ReadSignal<bool>,
    set_show_heatmap: WriteSignal<bool>,
    game_state: ReadSignal<Option<GameStateDTO>>,
) -> impl IntoView {
    let events_is_up = move || {
        game_state
            .get()
            .map(|s| s.health.events_service == "UP")
            .unwrap_or(true)
    };

    let active_mode = move || {
        game_state
            .get()
            .map(|s| s.mode)
            .unwrap_or(SimulationMode::Weekday)
    };

    view! {
        <header class="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 bg-slate-800 border-b border-slate-700">
            <strong class="text-base font-bold tracking-tight text-white">
                "Live Map Game"
            </strong>

            <div class="flex gap-1.5">
                {move || {
                    cities
                        .get()
                        .into_iter()
                        .map(|c| {
                            let id_class = c.id.clone();
                            let id_click = c.id.clone();
                            let name = c.name.clone();
                            let (lat, lon, zoom) = (c.center_lat, c.center_lon, c.default_zoom);

                            view! {
                                <button
                                    class=move || {
                                        if current_city.get() == id_class {
                                            "px-2.5 py-1 rounded-md text-xs font-medium bg-blue-600 text-white cursor-pointer transition"
                                        } else {
                                            "px-2.5 py-1 rounded-md text-xs font-medium bg-slate-700 text-slate-200 hover:bg-slate-600 cursor-pointer transition"
                                        }
                                    }
                                    on:click=move |_| {
                                        let target_city = id_click.clone();
                                        set_current_city.set(target_city.clone());
                                        map::fly_to(lat, lon, zoom);
                                        spawn_local(async move {
                                            api::load_city_map(&target_city).await;
                                        });
                                    }
                                >
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>

            <div class="flex items-center gap-1.5 text-xs">
                <span class="text-slate-400 mr-1">"Traffic:"</span>
                <button
                    class=move || {
                        if active_mode() == SimulationMode::Weekday {
                            "px-2 py-1 rounded bg-indigo-600 text-white font-medium cursor-pointer"
                        } else {
                            "px-2 py-1 rounded bg-slate-700 text-slate-300 hover:bg-slate-600 cursor-pointer"
                        }
                    }
                    on:click=move |_| api::switch_simulation_mode(SimulationMode::Weekday)
                >
                    "Weekday (3k)"
                </button>
                <button
                    class=move || {
                        if active_mode() == SimulationMode::Evening {
                            "px-2 py-1 rounded bg-indigo-600 text-white font-medium cursor-pointer"
                        } else {
                            "px-2 py-1 rounded bg-slate-700 text-slate-300 hover:bg-slate-600 cursor-pointer"
                        }
                    }
                    on:click=move |_| api::switch_simulation_mode(SimulationMode::Evening)
                >
                    "Evening (4.2k)"
                </button>
                <button
                    class=move || {
                        if active_mode() == SimulationMode::Weekend {
                            "px-2 py-1 rounded bg-indigo-600 text-white font-medium cursor-pointer"
                        } else {
                            "px-2 py-1 rounded bg-slate-700 text-slate-300 hover:bg-slate-600 cursor-pointer"
                        }
                    }
                    on:click=move |_| api::switch_simulation_mode(SimulationMode::Weekend)
                >
                    "Weekend (5k)"
                </button>

                <button
                    class=move || {
                        if show_heatmap.get() {
                            "ml-2 px-2.5 py-1 rounded bg-amber-600 text-white font-medium cursor-pointer"
                        } else {
                            "ml-2 px-2.5 py-1 rounded bg-slate-700 text-slate-300 cursor-pointer"
                        }
                    }
                    on:click=move |_| {
                        let next = !show_heatmap.get();
                        set_show_heatmap.set(next);
                        if !next {
                            map::update_heatmap(&[]);
                        }
                    }
                >
                    {move || if show_heatmap.get() { "Heatmap: ON" } else { "Heatmap: OFF" }}
                </button>
            </div>

            <div class="flex items-center gap-2 text-xs font-semibold">
                <span class="px-2.5 py-1 rounded-full bg-emerald-900/80 text-emerald-300 border border-emerald-700">
                    "core: UP"
                </span>
                <span
                    class=move || {
                        if events_is_up() {
                            "px-2.5 py-1 rounded-full bg-emerald-900/80 text-emerald-300 border border-emerald-700"
                        } else {
                            "px-2.5 py-1 rounded-full bg-red-900/80 text-red-300 border border-red-700"
                        }
                    }
                >
                    {move || {
                        let st = game_state
                            .get()
                            .map(|s| s.health.events_service)
                            .unwrap_or_else(|| "UP".to_string());
                        format!("events: {st}")
                    }}
                </span>
                <span class="px-2.5 py-1 rounded-full bg-slate-700 text-slate-200">
                    {move || {
                        let n = game_state.get().map(|s| s.health.active_bots).unwrap_or(0);
                        format!("Bots: {n}")
                    }}
                </span>
                <span class="px-2.5 py-1 rounded-full bg-slate-700 text-slate-200">
                    {move || {
                        let n = game_state.get().map(|s| s.health.active_spectators).unwrap_or(0);
                        format!("Spectators: {n}")
                    }}
                </span>
            </div>
        </header>
    }
}
