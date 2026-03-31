use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde_json::{json, Value};
use your_crate::db;
use your_crate::validation::{validate_pet, validate_pets};

#[async_trait::async_trait]
pub trait PetHandler {
    async fn handle_request(req: HttpRequest) -> impl Responder {
        match req.method().as_str() {
            "POST" => {
                let body: Value = web::Json::<Value>::from_request(&req).await.unwrap();
                if body.is_array() {
                    let pets = body.as_array().unwrap();
                    let validation_results = validate_pets(pets);
                    if validation_results.is_ok() {
                        let transaction = db::begin_transaction().await;
                        for pet in pets {
                            db::insert_pet(pet, &transaction).await.unwrap();
                        }
                        transaction.commit().await;
                        HttpResponse::Created().finish()
                    } else {
                        HttpResponse::BadRequest().json(validation_results.unwrap_err())
                    }
                } else {
                    let pet = body.as_object().unwrap();
                    let validation_result = validate_pet(pet);
                    if validation_result.is_ok() {
                        let pet_id = db::insert_pet(pet, &transaction).await.unwrap();
                        HttpResponse::Created().json(json!({"id": pet_id}))
                    } else {
                        HttpResponse::BadRequest().json(validation_result.unwrap_err())
                    }
                }
            }
            "GET" => {
                let pet_id = req.query_string().parse::<i32>().unwrap();
                match db::fetch_pet(pet_id).await {
                    Ok(pet) => HttpResponse::Ok().json(pet),
                    Err(_) => HttpResponse::NotFound().finish(),
                }
            }
            "PUT" => {
                let pet_id = req.query_string().parse::<i32>().unwrap();
                let body: Value = web::Json::<Value>::from_request(&req).await.unwrap();
                let validation_result = validate_pet(&body);
                if validation_result.is_ok() {
                    db::update_pet(pet_id, &body).await;
                    HttpResponse::Ok().json(json!({"status": "success"}))
                } else {
                    HttpResponse::BadRequest().json(validation_result.unwrap_err())
                }
            }
            "DELETE" => {
                let pet_id = req.query_string().parse::<i32>().unwrap();
                match db::delete_pet(pet_id).await {
                    Ok(_) => HttpResponse::Ok().finish(),
                    Err(_) => HttpResponse::NotFound().finish(),
                }
            }
            _ => HttpResponse::MethodNotAllowed().finish(),
        }
    }
}
