mod db {
    use rusqlite::{params, Connection, Result};

    pub fn initialize_db() -> Result<Connection> {
        let conn = Connection::open("my_database.db")?;
        init_db(&conn)?;
        Ok(conn)
    }

    fn init_db(conn: &Connection) -> Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT NOT NULL UNIQUE
            )",
            params![],
        )?;
        Ok(())
    }
}