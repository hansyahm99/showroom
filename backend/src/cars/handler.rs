use axum::{extract::{Path, State}, http::StatusCode, Json};
use sqlx::PgPool;

use super::model::{Car, NewCar, UpdateCar};

pub async fn list_cars(State(pool) : State<PgPool>) -> Result <Json<Vec<Car>>, StatusCode> {
    let cars = sqlx::query_as::<_, Car>(
        "SELECT id, brand, model, year, price, sold FROM cars ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        eprintln!("query gagal: {e}"); 
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(cars))
}

pub async fn get_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Car>, StatusCode> {
    let car = sqlx::query_as::<_, Car>(
        "SELECT id, brand, model, year, price, sold FROM cars WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode:: INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(car))
}

pub async fn create_car(
    State(pool): State<PgPool>,
    Json(input): Json<NewCar>,
) -> Result<(StatusCode, Json<Car>), StatusCode> {
    if input.brand.trim().is_empty() || input.model.trim().is_empty() || input.price <= 0 {
        return Err(StatusCode::BAD_REQUEST);
    }
    
    let car = sqlx::query_as::<_, Car>(
        "INSERT INTO cars (brand, model, year, price) VALUES ($1, $2, $3, $4)
        RETURNING id, brand, model, year, price, sold"
    )
    .bind(input.brand)
    .bind(input.model)
    .bind(input.year)
    .bind(input.price)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(car)))
}

pub async fn update_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(input): Json<UpdateCar>,
) -> Result<Json<Car>, StatusCode> {
    if input.brand.trim().is_empty() || input.model.trim().is_empty() || input.price <= 0 { 
        return Err(StatusCode::BAD_REQUEST);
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
.await
.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
.ok_or(StatusCode::NOT_FOUND)?;

Ok(Json(car))

}

pub async fn delete_car(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query("DELETE FROM cars WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| {
            eprintln!("delet gagal: {e}");
            StatusCode::INTERNAL_SERVER_ERROR})?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    
    Ok(StatusCode::NO_CONTENT)
}

