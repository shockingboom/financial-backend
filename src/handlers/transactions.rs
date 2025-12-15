use actix_web::{web, HttpResponse, Result};

use crate::db::{self, DbPool};
use crate::models::{CreateTransaction, TransactionFilter};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/transactions")
            .route("", web::get().to(get_all))
            .route("", web::post().to(create))
            .route("/{id}", web::delete().to(delete)),
    );
}

async fn get_all(
    pool: web::Data<DbPool>,
    query: web::Query<TransactionFilter>,
) -> Result<HttpResponse> {
    match db::get_transactions(&pool, query.into_inner()) {
        Ok(transactions) => Ok(HttpResponse::Ok().json(transactions)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn create(
    pool: web::Data<DbPool>,
    body: web::Json<CreateTransaction>,
) -> Result<HttpResponse> {
    match db::create_transaction(&pool, body.into_inner()) {
        Ok(transaction) => Ok(HttpResponse::Created().json(transaction)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn delete(pool: web::Data<DbPool>, path: web::Path<String>) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::delete_transaction(&pool, &id) {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Transaction not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}
