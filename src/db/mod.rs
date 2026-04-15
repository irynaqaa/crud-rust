mod db {
    use std::error::Error;
    use rusqlite::{params, Connection};

    pub fn init_db(db_path: &str) -> Result<Connection, Box<dyn Error>> {
        let conn = Connection::open(db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                age INTEGER
            )",
            params![],
        )?;
        Ok(conn)
    }
}