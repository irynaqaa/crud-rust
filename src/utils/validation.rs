// validation.rs

use std::error::Error;

#[derive(Debug)]
pub struct Pet {
    pub name: String,
    pub pet_type: String,
    pub picture_url: Option<String>,
}

// Validate individual pet data
pub fn validate_pet_data(pet: &Pet) -> Result<(), String> {
    validate_pet(pet)
}

// Validate batch of pet data
pub fn validate_batch_pet_data(pets: &[Pet]) -> Result<(), String> {
    for pet in pets {
        validate_pet(pet)?;
    }
    Ok(())
}

// Validate a single pet's required fields and business rules
fn validate_pet(pet: &Pet) -> Result<(), String> {
    if pet.name.is_empty() {
        return Err("Pet name cannot be empty".to_string());
    }
    if pet.pet_type.is_empty() {
        return Err("Pet type cannot be empty".to_string());
    }
    if let Some(picture_url) = &pet.picture_url {
        // Perform optional picture URL validation (e.g., regex match)
        if !picture_url.starts_with("http://") && !picture_url.starts_with("https://") {
            return Err("Picture URL must start with http:// or https://".to_string());
        }
    }
    Ok(())
}

// Batch validation of Pet instances
pub fn validate_pets(pets: &[Pet]) -> Result<(), String> {
    validate_batch_pet_data(pets)
}
