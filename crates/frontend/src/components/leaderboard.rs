use leptos::prelude::*;
use shared::GameStateDTO;

#[component]
pub fn Leaderboard(game_state: ReadSignal<Option<GameStateDTO>>) -> impl IntoView {
    view! {
        <aside class="bg-slate-800 border-l border-slate-700 p-4 overflow-y-auto">
            <h3 class="text-sm font-semibold text-slate-300 uppercase tracking-wider mb-3">
                "Global Leaderboard"
            </h3>
            <ul class="flex flex-col gap-2 text-sm">
                {move || {
                    game_state
                        .get()
                        .map(|s| s.scores)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|item| {
                            let team = item.team_id.to_uppercase();
                            let score = item.score;
                            view! {
                                <li class="flex items-center justify-between bg-slate-900 border border-slate-700/80 px-3 py-2 rounded-lg">
                                    <span class="font-medium text-slate-200">{team}</span>
                                    <strong class="text-white">{score}</strong>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
        </aside>
    }
}
