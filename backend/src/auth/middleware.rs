use axum::{
    extract::{Request, State},
    http::{HeaderMap, header::COOKIE},
    middleware::Next,
    response::Response,
};
use sqlx::PgPool;

use crate::error::AppError;

pub fn session_token(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(COOKIE)?.to_str().ok()?;
    cookies
        .split(';')
        .map(|c| c.trim())
        .find_map(|c| c.strip_prefix("session="))
        .map(|t| t.to_string())
}

pub async fn require_admin(
    State(pool): State<PgPool>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = session_token(req.headers()).ok_or(AppError::Unauthorized)?;

    let found: Option<i32> = sqlx::query_scalar(
        "SELECT user_id FROM sessions WHERE token = $1 AND expires_at > now ()",
    )
    .bind(token)
    .fetch_optional(&pool)
    .await?;

    if found.is_none() {
        return Err(AppError::Unauthorized);
    }

    Ok(next.run(req).await)
}
