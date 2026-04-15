use rusqlite::{Connection, Result};
use crate::logger;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE
);
CREATE INDEX IF NOT EXISTS idx_users_email ON users (email);
";

pub fn init_db(conn: &mut Option<Connection>) -> Result<()> {
    if conn.is_none() {
        logger::log("Database connection is None.");
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(1),
            Some("Database connection is None.".to_string()),
        ));
    }

    let connection = conn.as_mut().unwrap();
    match connection.execute(SCHEMA, []) {
        Ok(_) => {
            logger::log("Database initialized successfully.");
            Ok(())
        }
        Err(e) => {
            logger::log(&format!("Failed to initialize database: {}", e));
            Err(e)
        }
    }
}