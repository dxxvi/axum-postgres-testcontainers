use apt::create_app;
use reqwest::Client;
use serde_json::Value;
use sqlx::PgPool;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;
use tokio::net::TcpListener;
use tokio::task;

async fn setup_test_db() -> (
    PgPool,
    testcontainers::ContainerAsync<testcontainers_modules::postgres::Postgres>,
) {
    // Start PostgreSQL container with specific image
    let container = testcontainers_modules::postgres::Postgres::default()
        .with_tag("alpine")
        .start()
        .await
        .expect("Failed to start PostgreSQL container");

    // Get connection details
    let host = container
        .get_host()
        .await
        .expect("Failed to get container host");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("Failed to get container port");

    // Create database URL
    let database_url = format!("postgres://postgres:postgres@{host}:{port}/postgres");

    // Create connection pool
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to create pool");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    (pool, container)
}

async fn setup_test_server() -> (String, task::JoinHandle<()>) {
    // Find an available port
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let port = addr.port();

    // Create database pool for testing
    let (pool, _container) = setup_test_db().await;

    // Start the server in a background task
    let server_handle = task::spawn(async move {
        let app = create_app(pool).await;
        axum::serve(listener, app).await.unwrap();
    });

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    (format!("http://127.0.0.1:{}", port), server_handle)
}

#[tokio::test]
async fn test_set_log_level_endpoint_success() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = Client::new();

    // Test successful log level change
    let response = client
        .put(&format!("{}/set-log-level", base_url))
        .query(&[("module", "test_module"), ("level", "DEBUG")])
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    let response_text = response.text().await.expect("Failed to get response text");
    let response_body: Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(response_body["success"], true);
    assert_eq!(response_body["module"], "test_module");
    assert_eq!(response_body["new_level"], "DEBUG");
    assert_eq!(response_body["previous_level"], "INFO"); // Default level

    println!("✅ Successfully tested successful log level change via REST endpoint");

    // Test changing to WARN level
    let response = client
        .put(&format!("{}/set-log-level", base_url))
        .query(&[("module", "test_module"), ("level", "WARN")])
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    let response_text = response.text().await.expect("Failed to get response text");
    let response_body: Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(response_body["success"], true);
    assert_eq!(response_body["module"], "test_module");
    assert_eq!(response_body["new_level"], "WARN");
    assert_eq!(response_body["previous_level"], "DEBUG");

    println!("✅ Successfully tested WARN level change via REST endpoint");

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_set_log_level_endpoint_validation_errors() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = Client::new();

    // Test empty module name
    let response = client
        .put(&format!("{}/set-log-level", base_url))
        .query(&[("module", ""), ("level", "DEBUG")])
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400);

    let response_text = response.text().await.expect("Failed to get response text");
    let response_body: Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(response_body["success"], false);
    assert!(
        response_body["error"]
            .as_str()
            .unwrap()
            .contains("Validation error")
    );

    println!("✅ Successfully tested validation error for empty module name");

    // Test invalid log level
    let response = client
        .put(&format!("{}/set-log-level", base_url))
        .query(&[("module", "test_module"), ("level", "INVALID")])
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400);

    let response_text = response.text().await.expect("Failed to get response text");
    let response_body: Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(response_body["success"], false);
    assert!(
        response_body["error"]
            .as_str()
            .unwrap()
            .contains("Invalid log level")
    );

    println!("✅ Successfully tested validation error for invalid log level");

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_set_log_level_endpoint_different_modules() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = Client::new();

    let modules = vec![
        "module1",
        "module2",
        "my_app::database",
        "my_app::auth",
        "external::service",
    ];

    for module in modules {
        let response = client
            .put(&format!("{}/set-log-level", base_url))
            .query(&[("module", module), ("level", "ERROR")])
            .send()
            .await
            .expect("Failed to send request");

        assert_eq!(response.status(), 200);

        let response_text = response.text().await.expect("Failed to get response text");
        let response_body: Value =
            serde_json::from_str(&response_text).expect("Failed to parse response JSON");

        assert_eq!(response_body["success"], true);
        assert_eq!(response_body["module"], module);
        assert_eq!(response_body["new_level"], "ERROR");

        println!("✅ Successfully set ERROR level for module: {}", module);
    }

    // Stop the server
    server_handle.abort();
}
