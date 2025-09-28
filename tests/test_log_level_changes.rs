use apt::{get_module_log_level, set_module_log_level};
use tracing::Level;

#[tokio::test]
async fn test_module_log_level_changes() {
    // Test setting and getting log levels for different modules
    let test_modules = vec![
        "test_module_1",
        "test_module_2",
        "my_app::database",
        "my_app::api",
    ];

    for module in test_modules {
        // Test setting DEBUG level
        set_module_log_level(module.to_string(), Level::DEBUG);
        assert_eq!(
            get_module_log_level(module),
            Level::DEBUG,
            "Module {} should have DEBUG level",
            module
        );

        // Test setting INFO level
        set_module_log_level(module.to_string(), Level::INFO);
        assert_eq!(
            get_module_log_level(module),
            Level::INFO,
            "Module {} should have INFO level",
            module
        );

        // Test setting WARN level
        set_module_log_level(module.to_string(), Level::WARN);
        assert_eq!(
            get_module_log_level(module),
            Level::WARN,
            "Module {} should have WARN level",
            module
        );

        // Test setting ERROR level
        set_module_log_level(module.to_string(), Level::ERROR);
        assert_eq!(
            get_module_log_level(module),
            Level::ERROR,
            "Module {} should have ERROR level",
            module
        );

        println!(
            "✅ Successfully tested log level changes for module: {}",
            module
        );
    }
}

#[tokio::test]
async fn test_log_level_persistence() {
    let module = "persistence_test_module";

    // Set initial level
    set_module_log_level(module.to_string(), Level::WARN);

    // Verify it's set correctly
    assert_eq!(get_module_log_level(module), Level::WARN);

    // Change to DEBUG
    set_module_log_level(module.to_string(), Level::DEBUG);
    assert_eq!(get_module_log_level(module), Level::DEBUG);

    // Change back to WARN
    set_module_log_level(module.to_string(), Level::WARN);
    assert_eq!(get_module_log_level(module), Level::WARN);

    println!(
        "✅ Successfully tested log level persistence for module: {}",
        module
    );
}

#[tokio::test]
async fn test_default_log_level() {
    let module = "default_test_module";

    // Module should have default INFO level before being set
    assert_eq!(
        get_module_log_level(module),
        Level::INFO,
        "New module should default to INFO level"
    );

    println!(
        "✅ Successfully tested default log level for new module: {}",
        module
    );
}
