use axum::{
    extract::{State, Path},
    Json,
};

use crate::{
    state::AppState,
    models::user::User,
    utils::{error::AppError, response::ApiResponse},
    services::user_service,
};

use tracing::info;

#[derive(serde::Deserialize)]
pub struct CreateUser {
    pub name: String,
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<ApiResponse<User>>, AppError> {

    info!("Creating user: {}", payload.name);

    let user = user_service::create_user(&state, payload.name)?;

    Ok(Json(ApiResponse::success(user)))
}

pub async fn get_users(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<User>>>, AppError> {

    info!("Fetching all users");

    let users = user_service::get_all_users(&state)?;

    Ok(Json(ApiResponse::success(users)))
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<ApiResponse<User>>, AppError> {
    info!("Fetching user with ID: {}", id);

    let user = user_service::get_user_by_id(&state, id)?;

    Ok(Json(ApiResponse::success(user)))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    info!("Deleting user with ID: {}", id);

    let deleted = user_service::delete_user(&state, id)?;

    if deleted {
        Ok(Json(ApiResponse::success("User deleted".into())))
    } else {
        Err(AppError::NotFound("User not found".into()))
    }
}