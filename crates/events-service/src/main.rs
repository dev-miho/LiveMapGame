mod handlers;
mod routes;
pub mod spawner;
mod state;

use crate::routes::create_router;
use crate::state::AppState;
use redis::AsyncCommands;

const TEAMS: &[&str] = &["red", "blue", "green", "yellow"];
const CITIES: &[&str] = &["skopje", "bitola", "ohrid", "tetovo", "kumanovo"];

#[tokio::main]
async fn main() {
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let bind_addr =
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".to_string());

    let client = redis::Client::open(redis_url).unwrap();
    let mut redis_conn = redis::aio::ConnectionManager::new(client)
        .await
        .expect("Failed connecting to redis");

    for team in TEAMS {
        let _: () = redis_conn.zincr("scores:global", *team, 0).await.unwrap_or(());
        for city in CITIES {
            let key = format!("scores:city:{city}");
            let _: () = redis_conn.zincr(&key, *team, 0).await.unwrap_or(());
        }
    }

    let state = AppState::new(redis_conn);
    tokio::spawn(spawner::run_spawner(state.clone()));
    let app = create_router(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    println!("Server started on http://{bind_addr}");
    axum::serve(listener, app).await.unwrap();
}
