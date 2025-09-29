use apt::logging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    logging::init_logging()?; // initialize custom logging

    // Create database connection pool
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgresql://localhost/apt".to_string());

    let pool = sqlx::PgPool::connect(&database_url).await?;

    let app = apt::create_app(pool).await; // create the application router

    // Get the port from environment variable or use default
    let port = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("SERVER_PORT must be a valid number");

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));

    tracing::info!("🚀 Server starting on http://{}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
