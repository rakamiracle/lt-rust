use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    models::Student,
    services::student_service,
    state::AppState,
};

#[derive(serde::Serialize)]
struct ErrorResponse {
    message: String,
}

pub async fn get_students(
    State(state): State<AppState>,
) -> Json<Vec<Student>> {
    Json(student_service::get_students(&state))
}

pub async fn create_student(
    State(state): State<AppState>,
    Json(student): Json<Student>,
) -> Result<Json<Student>, (StatusCode, Json<ErrorResponse>)> {
    student_service::create_student(&state, student)
        .map(Json)
        .map_err(|msg| {
            (
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse { message: msg }),
            )
        })
}

pub async fn update_student(
    Path(id): Path<u32>,
    State(state): State<AppState>,
    Json(payload): Json<Student>,
) -> Result<Json<Student>, (StatusCode, Json<ErrorResponse>)> {
    student_service::update_student(&state, id, payload.name)
        .map(Json)
        .map_err(|msg| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { message: msg }),
            )
        })
}

pub async fn delete_student(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    student_service::delete_student(&state, id)
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|msg| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { message: msg }),
            )
        })
}
