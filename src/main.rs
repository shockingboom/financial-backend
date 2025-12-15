mod db;
mod handlers;
mod models;

use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpResponse, HttpServer};
use log::info;
use std::env;

use db::DbPool;
use handlers::configure_routes;

/// Health check endpoint
async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "Financial Tracker API",
        "version": "0.1.0"
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Configuration
    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a number");
    let db_path = env::var("DATABASE_PATH").unwrap_or_else(|_| "financial.db".to_string());

    // Initialize database
    let pool: DbPool = db::init_db(&db_path).expect("Failed to initialize database");

    info!(
        "🚀 Starting Financial Tracker API server at http://{}:{}",
        host, port
    );
    info!("📁 Database: {}", db_path);

    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(cors)
            .wrap(middleware::Logger::default())
            // Health check
            .route("/health", web::get().to(health_check))
            // API routes
            .configure(configure_routes)
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
