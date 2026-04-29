use axum::{extract::State, Json};

use crate::{
    state::AppState,
    utils::{response::ApiResponse, error::AppError},
};

pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<String>>, AppError> {

    Ok(Json(ApiResponse::success(
        format!("{} is running", state.app_name)
    )))
}