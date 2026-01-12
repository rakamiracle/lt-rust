use axum::{
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

#[derive(Serialize, Deserialize)]
struct Student {
    id: u32,
    name: String,
}

async fn root() -> &'static str {
    "Rust Backend is running 🚀"
}

async fn get_students() -> Json<Vec<Student>> {
    let students = vec![
        Student {
            id: 1,
            name: "Raka".to_string(),
        },
        Student {
            id: 2,
            name: "Sabri".to_string(),
        },
    ];

    Json(students)
}

async fn create_student(Json(student): Json<Student>) -> Json<Student> {
    Json(student)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/students", get(get_students).post(create_student));

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
