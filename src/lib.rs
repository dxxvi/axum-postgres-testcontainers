// Re-export modules for testing
pub mod logging;
pub mod handlers;

// Re-export specific functions needed for testing
pub use logging::{set_module_log_level, get_module_log_level, init_logging};

use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

/// Create the application router for testing
pub async fn create_app() -> axum::Router {
    axum::Router::new()
        .route("/set-log-level", axum::routing::put(handlers::set_log_level))
        .layer(ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(CorsLayer::permissive())
        )
}