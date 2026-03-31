use actix_web::{web, HttpResponse, Responder};
use crate::db::{create_pet, create_batch_pets, retrieve_pet, retrieve_all_pets, update_pet, delete_pet};
use crate::models::Pet;

// Handler to create a new pet
async fn create_pet_handler(pet: web::Json<Pet>) -> impl Responder {
    match create_pet(pet.into_inner()).await {
        Ok(id) => HttpResponse::Created().json(id),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

// Handler to create a batch of pets
async fn create_batch_pets_handler(pets: web::Json<Vec<Pet>>) -> impl Responder {
    match create_batch_pets(pets.into_inner()).await {
        Ok(ids) => HttpResponse::Created().json(ids),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

// Handler to retrieve a pet by ID
async fn retrieve_pet_handler(pet_id: web::Path<i32>) -> impl Responder {
    match retrieve_pet(pet_id.into_inner()).await {
        Ok(pet) => HttpResponse::Ok().json(pet),
        Err(e) => HttpResponse::NotFound().body(e.to_string()),
    }
}

// Handler to retrieve all pets
async fn retrieve_all_pets_handler() -> impl Responder {
    match retrieve_all_pets().await {
        Ok(pets) => HttpResponse::Ok().json(pets),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

// Handler to update a pet by ID
async fn update_pet_handler(pet_id: web::Path<i32>, pet: web::Json<Pet>) -> impl Responder {
    match update_pet(pet_id.into_inner(), pet.into_inner()).await {
        Ok(_) => HttpResponse::Ok().body("Pet updated successfully"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

// Handler to delete a pet by ID
async fn delete_pet_handler(pet_id: web::Path<i32>) -> impl Responder {
    match delete_pet(pet_id.into_inner()).await {
        Ok(_) => HttpResponse::Ok().body("Pet deleted successfully"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}
