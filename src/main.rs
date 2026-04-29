mod app;
mod state;
mod routes;
mod handlers;
mod models;
mod services;
mod utils;

use tokio::net::TcpListener;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // 🔥 Initialize logging system
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    tracing::info!("Starting Axum server...");

    let app = app::create_app();

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind address");

    tracing::info!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Server failed");
}