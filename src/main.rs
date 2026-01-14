use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[derive(Serialize, Deserialize, Clone)]
struct Student {
    id: u32,
    name: String,
}

#[derive(Clone)]
struct AppState {
    students: Arc<Mutex<Vec<Student>>>,
}

#[derive(Serialize)]
struct ErrorResponse {
    message: String,
}

fn validate_student(student: &Student) -> Result<(), String> {
    if student.name.trim().is_empty() {
        return Err("name tidak boleh kosong".to_string());
    }
    Ok(())
}

async fn root() -> &'static str {
    "Rust Backend CRUD Ready 🚀"
}

async fn get_students(
    State(state): State<AppState>,
) -> Json<Vec<Student>> {
    let students = state.students.lock().unwrap();
    Json(students.clone())
}

async fn create_student(
    State(state): State<AppState>,
    Json(student): Json<Student>,
) -> Result<Json<Student>, (StatusCode, Json<ErrorResponse>)> {
    validate_student(&student).map_err(|msg| {
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { message: msg }),
        )
    })?;

    let mut students = state.students.lock().unwrap();

    if students.iter().any(|s| s.id == student.id) {
        return Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                message: "ID sudah digunakan".to_string(),
            }),
        ));
    }

    students.push(student.clone());
    Ok(Json(student))
}

async fn update_student(
    Path(id): Path<u32>,
    State(state): State<AppState>,
    Json(payload): Json<Student>,
) -> Result<Json<Student>, (StatusCode, Json<ErrorResponse>)> {
    validate_student(&payload).map_err(|msg| {
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { message: msg }),
        )
    })?;

    let mut students = state.students.lock().unwrap();

    match students.iter_mut().find(|s| s.id == id) {
        Some(student) => {
            student.name = payload.name;
            Ok(Json(student.clone()))
        }
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                message: "Student tidak ditemukan".to_string(),
            }),
        )),
    }
}

async fn delete_student(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let mut students = state.students.lock().unwrap();
    let before = students.len();

    students.retain(|s| s.id != id);

    if students.len() == before {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                message: "Student tidak ditemukan".to_string(),
            }),
        ))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

#[tokio::main]
async fn main() {
    let state = AppState {
        students: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::new()
        .route("/", get(root))
        .route("/students", get(get_students).post(create_student))
        .route(
            "/students/:id",
            axum::routing::put(update_student).delete(delete_student),
        )
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
