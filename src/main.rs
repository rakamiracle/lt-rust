mod handlers;
mod models;
mod repositories;
mod services;
mod state;

use axum::{routing::get, Router};
use handlers::student_handler;
use state::AppState;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let state = AppState {
        students: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::new()
        .route("/", get(|| async { "Rust Backend Layered 🚀" }))
        .route(
            "/students",
            get(student_handler::get_students)
                .post(student_handler::create_student),
        )
        .route(
            "/students/:id",
            axum::routing::put(student_handler::update_student)
                .delete(student_handler::delete_student),
        )
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
