mod logging;
mod handlers;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    logging::init_logging()?; // initialize custom logging

    let app = apt::create_app(); // create the application router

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

