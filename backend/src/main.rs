mod auth;
mod cars;
mod error;
mod routes;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL belum diisi");

    let pool = sqlx::PgPool::connect(&url)
        .await
        .expect("gagal connect to database");
    sqlx::migrate!().run(&pool).await.expect("migrasi gagal");

    let args: Vec<String> = std::env::args().collect();
    if args.len() == 4 && args[1] == "create-admin" {
        let hash = auth::password::hash_password(&args[3]).expect("gagal hash password");
        sqlx::query("INSERT INTO users (email, password_hash) VALUES ($1, $2)")
            .bind(&args[2])
            .bind(&hash)
            .execute(&pool)
            .await
            .expect("gagal membuat admin");
        println!("Admin {} dibuat", args[2]);
        return;
    }

    let app = routes::create_router(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("gagal membuka port");

    println!("Server jalan di http://localhost:3001");

    axum::serve(listener, app).await.expect("Server Error");
}
