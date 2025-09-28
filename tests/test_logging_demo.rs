use apt::{init_logging, set_module_log_level};
use tracing::{Level, debug, error, info, trace, warn};

#[tokio::test]
async fn test_logging_demo() {
    // Initialize logging for this test
    init_logging().expect("Failed to initialize logging");

    let module = "demo_module";

    // Set the log level to TRACE (most verbose)
    set_module_log_level(module.to_string(), Level::TRACE);

    println!("🧪 Demo: Testing logging output with TRACE level");
    println!("📋 All log levels should be visible");
    println!("{}", "-".repeat(100));

    // Log messages at different levels - all should be visible with TRACE level
    trace!(target: "demo_module", "This is a TRACE level message - most verbose");
    debug!(target: "demo_module", "This is a DEBUG level message - for debugging");
    info!(target: "demo_module", "This is an INFO level message - general information");
    warn!(target: "demo_module", "This is a WARN level message - warning about potential issues");
    error!(target: "demo_module", "This is an ERROR level message - error condition");

    println!("{}", "-".repeat(100));
    println!("✅ All log levels should have been displayed above");
    println!("📝 Note: The exact format depends on your LOG_LEVEL_FORMAT setting");
}

#[tokio::test]
async fn test_different_modules() {
    // Initialize logging for this test
    init_logging().expect("Failed to initialize logging");

    // Set different log levels for different modules
    set_module_log_level("database".to_string(), Level::ERROR);
    set_module_log_level("api".to_string(), Level::WARN);
    set_module_log_level("auth".to_string(), Level::DEBUG);

    println!("🧪 Demo: Testing different modules with different log levels");
    println!("📋 Database: ERROR only, API: WARN+, Auth: DEBUG+");
    println!("{}", "-".repeat(100));

    // Test logging from different modules
    error!(target: "database", "Database ERROR - should be VISIBLE");
    warn!(target: "database", "Database WARN - should be HIDDEN");
    info!(target: "database", "Database INFO - should be HIDDEN");

    error!(target: "api", "API ERROR - should be VISIBLE");
    warn!(target: "api", "API WARN - should be VISIBLE");
    info!(target: "api", "API INFO - should be HIDDEN");

    error!(target: "auth", "Auth ERROR - should be VISIBLE");
    warn!(target: "auth", "Auth WARN - should be VISIBLE");
    info!(target: "auth", "Auth INFO - should be VISIBLE");
    debug!(target: "auth", "Auth DEBUG - should be VISIBLE");
    trace!(target: "auth", "Auth TRACE - should be HIDDEN");

    println!("{}", "-".repeat(100));
    println!("✅ Each module should show only its configured log levels");
}
