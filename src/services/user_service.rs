use crate::{
    models::user::User,
    state::AppState,
    utils::error::AppError,
};

pub fn create_user(
    state: &AppState,
    name: String,
) -> Result<User, AppError> {

    let mut users = state.users
        .lock()
        .map_err(|_| AppError::InternalServerError(
            "Failed to acquire lock".to_string()
        ))?;

    let id = users.len() as u64 + 1;

    let user = User { id, name };
    users.push(user.clone());

    Ok(user)
}

pub fn get_all_users(state: &AppState) -> Result<Vec<User>, AppError> {
    let users = state.users
        .lock()
        .map_err(|_| AppError::InternalServerError(
            "Failed to acquire lock".to_string()
        ))?;

    Ok(users.clone())
}

pub fn get_user_by_id(
    state: &AppState,
    id: u64,
) -> Result<User, AppError> {

    let users = state.users
        .lock()
        .map_err(|_| AppError::InternalServerError(
            "Failed to acquire lock".to_string()
        ))?;

    users
        .iter()
        .find(|u| u.id == id)
        .cloned()
        .ok_or(AppError::NotFound("User not found".into()))
}

pub fn delete_user(
    state: &AppState,
    id: u64,
) -> Result<bool, AppError> {

    let mut users = state.users
        .lock()
        .map_err(|_| AppError::InternalServerError(
            "Failed to acquire lock".to_string()
        ))?;

    let initial_len = users.len();

    users.retain(|u| u.id != id);

    Ok(users.len() != initial_len)
}