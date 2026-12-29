use leptos::prelude::*;
use shared::{GameStateDTO, TeamScoreDTO};

fn team_dot_class(team_id: &str) -> &'static str {
    match team_id {
        "red" => "bg-red-500",
        "blue" => "bg-blue-500",
        "green" => "bg-green-500",
        "yellow" => "bg-yellow-400",
        _ => "bg-slate-400",
    }
}

fn render_scores(list: Vec<TeamScoreDTO>) -> impl IntoView {
    list.into_iter()
        .map(|item| {
            let dot = team_dot_class(&item.team_id);
            let team = item.team_id.to_uppercase();
            let score = item.score;
            view! {
                <li class="flex items-center justify-between bg-slate-900 border border-slate-700/80 px-3 py-1.5 rounded-lg">
                    <span class="flex items-center gap-2 font-medium text-slate-200">
                        <span class=format!("w-2.5 h-2.5 rounded-full {dot}")></span>
                        {team}
                    </span>
                    <strong class="text-white">{score}</strong>
                </li>
            }
        })
        .collect_view()
}

#[component]
pub fn Leaderboard(
    current_city: ReadSignal<String>,
    game_state: ReadSignal<Option<GameStateDTO>>,
) -> impl IntoView {
    view! {
        <aside class="bg-slate-800 border-l border-slate-700 p-4 overflow-y-auto flex flex-col gap-4">
            <div>
                <h3 class="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2">
                    "Global Leaderboard"
                </h3>
                <ul class="flex flex-col gap-1.5 text-sm">
                    {move || {
                        let list = game_state
                            .get()
                            .map(|s| s.scores)
                            .unwrap_or_default();
                        render_scores(list)
                    }}
                </ul>
            </div>

            <div>
                <h3 class="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2">
                    {move || format!("City Leaderboard ({})", current_city.get().to_uppercase())}
                </h3>
                <ul class="flex flex-col gap-1.5 text-sm">
                    {move || {
                        let cid = current_city.get();
                        let list = game_state
                            .get()
                            .and_then(|s| s.city_scores.get(&cid).cloned())
                            .unwrap_or_default();
                        render_scores(list)
                    }}
                </ul>
            </div>

            <div>
                <h3 class="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2">
                    "Recent Territory Captures"
                </h3>
                <ul class="flex flex-col gap-1.5 text-xs">
                    {move || {
                        let caps = game_state
                            .get()
                            .map(|s| s.recent_captures)
                            .unwrap_or_default();
                        if caps.is_empty() {
                            view! {
                                <li class="text-slate-500 italic">"No captures recorded yet."</li>
                            }.into_any()
                        } else {
                            caps.into_iter()
                                .take(10)
                                .map(|c| {
                                    let dot = team_dot_class(&c.new_team);
                                    let label = format!("{} ({})", c.territory, c.city_id);
                                    let team = c.new_team.to_uppercase();
                                    view! {
                                        <li class="flex items-center justify-between bg-slate-900/90 border border-slate-700/70 px-2.5 py-1.5 rounded">
                                            <span class="text-slate-200 truncate mr-2">{label}</span>
                                            <span class="flex items-center gap-1.5 font-semibold text-white shrink-0">
                                                <span class=format!("w-2 h-2 rounded-full {dot}")></span>
                                                {team}
                                            </span>
                                        </li>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </ul>
            </div>
        </aside>
    }
}
