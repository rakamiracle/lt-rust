use crate::models::Student;
use crate::state::AppState;

pub fn find_all(state: &AppState) -> Vec<Student> {
    state.students.lock().unwrap().clone()
}

pub fn insert(state: &AppState, student: Student) {
    state.students.lock().unwrap().push(student);
}

pub fn find_by_id(state: &AppState, id: u32) -> Option<Student> {
    state.students
        .lock()
        .unwrap()
        .iter()
        .find(|s| s.id == id)
        .cloned()
}

pub fn update(state: &AppState, id: u32, name: String) -> Option<Student> {
    let mut students = state.students.lock().unwrap();
    match students.iter_mut().find(|s| s.id == id) {
        Some(s) => {
            s.name = name;
            Some(s.clone())
        }
        None => None,
    }
}

pub fn delete(state: &AppState, id: u32) -> bool {
    let mut students = state.students.lock().unwrap();
    let before = students.len();
    students.retain(|s| s.id != id);
    before != students.len()
}

