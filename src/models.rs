use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Student {
    pub id: u32,
    pub name: String,
}
