use axum::{
    extract::State,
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

async fn root() -> &'static str {
    "Rust Backend with State 🚀"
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
) -> Json<Student> {
    let mut students = state.students.lock().unwrap();
    students.push(student.clone());
    Json(student)
}

#[tokio::main]
async fn main() {
    let state = AppState {
        students: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::new()
        .route("/", get(root))
        .route("/students", get(get_students).post(create_student))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
