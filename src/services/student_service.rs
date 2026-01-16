use crate::{
    models::Student,
    repositories::student_repository as repo,
    state::AppState,
};

pub fn validate(student: &Student) -> Result<(), String> {
    if student.name.trim().is_empty() {
        return Err("name tidak boleh kosong".to_string());
    }
    Ok(())
}

pub fn create_student(state: &AppState, student: Student) -> Result<Student, String> {
    validate(&student)?;

    if repo::find_by_id(state, student.id).is_some() {
        return Err("ID sudah digunakan".to_string());
    }

    repo::insert(state, student.clone());
    Ok(student)
}

pub fn get_students(state: &AppState) -> Vec<Student> {
    repo::find_all(state)
}

pub fn update_student(
    state: &AppState,
    id: u32,
    name: String,
) -> Result<Student, String> {
    if name.trim().is_empty() {
        return Err("name tidak boleh kosong".to_string());
    }

    repo::update(state, id, name)
        .ok_or("Student tidak ditemukan".to_string())
}

pub fn delete_student(state: &AppState, id: u32) -> Result<(), String> {
    if repo::delete(state, id) {
        Ok(())
    } else {
        Err("Student tidak ditemukan".to_string())
    }
}
