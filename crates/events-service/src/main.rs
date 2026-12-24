use crate::routes::create_router;
use crate::state::{AppState};


mod routes;
mod state;
mod handlers;
pub mod spawner;

#[tokio::main]
async fn main() {
            let client = redis::Client::open("redis://127.0.0.1:6379").unwrap();
            let redis_conn = redis::aio::ConnectionManager::new(client)
                .await.expect("Failed connecting to redis ");
           let state = AppState::new(redis_conn);
           let app = create_router(state);
           let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
           println!("Server started on http://127.0.0.1:3001");
           axum::serve(listener,app).await.unwrap();

}
