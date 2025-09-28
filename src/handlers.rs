use axum::{extract::Query, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use tracing::Level;
use validator::Validate;

use crate::logging::{get_module_log_level, set_module_log_level};

#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct SetLogLevelRequest {
    #[validate(length(min = 1, message = "Module name cannot be empty"))]
    pub module: String,

    #[validate(length(min = 1, message = "Log level cannot be empty"))]
    pub level: String,
}

#[derive(Debug, Serialize)]
pub struct SetLogLevelResponse {
    pub success: bool,
    pub message: String,
    pub module: String,
    pub previous_level: String,
    pub new_level: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: String,
}

/// Convert string to tracing::Level
fn parse_log_level(level_str: &str) -> Result<Level, String> {
    match level_str.to_uppercase().as_str() {
        "DEBUG" => Ok(Level::DEBUG),
        "INFO" => Ok(Level::INFO),
        "WARN" => Ok(Level::WARN),
        "ERROR" => Ok(Level::ERROR),
        _ => Err(format!(
            "Invalid log level: {}. Valid levels are: DEBUG, INFO, WARN, ERROR",
            level_str
        )),
    }
}

/// Convert tracing::Level to string
fn level_to_string(level: Level) -> String {
    match level {
        Level::TRACE => "TRACE".to_string(),
        Level::DEBUG => "DEBUG".to_string(),
        Level::INFO => "INFO".to_string(),
        Level::WARN => "WARN".to_string(),
        Level::ERROR => "ERROR".to_string(),
    }
}

/// Handler for PUT /set-log-level
pub async fn set_log_level(
    Query(params): Query<SetLogLevelRequest>,
) -> Result<Json<SetLogLevelResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = params.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                success: false,
                error: format!("Validation error: {}", validation_errors),
            }),
        ));
    }

    // Parse the log level
    let new_level = match parse_log_level(&params.level) {
        Ok(level) => level,
        Err(error) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    success: false,
                    error,
                }),
            ));
        }
    };

    // Get the previous level
    let previous_level = get_module_log_level(&params.module);

    // Set the new log level
    set_module_log_level(params.module.clone(), new_level);

    // Return success response
    Ok(Json(SetLogLevelResponse {
        success: true,
        message: "Log level updated successfully".to_string(),
        module: params.module,
        previous_level: level_to_string(previous_level),
        new_level: level_to_string(new_level),
    }))
}
