use std::env;
use std::process;
use utils::db;
use utils::cli;
use models::entity::Entity;

const DB_NAME: &str = "database.sqlite";

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        display_usage();
        process::exit(1);
    }

    let command = &args[1];
    let entity = Entity::new();

    db::initialize(DB_NAME).expect("Failed to initialize database");

    match command.as_str() {
        "create" => {
            entity.create(&args[2..]).expect("Failed to create entity");
        }
        "read" => {
            entity.read(&args[2..]).expect("Failed to read entity");
        }
        "update" => {
            entity.update(&args[2..]).expect("Failed to update entity");
        }
        "delete" => {
            entity.delete(&args[2..]).expect("Failed to delete entity");
        }
        _ => {
            display_usage();
            process::exit(1);
        }
    }

    entity.display().expect("Failed to display entity");
    db::close().expect("Failed to close database");
}

fn display_usage() {
    eprintln!("Usage: <command> [options]");
    eprintln!("Commands:");
    eprintln!("  create <options>");
    eprintln!("  read <options>");
    eprintln!("  update <options>");
    eprintln!("  delete <options>");
}