mod road_graph;

use futures_util::StreamExt;
use rand::RngExt;
use road_graph::CityRoadGraph;
use shared::{
    BotPositionDTO, PositionBatchDTO, RareItemDTO, SimulationConfigDTO, SimulationMode,
};
use std::time::Duration;

const CITIES: &[(&str, f64, f64)] = &[
    ("skopje", 41.9981, 21.4254),
    ("bitola", 41.0297, 21.3292),
    ("ohrid", 41.1231, 20.8016),
    ("tetovo", 42.0069, 20.9715),
    ("kumanovo", 42.1322, 21.7144),
];

const TEAMS: &[&str] = &["red", "blue", "green", "yellow"];
const MAX_BOTS: usize = 5000;
const STEP_METERS_PER_TICK: f64 = 55.0;

struct Bot {
    id: u32,
    team_id: &'static str,
    city_idx: usize,
    curr_node: usize,
    next_node: usize,
    progress: f64,
}

impl Bot {
    fn coordinates(&self, graph: &CityRoadGraph) -> (f64, f64) {
        let (lat1, lon1) = graph.nodes[self.curr_node];
        let (lat2, lon2) = graph.nodes[self.next_node];
        let lat = lat1 + (lat2 - lat1) * self.progress;
        let lon = lon1 + (lon2 - lon1) * self.progress;
        (lat, lon)
    }
}

#[tokio::main]
async fn main() {
    let core_url = std::env::var("GAME_CORE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
    let data_dir =
        std::env::var("DATA_DIR").unwrap_or_else(|_| "data/cities".to_string());
    let spectator_count: usize = std::env::var("SPECTATOR_COUNT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(400);

    let graphs: Vec<CityRoadGraph> = CITIES
        .iter()
        .map(|&(id, lat, lon)| CityRoadGraph::load(&data_dir, id, (lat, lon)))
        .collect();

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let sse_client = reqwest::Client::new();
    println!("Starting {spectator_count} simulated SSE spectators...");
    for i in 0..spectator_count {
        let stream_url = format!("{core_url}/api/stream");
        let c = sse_client.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis((i % 200) as u64 * 15)).await;
            loop {
                if let Ok(resp) = c.get(&stream_url).send().await {
                    let mut stream = resp.bytes_stream();
                    while let Some(Ok(_)) = stream.next().await {}
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });
    }

    let mut bots = spawn_bots(&graphs);
    let mut interval = tokio::time::interval(Duration::from_millis(2500));

    println!("Simulator running (up to {MAX_BOTS} bots)...");

    loop {
        interval.tick().await;

        let cfg = fetch_sim_config(&client, &core_url).await;
        let active_count = cfg.target_bots.min(bots.len());

        advance_bots(&mut bots[..active_count], &graphs, &cfg.rare_items);

        let positions: Vec<BotPositionDTO> = bots[..active_count]
            .iter()
            .map(|b| {
                let g = &graphs[b.city_idx];
                let (lat, lon) = b.coordinates(g);
                BotPositionDTO {
                    bot_id: b.id,
                    team_id: b.team_id.to_string(),
                    city_id: g.city_id.to_string(),
                    lat,
                    lon,
                }
            })
            .collect();

        for chunk in positions.chunks(1250) {
            let batch = PositionBatchDTO {
                total_active_bots: active_count,
                positions: chunk.to_vec(),
            };
            let url = format!("{core_url}/internal/positions/batch");
            if let Err(e) = client.post(&url).json(&batch).send().await {
                println!("Failed sending bot positions to game-core: {e}");
                break;
            }
        }
    }
}

fn spawn_bots(graphs: &[CityRoadGraph]) -> Vec<Bot> {
    let mut rng = rand::rng();
    let mut bots = Vec::with_capacity(MAX_BOTS);
    let mut squad_anchor = 0usize;

    for i in 0..MAX_BOTS {
        let city_idx = if i % 11 < 4 { 0 } else { 1 + (i % 4) };
        let g = &graphs[city_idx];

        let team_id = TEAMS[(i / 16) % TEAMS.len()];
        if i % 16 == 0 {
            squad_anchor = rng.random_range(0..g.nodes.len());
        }
        let curr_node = squad_anchor % g.nodes.len();
        let next_node = if g.adj[curr_node].is_empty() {
            curr_node
        } else {
            g.adj[curr_node][rng.random_range(0..g.adj[curr_node].len())]
        };

        bots.push(Bot {
            id: i as u32,
            team_id,
            city_idx,
            curr_node,
            next_node,
            progress: rng.random_range(0.0..1.0),
        });
    }

    bots
}

fn advance_bots(bots: &mut [Bot], graphs: &[CityRoadGraph], rare_items: &[RareItemDTO]) {
    let mut rng = rand::rng();

    for bot in bots.iter_mut() {
        let g = &graphs[bot.city_idx];
        if bot.curr_node == bot.next_node || g.adj[bot.next_node].is_empty() {
            let new_start = rng.random_range(0..g.nodes.len());
            bot.curr_node = new_start;
            bot.next_node = *g.adj[new_start].first().unwrap_or(&new_start);
            bot.progress = 0.0;
            continue;
        }

        let seg_len = g.segment_length_meters(bot.curr_node, bot.next_node);
        bot.progress += STEP_METERS_PER_TICK / seg_len;

        while bot.progress >= 1.0 {
            bot.progress -= 1.0;
            let prev = bot.curr_node;
            bot.curr_node = bot.next_node;

            let neighbors = &g.adj[bot.curr_node];
            if neighbors.is_empty() {
                bot.next_node = bot.curr_node;
                bot.progress = 0.0;
                break;
            }

            let (curr_lat, curr_lon) = g.nodes[bot.curr_node];

            let nearby_rare = rare_items.iter().find(|r| {
                r.city_id == g.city_id
                    && (r.latitude - curr_lat).abs() < 0.008
                    && (r.longitude - curr_lon).abs() < 0.010
            });

            if let Some(target) = nearby_rare {
                bot.next_node = *neighbors
                    .iter()
                    .min_by(|&&a, &&b| {
                        let (la, loa) = g.nodes[a];
                        let (lb, lob) = g.nodes[b];
                        let da = (la - target.latitude).powi(2) + (loa - target.longitude).powi(2);
                        let db = (lb - target.latitude).powi(2) + (lob - target.longitude).powi(2);
                        da.partial_cmp(&db).unwrap()
                    })
                    .unwrap();
            } else if neighbors.len() > 1 {
                let choices: Vec<usize> = neighbors
                    .iter()
                    .copied()
                    .filter(|&n| n != prev)
                    .collect();
                bot.next_node = choices[rng.random_range(0..choices.len())];
            } else {
                bot.next_node = neighbors[0];
            }
        }
    }
}

async fn fetch_sim_config(client: &reqwest::Client, core_url: &str) -> SimulationConfigDTO {
    let url = format!("{core_url}/internal/simulation/config");
    if let Ok(resp) = client.get(&url).send().await {
        if let Ok(cfg) = resp.json::<SimulationConfigDTO>().await {
            return cfg;
        }
    }
    SimulationConfigDTO {
        mode: SimulationMode::Weekday,
        target_bots: SimulationMode::Weekday.target_bot_count(),
        rare_items: Vec::new(),
    }
}
