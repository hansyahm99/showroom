use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use super::model::{Car, NewCar, UpdateCar};
use crate::error::AppError;

pub async fn list_cars(State(pool): State<PgPool>) -> Result<Json<Vec<Car>>, AppError> {
    let cars = sqlx::query_as::<_, Car>(
        "SELECT id, brand, model, year, price, sold FROM cars ORDER BY id",
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(cars))
}

pub async fn get_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Car>, AppError> {
    let car = sqlx::query_as::<_, Car>(
        "SELECT id, brand, model, year, price, sold FROM cars WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(car))
}

pub async fn create_car(
    State(pool): State<PgPool>,
    Json(input): Json<NewCar>,
) -> Result<(StatusCode, Json<Car>), AppError> {
    if input.brand.trim().is_empty() || input.model.trim().is_empty() || input.price <= 0 {
        return Err(AppError::BadRequest(
            "bran, model, dan harga wajib valid".to_string(),
        ));
    }

    let car = sqlx::query_as::<_, Car>(
        "INSERT INTO cars (brand, model, year, price) VALUES ($1, $2, $3, $4)
        RETURNING id, brand, model, year, price, sold",
    )
    .bind(input.brand)
    .bind(input.model)
    .bind(input.year)
    .bind(input.price)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(car)))
}

pub async fn update_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(input): Json<UpdateCar>,
) -> Result<Json<Car>, AppError> {
    if input.brand.trim().is_empty() || input.model.trim().is_empty() || input.price <= 0 {
        return Err(AppError::BadRequest(
            "brand, model, dan harga wajib valid".to_string(),
        ));
    }

    let car = sqlx::query_as::<_, Car>(
        "UPDATE cars SET brand = $1, model = $2, year = $3, price = $4, sold = $5
        WHERE id = $6
        RETURNING id, brand, model, year, price, sold",
    )
    .bind(input.brand)
    .bind(input.model)
    .bind(input.year)
    .bind(input.price)
    .bind(input.sold)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(car))
}

pub async fn delete_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM cars WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}
