use axum::{
    Router, middleware,
    routing::{get, post, put},
};
use sqlx::PgPool;

use crate::auth::handler::{login, logout};
use crate::auth::middleware::require_admin;
use crate::cars::handler::{create_car, delete_car, get_car, list_cars, update_car};

pub fn create_router(pool: PgPool) -> Router {
    let admin = Router::new()
        .route("/api/admin/cars", post(create_car))
        .route("/api/admin/cars/{id}", put(update_car).delete(delete_car))
        .route_layer(middleware::from_fn_with_state(pool.clone(), require_admin));

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/cars", get(list_cars))
        .route("/api/cars/{id}", get(get_car))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .merge(admin)
        .with_state(pool)
}
