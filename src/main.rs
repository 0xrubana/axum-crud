mod error;
mod todo;

use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://todos.db".to_string());
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

    // File database dibuat otomatis jika belum ada.
    let options = SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    todo::create_table(&pool).await?;

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("Server berjalan di http://{}", listener.local_addr()?);
    axum::serve(listener, todo::router(pool)).await?;

    Ok(())
}
