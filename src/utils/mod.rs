pub mod utils {
    use std::num::ParseIntError;

    pub fn validate_non_empty(input: &str) -> bool {
        !input.is_empty()
    }

    pub fn validate_positive_integer(input: &str) -> Result<u32, ParseIntError> {
        let value: u32 = input.parse()?;
        if value > 0 {
            Ok(value)
        } else {
            Err(ParseIntError::from(std::num::IntErrorKind::InvalidDigit))
        }
    }

    pub fn display_usage() {
        println!("Usage Instructions:");
        println!("Command formats:");
        println!("  command <options>");
        println!("Examples of usage:");
        println!("  command --option value");
        println!("  command --help");
    }
}