use actix_web::{web, HttpResponse, Result};
use serde::Deserialize;

use crate::db::{self, DbPool};
use crate::models::CreateBudget;

#[derive(Deserialize)]
pub struct BudgetQuery {
    pub month: i32,
    pub year: i32,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/budgets")
            .route("", web::get().to(get_all))
            .route("", web::post().to(create_or_update))
            .route("/{id}", web::delete().to(delete)),
    );
}

async fn get_all(pool: web::Data<DbPool>, query: web::Query<BudgetQuery>) -> Result<HttpResponse> {
    match db::get_budgets(&pool, query.month, query.year) {
        Ok(budgets) => Ok(HttpResponse::Ok().json(budgets)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn create_or_update(
    pool: web::Data<DbPool>,
    body: web::Json<CreateBudget>,
) -> Result<HttpResponse> {
    match db::create_or_update_budget(&pool, body.into_inner()) {
        Ok(budget) => Ok(HttpResponse::Ok().json(budget)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}

async fn delete(pool: web::Data<DbPool>, path: web::Path<String>) -> Result<HttpResponse> {
    let id = path.into_inner();
    match db::delete_budget(&pool, &id) {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Budget not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}
