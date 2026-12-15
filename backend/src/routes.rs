use axum::{
    Router,
    routing::{get, post, put},
};
use sqlx::PgPool;

use crate::auth::handler::login;
use crate::cars::handler::{create_car, delete_car, get_car, list_cars, update_car};

pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/cars", get(list_cars))
        .route("/api/cars/{id}", get(get_car))
        .route("/api/admin/cars", post(create_car))
        .route("/api/auth/login", post(login))
        .route("/api/admin/cars/{id}", put(update_car).delete(delete_car))
        .with_state(pool)
}
