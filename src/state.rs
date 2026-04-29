use std::sync::{Arc, Mutex};
use crate::models::user::User;

#[derive(Clone)]
pub struct AppState {
    pub app_name: String,
    pub users: Arc<Mutex<Vec<User>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            app_name: "Axum Production App".to_string(),
            users: Arc::new(Mutex::new(Vec::new())),
        }
    }
}