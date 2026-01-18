use axum::{Json, http::StatusCode};
use serde::Deserialize;

use crate::{
    models::{Role, User},
    services::jwt_service,
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

pub async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<String>, StatusCode> {
    // Dummy user (hardcode dulu)
    let admin = User {
        id: 1,
        username: "admin".to_string(),
        password: "admin123".to_string(),
        role: Role::ADMIN,
    };

    if payload.username == admin.username && payload.password == admin.password {
        let token = jwt_service::generate_token(&admin.username, admin.role);
        Ok(Json(token))
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}
