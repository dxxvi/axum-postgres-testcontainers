use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::models;
use crate::repositories;

#[derive(Debug, Deserialize, validator::Validate, Serialize)]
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

#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct CreatePersonRequest {
    #[validate(length(min = 1, message = "Name cannot be empty"))]
    pub name: String,

    #[validate(custom(
        function = "validate_datetime_string",
        message = "Invalid datetime format. Use format: YYYY-MM-DDTHH:MM:SS"
    ))]
    pub special_datetime: Option<String>,

    pub male: Option<bool>,

    pub purchase_count: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CreatePersonResponse {
    pub success: bool,
    pub message: String,
    pub id: String,
}

/// Convert string to tracing::Level
fn parse_log_level(level_str: &str) -> Result<tracing::Level, String> {
    match level_str.to_uppercase().as_str() {
        "TRACE" => Ok(tracing::Level::TRACE),
        "DEBUG" => Ok(tracing::Level::DEBUG),
        "INFO" => Ok(tracing::Level::INFO),
        "WARN" => Ok(tracing::Level::WARN),
        "ERROR" => Ok(tracing::Level::ERROR),
        _ => Err(format!(
            "Invalid log level: {}. Valid levels are: TRACE, DEBUG, INFO, WARN, ERROR",
            level_str
        )),
    }
}

/// Convert tracing::Level to string
fn level_to_string(level: tracing::Level) -> String {
    match level {
        tracing::Level::TRACE => "TRACE".to_string(),
        tracing::Level::DEBUG => "DEBUG".to_string(),
        tracing::Level::INFO => "INFO".to_string(),
        tracing::Level::WARN => "WARN".to_string(),
        tracing::Level::ERROR => "ERROR".to_string(),
    }
}

/// Validate datetime string format
fn validate_datetime_string(datetime_str: &str) -> Result<(), validator::ValidationError> {
    match chrono::NaiveDateTime::parse_from_str(datetime_str, "%Y-%m-%dT%H:%M:%S") {
        Ok(_) => Ok(()),
        Err(_) => Err(validator::ValidationError::new("Invalid datetime format")),
    }
}

/// Handler for PUT /set-log-level
pub async fn set_log_level(
    Query(params): Query<SetLogLevelRequest>,
) -> Result<Json<SetLogLevelResponse>, (StatusCode, Json<ErrorResponse>)> {
    tracing::info!(
        "Changing the log level of module {} to {}",
        params.module,
        params.level
    );

    // Validate the request
    if let Err(validation_errors) = params.validate() {
        tracing::warn!("Validation errors: {}", validation_errors);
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
            tracing::warn!("Error parsing log level: {}", error);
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
    let previous_level = crate::logging::get_module_log_level(&params.module);

    // Set the new log level
    crate::logging::set_module_log_level(params.module.clone(), new_level);

    // Return success response
    Ok(Json(SetLogLevelResponse {
        success: true,
        message: "Log level updated successfully".to_string(),
        module: params.module,
        previous_level: level_to_string(previous_level),
        new_level: level_to_string(new_level),
    }))
}

/// Handler for GET /people
pub async fn get_all_people(
    State(person_repository): State<repositories::PersonRepository>,
) -> Result<Json<Vec<models::Person>>, (StatusCode, Json<ErrorResponse>)> {
    tracing::info!("Getting all people");

    // Call PersonRepository::find_all
    match person_repository.find_all().await {
        Ok(people) => {
            tracing::info!("Found {} people", people.len());
            Ok(Json(people))
        }
        Err(e) => {
            tracing::error!("Database error while finding all people: {}", e);
            eprintln!("Database error while finding all people: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    success: false,
                    error: "Internal server error".to_string(),
                }),
            ))
        }
    }
}

/// Handler for POST /people
pub async fn create_person(
    State(person_repository): State<repositories::PersonRepository>,
    axum::extract::Json(payload): axum::extract::Json<CreatePersonRequest>,
) -> Result<Json<CreatePersonResponse>, (StatusCode, Json<ErrorResponse>)> {
    tracing::info!("Creating new person with name: {}", payload.name);

    // Validate the request
    if let Err(validation_errors) = payload.validate() {
        tracing::warn!("Validation errors: {}", validation_errors);
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                success: false,
                error: format!("Validation error: {}", validation_errors),
            }),
        ));
    }

    // Additional manual validation for purchase_count
    if let Some(count) = payload.purchase_count {
        if count <= 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    success: false,
                    error: "Validation error: Purchase count must be a positive integer"
                        .to_string(),
                }),
            ));
        }
        if count > i16::MAX as i32 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    success: false,
                    error: format!(
                        "Validation error: Purchase count too large: maximum allowed is {}",
                        i16::MAX
                    ),
                }),
            ));
        }
    }

    // Convert datetime string to NaiveDateTime if provided
    let special_datetime = match payload.special_datetime {
        Some(datetime_str) => {
            match chrono::NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%dT%H:%M:%S") {
                Ok(datetime) => Some(datetime),
                Err(e) => {
                    tracing::warn!("Error parsing datetime: {}", e);
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(ErrorResponse {
                            success: false,
                            error: format!("Invalid datetime format: {}", e),
                        }),
                    ));
                }
            }
        }
        None => None,
    };

    // Convert purchase_count from i32 to i16 if provided
    let purchase_count = match payload.purchase_count {
        Some(count) => {
            if count > i16::MAX as i32 {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        success: false,
                        error: format!("Purchase count too large: maximum allowed is {}", i16::MAX),
                    }),
                ));
            }
            Some(count as i16)
        }
        None => None,
    };

    // Create new Person instance
    let mut person = models::Person {
        id: None, // Will be set by the database
        name: payload.name,
        special_datetime,
        male: payload.male,
        purchase_count,
    };

    // Save to database
    match person_repository.save(&mut person).await {
        Ok(_) => {
            let person_id = person.id.unwrap().to_string();
            tracing::info!("Successfully created person with id: {}", person_id);

            Ok(Json(CreatePersonResponse {
                success: true,
                message: "Person created successfully".to_string(),
                id: person_id,
            }))
        }
        Err(e) => {
            tracing::error!("Database error while saving person: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    success: false,
                    error: "Internal server error".to_string(),
                }),
            ))
        }
    }
}

/// Handler for GET /people/{id}
pub async fn get_person_by_id(
    Path(id_str): Path<String>,
    State(person_repository): State<repositories::PersonRepository>,
) -> Result<Json<models::Person>, (StatusCode, Json<ErrorResponse>)> {
    tracing::info!("Getting person with id: {}", id_str);

    // Try to parse the id as a UUID
    let id = match Uuid::parse_str(&id_str) {
        Ok(uuid) => uuid,
        Err(_) => {
            tracing::warn!("Invalid UUID format: {}", id_str);
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    success: false,
                    error: format!("Invalid UUID format: {}", id_str),
                }),
            ));
        }
    };

    // Call PersonRepository::find_by_id
    match person_repository.find_by_id(id).await {
        Ok(Some(person)) => {
            tracing::info!("Found person: {}", person.name);
            Ok(Json(person))
        }
        Ok(None) => {
            tracing::info!("No person found with id: {}", id_str);
            Err((
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    success: false,
                    error: "Person not found".to_string(),
                }),
            ))
        }
        Err(e) => {
            tracing::error!("Database error while finding person: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    success: false,
                    error: "Internal server error".to_string(),
                }),
            ))
        }
    }
}
