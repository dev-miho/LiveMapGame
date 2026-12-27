use leptos::prelude::*;
use shared::GameStateDTO;

#[component]
pub fn ErrorBanner(game_state: ReadSignal<Option<GameStateDTO>>) -> impl IntoView {
    move || {
        game_state
            .get()
            .and_then(|s| s.health.error_banner)
            .map(|msg| {
                view! {
                    <div class="bg-red-900/90 border-b border-red-600 text-red-100 px-4 py-2 text-sm font-medium">
                        {msg}
                    </div>
                }
            })
    }
}
