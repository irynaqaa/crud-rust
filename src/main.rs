use rusqlite::{params, Connection, Result};
use std::env;

const DB_NAME: &str = "database.db";

mod database;
mod utils;

fn initialize_db() -> Result<Connection> {
    let conn = Connection::open(DB_NAME)?;
    database::init_db(&conn)?;
    Ok(conn)
}

fn main() {
    let conn = initialize_db().unwrap_or_else(|err| {
        eprintln!("Error initializing database: {}", err);
        std::process::exit(1);
    });

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        utils::display_usage();
        return;
    }

    match args[1].as_str() {
        "create" => {
            if args.len() != 3 || args[2].is_empty() {
                utils::display_usage();
                return;
            }
            let name = &args[2];
            database::create_entity(&conn, name).unwrap();
        }
        "read" => {
            if args.len() != 3 {
                utils::display_usage();
                return;
            }
            let id: i32 = args[2].parse().unwrap_or(-1);
            if id <= 0 {
                utils::display_usage();
                return;
            }
            database::read_entity(&conn, id).unwrap();
        }
        "update" => {
            if args.len() != 4 {
                utils::display_usage();
                return;
            }
            let id: i32 = args[2].parse().unwrap_or(-1);
            if id <= 0 {
                utils::display_usage();
                return;
            }
            let name = &args[3];
            database::update_entity(&conn, id, name).unwrap();
        }
        "delete" => {
            if args.len() != 3 {
                utils::display_usage();
                return;
            }
            let id: i32 = args[2].parse().unwrap_or(-1);
            if id <= 0 {
                utils::display_usage();
                return;
            }
            database::delete_entity(&conn, id).unwrap();
        }
        _ => {
            utils::display_usage();
        }
    }

    database::output_table(&conn).unwrap();
}