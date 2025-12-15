use actix_web::{web, HttpResponse, Result};
use serde::Deserialize;

use crate::db::{self, DbPool};
use crate::models::{CreateWallet, UpdateWallet};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/wallets")
            .route("", web::get().to(get_all))
            .route("", web::post().to(create))
            .route("/{id}", web::get().to(get_by_id))
            .route("/{id}", web::put().to(update))
            .route("/{id}", web::delete().to(delete)),
    );
}

async fn get_all(pool: web::Data<DbPool>) -> Result<HttpResponse> {
    match db::get_all_wallets(&pool) {
        Ok(wallets) => Ok(HttpResponse::Ok().json(wallets)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn get_by_id(pool: web::Data<DbPool>, path: web::Path<String>) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::get_wallet_by_id(&pool, &id) {
        Ok(Some(wallet)) => Ok(HttpResponse::Ok().json(wallet)),
        Ok(None) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Wallet not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn create(pool: web::Data<DbPool>, body: web::Json<CreateWallet>) -> Result<HttpResponse> {
    match db::create_wallet(&pool, body.into_inner()) {
        Ok(wallet) => Ok(HttpResponse::Created().json(wallet)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn update(
    pool: web::Data<DbPool>,
    path: web::Path<String>,
    body: web::Json<UpdateWallet>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::update_wallet(&pool, &id, body.into_inner()) {
        Ok(Some(wallet)) => Ok(HttpResponse::Ok().json(wallet)),
        Ok(None) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Wallet not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn delete(pool: web::Data<DbPool>, path: web::Path<String>) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::delete_wallet(&pool, &id) {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Wallet not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}
