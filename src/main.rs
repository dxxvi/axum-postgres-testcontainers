use std::net::SocketAddr;

mod logging;
mod handlers;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize custom logging
    logging::init_logging()?;

    // Create the application router
    let app = apt::create_app();

    // Get the port from environment variable or use default
    let port = std::env::var("SERVER_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("SERVER_PORT must be a valid number");

    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    println!("🚀 Server starting on http://{}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

