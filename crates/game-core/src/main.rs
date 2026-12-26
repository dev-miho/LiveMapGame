use sqlx::postgres::PgPoolOptions;

use state::{AppState, SharedState};
mod events_sync;
mod handlers;
mod routes;
mod state;
#[tokio::main]
async fn main() {
    let db_url = "postgres://game:gamepass@127.0.0.1:5432/livemap";
    let events_url = "http://127.0.0.1:3001".to_string();
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(db_url)
        .await
        .expect("Failed connection to Postgres");

    sqlx::migrate!("../../migrations")
        .run(&db)
        .await
        .expect("Migrations Failed");

    let state: SharedState = AppState::new(db, events_url);
    tokio::spawn(events_sync::run_events_sync(state.clone()));
    let app = routes::create_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("game-core slusa na http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
