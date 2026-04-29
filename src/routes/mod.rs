use axum::Router;

pub mod health;
pub mod user;

pub fn create_routes() -> Router<crate::state::AppState> {
    Router::new()
        .merge(health::routes())
        .merge(user::routes())
}