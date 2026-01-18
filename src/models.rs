use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Role {
    ADMIN,
    USER,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct User {
    pub id: u32,
    pub username: String,
    pub password: String, // plain dulu (nanti bisa bcrypt)
    pub role: Role,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Student {
    pub id: u32,
    pub name: String,
}
