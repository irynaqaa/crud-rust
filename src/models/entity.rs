mod entity {
    use rusqlite::{params, Connection, Result};

    #[derive(Debug)]
    pub struct Entity {
        pub id: i32,
        pub name: String,
    }

    impl Entity {
        pub fn create(conn: &Connection, name: &str) -> Result<Entity> {
            conn.execute(
                "INSERT INTO entities (name) VALUES (?1)",
                params![name],
            )?;
            let id = conn.last_insert_rowid();
            Ok(Entity { id: id as i32, name: name.to_string() })
        }

        pub fn read(conn: &Connection, id: i32) -> Result<Entity> {
            let mut stmt = conn.prepare("SELECT id, name FROM entities WHERE id = ?1")?;
            let entity = stmt.query_row(params![id], |row| {
                Ok(Entity {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })?;
            Ok(entity)
        }

        pub fn update(conn: &Connection, id: i32, name: &str) -> Result<()> {
            conn.execute(
                "UPDATE entities SET name = ?1 WHERE id = ?2",
                params![name, id],
            )?;
            Ok(())
        }

        pub fn remove(conn: &Connection, id: i32) -> Result<()> {
            conn.execute("DELETE FROM entities WHERE id = ?1", params![id])?;
            Ok(())
        }

        pub fn output_table(conn: &Connection) -> Result<()> {
            let mut stmt = conn.prepare("SELECT id, name FROM entities")?;
            let entity_iter = stmt.query_map([], |row| {
                Ok(Entity {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            })?;

            for entity in entity_iter {
                let entity = entity?;
                println!("ID: {}, Name: {}", entity.id, entity.name);
            }
            Ok(())
        }
    }
}