use axum::Router;
use tower_http::trace::TraceLayer;

use crate::routes;
use crate::state::AppState;

pub fn create_app() -> Router {
    // Initialize shared state
    let state = AppState::new();

    Router::new()
        .merge(routes::create_routes())
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}