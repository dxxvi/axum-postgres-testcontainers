use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Person struct representing a row in the PERSON table
#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct Person {
    /// Primary key - None means this instance hasn't been saved to DB yet
    pub id: Option<Uuid>,
    pub name: String,
    pub special_datetime: Option<NaiveDateTime>,
    pub male: Option<bool>,
    pub purchase_count: Option<i16>,
}

/// Book struct representing a row in the BOOK table
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Book {
    /// Primary key - None means this instance hasn't been saved to DB yet
    pub id: Option<Uuid>,
    pub title: String,
    pub price: Option<sqlx::types::BigDecimal>,
}

/// Purchase struct representing a row in the PURCHASE table
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Purchase {
    /// Composite primary key
    pub id: PurchasePrimaryKey,
    pub volume: i32,
    pub amount: sqlx::types::BigDecimal,

    // Individual fields for sqlx compatibility
    #[sqlx(skip)]
    pub date_time: NaiveDateTime,
    #[sqlx(skip)]
    pub person_id: Uuid,
    #[sqlx(skip)]
    pub book_id: Uuid,
}

/// Composite primary key for Purchase table
#[derive(Debug, Clone, PartialEq, Eq, Hash, sqlx::FromRow, Serialize, Deserialize)]
pub struct PurchasePrimaryKey {
    pub date_time: NaiveDateTime,
    pub person_id: Uuid,
    pub book_id: Uuid,
}
