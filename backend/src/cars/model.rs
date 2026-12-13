use serde::{Deserialize, Serialize};

#[derive(Serialize, sqlx::FromRow)]

pub struct Car {
    pub id: i32,
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub price: i64,
    pub sold: bool,
}

#[derive(Deserialize)]
pub struct NewCar {
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub price: i64,
}

#[derive(Deserialize)]
pub struct UpdateCar {
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub price: i64,
    pub sold: bool,
}

