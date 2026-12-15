use argon2::password_hash::rand_core::{OsRng, RngCore};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, header::SET_COOKIE},
};
use serde::Deserialize;
use sqlx::PgPool;

use super::password::verify_password;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

fn new_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(input): Json<LoginInput>,
) -> Result<(HeaderMap, Json<serde_json::Value>), AppError> {
    let user: Option<(i32, String)> =
        sqlx::query_as("SELECT id, password_hash FROM users WHERE email = $1")
            .bind(&input.email)
            .fetch_optional(&pool)
            .await?;

    let user_id = match user {
        Some((id, hash)) if verify_password(&input.password, &hash) => id,
        _ => return Err(AppError::Unauthorized),
    };

    let token = new_token();
    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at)
        VALUES ($1, $2, now() + interval '7 days')",
    )
    .bind(&token)
    .bind(user_id)
    .execute(&pool)
    .await?;

    let cookie = format!("session={token}; HttpOnly; SameSite=lax; Path=/; Max-Age=604800");
    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|e| AppError::Internal(e.to_string()))?,
    );

    Ok((
        headers,
        Json(serde_json::json!({"message": "login berhasil"})),
    ))
}

pub async fn logout(
    State(pool): State<PgPool>,
    req_headers: HeaderMap,
) -> Result<(HeaderMap, Json<serde_json::Value>), AppError> {
    if let Some(token) = super::middleware::session_token(&req_headers) {
        sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(token)
            .execute(&pool)
            .await?;
    }

    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        HeaderValue::from_static("session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0"),
    );
    Ok((
        headers,
        Json(serde_json::json!({"message": "logout berhasil"})),
    ))
}
