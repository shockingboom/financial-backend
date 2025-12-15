pub mod analytics;
pub mod budgets;
pub mod categories;
pub mod transactions;
pub mod wallets;

use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .configure(wallets::configure)
            .configure(categories::configure)
            .configure(transactions::configure)
            .configure(budgets::configure)
            .configure(analytics::configure),
    );
}
