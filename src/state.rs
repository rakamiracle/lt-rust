use crate::models::Student;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub students: Arc<Mutex<Vec<Student>>>,
}

