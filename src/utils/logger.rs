mod logger {
    use std::io::{self, Write};

    pub fn log_info(message: &str) {
        let _ = writeln!(io::stdout(), "INFO: {}", message);
    }

    pub fn log_error(message: &str) {
        let _ = writeln!(io::stderr(), "ERROR: {}", message);
    }
}