use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Pet {
    pub id: i32,
    pub name: String,
    pub type_: String,
    pub age: u8,
    pub owner: String,
    pub picture: String,
}

impl Pet {
    // Creates a new Pet instance
    pub fn new(id: i32, name: String, type_: String, age: u8, owner: String, picture: String) -> Self {
        Pet { id, name, type_, age, owner, picture }
    }
}
