use bcrypt::{hash, verify, DEFAULT_COST};
use crate::models::{Role, User};

pub fn hash_password(password: &str) -> String {
    hash(password, DEFAULT_COST).expect("hash gagal")
}

pub fn verify_password(password: &str, hashed: &str) -> bool {
    verify(password, hashed).unwrap_or(false)
}

// Dummy user (nanti dari DB)
pub fn get_dummy_admin() -> User {
    User {
        id: 1,
        username: "admin".to_string(),
        password: hash_password("admin123"),
        role: Role::ADMIN,
    }
}
