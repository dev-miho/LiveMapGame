use crate::{
    api,
    components::{banner::ErrorBanner, header::Header, leaderboard::Leaderboard},
    map,
};
use leptos::prelude::*;
use shared::{CitySummaryDTO, GameStateDTO};

#[component]
pub fn App() -> impl IntoView {
    let (cities, set_cities) = signal(Vec::<CitySummaryDTO>::new());
    let (current_city, set_current_city) = signal("skopje".to_string());
    let (show_heatmap, set_show_heatmap) = signal(true);
    let (game_state, set_game_state) = signal(Option::<GameStateDTO>::None);

    map::init_macedonia_map();
    api::load_initial_cities(set_cities);
    api::start_sse_stream(current_city, show_heatmap, set_game_state);

    view! {
        <Header
            cities=cities
            current_city=current_city
            set_current_city=set_current_city
            show_heatmap=show_heatmap
            set_show_heatmap=set_show_heatmap
            game_state=game_state
        />
        <ErrorBanner game_state=game_state />

        <main class="flex-1 grid grid-cols-[1fr_320px] min-h-0">
            <div id="map" class="w-full h-full"></div>
            <Leaderboard current_city=current_city game_state=game_state />
        </main>
    }
}
