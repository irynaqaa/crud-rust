use actix_web::{web, App, HttpServer};
use crate::db::initialize_database;
use crate::handlers::{create_pet_handler, create_batch_pets_handler, retrieve_pet_handler, retrieve_all_pets_handler, update_pet_handler, delete_pet_handler};
use crate::handlers as pet_handler;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize the database connection
    initialize_database();

    // Set up the Actix web server
    HttpServer::new(|| {
        App::new()
            .route("/pets", web::post().to(create_pet_handler))
            .route("/pets/batch", web::post().to(create_batch_pets_handler))
            .route("/pets/{id}", web::get().to(retrieve_pet_handler))
            .route("/pets", web::get().to(retrieve_all_pets_handler))
            .route("/pets/{id}", web::put().to(update_pet_handler))
            .route("/pets/{id}", web::delete().to(delete_pet_handler))
            // Generic operations
            .route("/pets", web::post().to(pet_handler::handle_request))
            .route("/pets", web::get().to(pet_handler::handle_request))
            .route("/pets", web::put().to(pet_handler::handle_request))
            .route("/pets", web::delete().to(pet_handler::handle_request))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
