use serde_json::Value;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;
use tokio::net::TcpListener;
use tokio::task;

async fn setup_test_db() -> (
    sqlx::PgPool,
    testcontainers::ContainerAsync<testcontainers_modules::postgres::Postgres>,
) {
    apt::logging::init_logging().expect("Failed to initialize logging");
    apt::logging::set_module_log_level("test_rest_endpoint".to_string(), tracing::Level::DEBUG);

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
    let pool = sqlx::PgPool::connect(&database_url)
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
        let app = apt::create_app(pool).await;
        axum::serve(listener, app).await.unwrap();
    });

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    (format!("http://127.0.0.1:{}", port), server_handle)
}

#[tokio::test]
async fn test_set_log_level_endpoint_success() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = reqwest::Client::new();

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

    tracing::info!("✅ Successfully tested successful log level change via REST endpoint");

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

    tracing::info!("✅ Successfully tested WARN level change via REST endpoint");

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_get_all_people_endpoint() {
    let client = reqwest::Client::new();

    // First, let's insert some test data into the PERSON table
    let (pool, _container) = setup_test_db().await;

    // Now start the server with the same database connection
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let port = addr.port();

    // Clone the pool for the server
    let server_pool = pool.clone();

    // Start the server in a background task using the same pool
    let server_handle = task::spawn(async move {
        let app = apt::create_app(server_pool).await;
        axum::serve(listener, app).await.unwrap();
    });

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let base_url = format!("http://127.0.0.1:{}", port);

    // Verify the table exists by running a simple query
    let result = sqlx::query!("SELECT COUNT(*) as count FROM PERSON")
        .fetch_one(&pool)
        .await;

    match result {
        Ok(row) => tracing::info!("✅ PERSON table exists, current count: {:?}", row.count),
        Err(e) => tracing::info!("❌ Error checking PERSON table: {}", e),
    }

    // Insert test people
    let test_people = vec![
        (
            "John Doe",
            "2023-01-01T10:00:00",
            true,
            Some(5i16),
        ),
        (
            "Jane Smith",
            "2023-02-15T14:30:00",
            false,
            Some(3i16),
        ),
        (
            "Bob Johnson",
            "2023-03-20T09:15:00",
            true,
            None,
        ),
    ];

    for (name, datetime_str, male, purchase_count) in test_people {
        let datetime = chrono::NaiveDateTime::parse_from_str(datetime_str, "%Y-%m-%dT%H:%M:%S")
            .expect("Failed to parse datetime");

        sqlx::query!(
            "INSERT INTO person (name, special_datetime, male, purchase_count) VALUES ($1, $2, $3, $4)",
            name,
            datetime,
            male,
            purchase_count
        )
        .execute(&pool)
        .await
        .expect("Failed to insert test person");
    }

    // Test GET /people endpoint
    let response = client
        .get(&format!("{}/people", base_url))
        .send()
        .await
        .expect("Failed to send request");

    let status = response.status();
    let response_text = response.text().await.expect("Failed to get response text");

    if status != 200 {
        tracing::info!("Error response: {}", response_text);
    }

    assert_eq!(status, 200);
    let people: Vec<serde_json::Value> =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(people.len(), 3);

    // Verify the people are returned (order may vary due to database ordering)
    let names: std::collections::HashSet<String> = people
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();

    assert!(names.contains("John Doe"));
    assert!(names.contains("Jane Smith"));
    assert!(names.contains("Bob Johnson"));

    tracing::info!("✅ Successfully tested GET /people endpoint with {} people", people.len());

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_get_person_by_id_endpoint() {
    let client = reqwest::Client::new();

    // First, let's insert test data and get the ID
    let (pool, _container) = setup_test_db().await;

    // Now start the server with the same database connection
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let port = addr.port();

    // Clone the pool for the server
    let server_pool = pool.clone();

    // Start the server in a background task using the same pool
    let server_handle = task::spawn(async move {
        let app = apt::create_app(server_pool).await;
        axum::serve(listener, app).await.unwrap();
    });

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let base_url = format!("http://127.0.0.1:{}", port);

    // Insert a test person and get the generated ID
    let test_name = "Test Person";
    let test_datetime = chrono::NaiveDateTime::parse_from_str("2023-12-01T12:00:00", "%Y-%m-%dT%H:%M:%S")
        .expect("Failed to parse datetime");

    let inserted_id = sqlx::query!(
        "INSERT INTO person (name, special_datetime, male, purchase_count) VALUES ($1, $2, $3, $4) RETURNING id",
        test_name,
        test_datetime,
        true,
        Some(2i16)
    )
    .fetch_one(&pool)
    .await
    .expect("Failed to insert test person")
    .id;

    // Test GET /people/{id} endpoint with valid ID
    let response = client
        .get(&format!("{}/people/{}", base_url, inserted_id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    let response_text = response.text().await.expect("Failed to get response text");
    let person: serde_json::Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(person["name"], test_name);
    assert_eq!(person["male"], true);
    assert_eq!(person["purchase_count"], 2);

    tracing::info!("✅ Successfully tested GET /people/{{id}} endpoint with valid ID");

    // Test GET /people/{id} endpoint with invalid UUID
    let response = client
        .get(&format!("{}/people/invalid-uuid", base_url))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400);

    let response_text = response.text().await.expect("Failed to get response text");
    let error_response: serde_json::Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(error_response["success"], false);
    assert!(error_response["error"].as_str().unwrap().contains("Invalid UUID format"));

    tracing::info!("✅ Successfully tested GET /people/{{id}} endpoint with invalid UUID");

    // Test GET /people/{id} endpoint with non-existent ID
    let fake_id = uuid::Uuid::nil(); // Use nil UUID which won't exist in database
    let response = client
        .get(&format!("{}/people/{}", base_url, fake_id))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 404);

    let response_text = response.text().await.expect("Failed to get response text");
    let error_response: serde_json::Value =
        serde_json::from_str(&response_text).expect("Failed to parse response JSON");

    assert_eq!(error_response["success"], false);
    assert_eq!(error_response["error"], "Person not found");

    tracing::info!("✅ Successfully tested GET /people/{{id}} endpoint with non-existent ID");

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_set_log_level_endpoint_validation_errors() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = reqwest::Client::new();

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

    tracing::info!("✅ Successfully tested validation error for empty module name");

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

    tracing::info!("✅ Successfully tested validation error for invalid log level");

    // Stop the server
    server_handle.abort();
}

#[tokio::test]
async fn test_set_log_level_endpoint_different_modules() {
    let (base_url, server_handle) = setup_test_server().await;

    let client = reqwest::Client::new();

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

        tracing::info!("✅ Successfully set ERROR level for module: {}", module);
    }

    // Stop the server
    server_handle.abort();
}
