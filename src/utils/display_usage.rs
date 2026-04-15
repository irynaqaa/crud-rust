use std::io::{self, Write};

const USAGE: &str = "Usage: <command> [options]";

fn display_usage() -> () {
    if let Err(e) = writeln!(io::stderr(), "{}", USAGE) {
        eprintln!("Error writing to stderr: {}", e);
    }
}