mod db {
    use rusqlite::{params, Connection, Result};

    pub fn initialize_db() -> Result<Connection> {
        let conn = Connection::open("database.db")?;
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