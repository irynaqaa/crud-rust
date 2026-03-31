use rusqlite::{Connection, Result};

#[derive(Debug, Serialize, Deserialize)]
pub struct Pet {
    pub id: i32,
    pub name: String,
    pub age: i32,
    pub kind: String,
}

pub fn initialize_database() -> Result<Connection> {
    let conn = Connection::open("pets.db")?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pets (
            id INTEGER PRIMARY KEY, 
            name TEXT NOT NULL,
            age INTEGER NOT NULL,
            kind TEXT NOT NULL
        )",
        [],
    )?;
    Ok(conn)
}

pub fn create_pet(conn: &Connection, pet: &Pet) -> Result<i32, String> {
    conn.execute(
        "INSERT INTO pets (name, age, kind) VALUES (?1, ?2, ?3)",
        rusqlite::params![pet.name, pet.age, pet.kind],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    Ok(id as i32)
}

pub fn create_batch_pets(conn: &Connection, pets: &[Pet]) -> Result<Vec<i32>, String> {
    let mut pet_ids = Vec::new();
    conn.execute_batch("BEGIN TRANSACTION;")?;
    for pet in pets {
        let id = create_pet(conn, pet)?;
        pet_ids.push(id);
    }
    conn.execute_batch("COMMIT;")?;
    Ok(pet_ids)
}

pub fn retrieve_pet(conn: &Connection, id: i32) -> Result<Pet, String> {
    let mut stmt = conn.prepare("SELECT id, name, age, kind FROM pets WHERE id = ?1")?;
    let pet_iter = stmt.query_map(rusqlite::params![id], |row| {
        Ok(Pet {
            id: row.get(0)?,
            name: row.get(1)?,
            age: row.get(2)?,
            kind: row.get(3)?,
        })
    })?;
    pet_iter.last().ok_or_else(|| "Pet not found".to_string())?
}

pub fn retrieve_all_pets(conn: &Connection) -> Result<Vec<Pet>, String> {
    let mut stmt = conn.prepare("SELECT id, name, age, kind FROM pets")?;
    let pet_iter = stmt.query_map([], |row| {
        Ok(Pet {
            id: row.get(0)?,
            name: row.get(1)?,
            age: row.get(2)?,
            kind: row.get(3)?,
        })
    })?;
    let mut pets = Vec::new();
    for pet in pet_iter {
        pets.push(pet?);
    }
    Ok(pets)
}

pub fn update_pet(conn: &Connection, id: i32, pet: &Pet) -> Result<(), String> {
    conn.execute(
        "UPDATE pets SET name = ?1, age = ?2, kind = ?3 WHERE id = ?4",
        rusqlite::params![pet.name, pet.age, pet.kind, id],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_pet(conn: &Connection, id: i32) -> Result<(), String> {
    conn.execute("DELETE FROM pets WHERE id = ?1", rusqlite::params![id])?;
    Ok(())
}
