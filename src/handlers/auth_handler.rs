use axum::{Json, http::StatusCode};
use serde::Deserialize;

use crate::{
    services::{auth_service, jwt_service},
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

pub async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<String>, StatusCode> {

    let user = auth_service::get_dummy_admin();

    if payload.username != user.username {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let valid = auth_service::verify_password(
        &payload.password,
        &user.password,
    );

    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = jwt_service::generate_token(&user.username, user.role);
    Ok(Json(token))
}
