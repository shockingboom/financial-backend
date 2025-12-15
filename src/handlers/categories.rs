use actix_web::{web, HttpResponse, Result};

use crate::db::{self, DbPool};
use crate::models::{CreateCategory, UpdateCategory};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/categories")
            .route("", web::get().to(get_all))
            .route("", web::post().to(create))
            .route("/{id}", web::put().to(update))
            .route("/{id}", web::delete().to(delete)),
    );
}

async fn get_all(pool: web::Data<DbPool>) -> Result<HttpResponse> {
    match db::get_all_categories(&pool) {
        Ok(categories) => Ok(HttpResponse::Ok().json(categories)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn create(pool: web::Data<DbPool>, body: web::Json<CreateCategory>) -> Result<HttpResponse> {
    match db::create_category(&pool, body.into_inner()) {
        Ok(category) => Ok(HttpResponse::Created().json(category)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn update(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    body: web::Json<UpdateCategory>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::update_category(&pool, &id, body.into_inner()) {
        Ok(true) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "Category updated"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Category not found or is a default category"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn delete(pool: web::Data<DbPool>, path: web::Path<String>) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::delete_category(&pool, &id) {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Category not found or is a default category"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}
