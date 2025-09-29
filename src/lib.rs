pub mod handlers;
pub mod logging;
pub mod models;
pub mod repositories;
pub mod services;

// Re-export specific functions needed for testing
pub use logging::{get_module_log_level, init_logging, set_module_log_level};

use axum::extract::FromRef;
use sqlx::PgPool;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

/// Application state containing all repositories
#[derive(Clone)]
pub struct AppState {
    pub person_repository: repositories::PersonRepository,
    pub book_repository: repositories::BookRepository,
    pub purchase_repository: repositories::PurchaseRepository,
}

impl FromRef<AppState> for repositories::PersonRepository {
    fn from_ref(state: &AppState) -> Self {
        state.person_repository.clone()
    }
}

impl FromRef<AppState> for repositories::BookRepository {
    fn from_ref(state: &AppState) -> Self {
        state.book_repository.clone()
    }
}

impl FromRef<AppState> for repositories::PurchaseRepository {
    fn from_ref(state: &AppState) -> Self {
        state.purchase_repository.clone()
    }
}

/// Create the application router with database connection
pub async fn create_app(pool: PgPool) -> axum::Router {
    let state = AppState {
        person_repository: repositories::PersonRepository::new(pool.clone()),
        book_repository: repositories::BookRepository::new(pool.clone()),
        purchase_repository: repositories::PurchaseRepository::new(pool.clone()),
    };

    axum::Router::new()
        .route(
            "/set-log-level",
            axum::routing::put(handlers::set_log_level),
        )
        .route("/people", axum::routing::get(handlers::get_all_people))
        .route("/people", axum::routing::post(handlers::create_person))
        .route(
            "/people/{id}",
            axum::routing::get(handlers::get_person_by_id),
        )
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive()),
        )
}
