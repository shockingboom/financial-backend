use actix_web::{web, HttpResponse, Result};
use serde::Deserialize;

use crate::db::{self, DbPool};
use crate::models::AnalyticsSummary;

#[derive(Deserialize)]
pub struct AnalyticsQuery {
    pub month: Option<i32>,
    pub year: Option<i32>,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/analytics")
            .route("/summary", web::get().to(get_summary))
            .route("/trends", web::get().to(get_trends)),
    );
}

async fn get_summary(
    pool: web::Data<DbPool>,
    query: web::Query<AnalyticsQuery>,
) -> Result<HttpResponse> {
    let now = chrono::Local::now();
    let month = query
        .month
        .unwrap_or(now.format("%m").to_string().parse().unwrap_or(1));
    let year = query
        .year
        .unwrap_or(now.format("%Y").to_string().parse().unwrap_or(2024));

    let summary = match db::get_financial_summary(&pool) {
        Ok(s) => s,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            })))
        }
    };

    let income_by_category = match db::get_category_summary(&pool, "income", month, year) {
        Ok(c) => c,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            })))
        }
    };

    let expense_by_category = match db::get_category_summary(&pool, "expense", month, year) {
        Ok(c) => c,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            })))
        }
    };

    let monthly_trends = match db::get_monthly_trends(&pool, 12) {
        Ok(t) => t,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string()
            })))
        }
    };

    Ok(HttpResponse::Ok().json(AnalyticsSummary {
        summary,
        income_by_category,
        expense_by_category,
        monthly_trends,
    }))
}

#[derive(Deserialize)]
pub struct TrendsQuery {
    pub months: Option<i32>,
}

async fn get_trends(
    pool: web::Data<DbPool>,
    query: web::Query<TrendsQuery>,
) -> Result<HttpResponse> {
    let months = query.months.unwrap_or(12);

    match db::get_monthly_trends(&pool, months) {
        Ok(trends) => Ok(HttpResponse::Ok().json(trends)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        }))),
    }
}
