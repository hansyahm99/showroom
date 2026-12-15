use axum::{Json, extract::State};
use serde::Deserialize;
use sqlx::PgPool;

use super::password::verify_password;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(input): Json<LoginInput>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user: Option<(i32, String)> =
        sqlx::query_as("SELECT id, password_hash FROM users WHERE email =$1")
            .bind(&input.email)
            .fetch_optional(&pool)
            .await?;

    let ok = match user {
        Some((_, hash)) => verify_password(&input.password, &hash),
        None => false,
    };

    if !ok {
        return Err(AppError::Unauthorized);
    }

    Ok(Json(serde_json::json!({"message": "login berhasil"})))
}
