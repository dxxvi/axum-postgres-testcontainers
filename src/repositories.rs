use crate::models::{Book, Person, Purchase, PurchasePrimaryKey};
use sqlx::{PgPool, Result};
use uuid::Uuid;

/// Repository for Person entity operations
#[derive(Clone)]
pub struct PersonRepository {
    pool: PgPool,
}

impl PersonRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Find a person by their ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Person>> {
        sqlx::query_as!(
            Person,
            "SELECT id, name, special_datetime, male, purchase_count FROM PERSON WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// Find all persons
    pub async fn find_all(&self) -> Result<Vec<Person>> {
        sqlx::query_as!(
            Person,
            "SELECT id, name, special_datetime, male, purchase_count FROM PERSON ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Save a person - insert if id is None, update if id is Some
    pub async fn save(&self, person: &mut Person) -> Result<()> {
        match person.id {
            Some(id) => {
                // Update existing person
                sqlx::query!(
                    "UPDATE PERSON SET name = $2, special_datetime = $3, male = $4, purchase_count = $5 WHERE id = $1",
                    id,
                    person.name,
                    person.special_datetime,
                    person.male,
                    person.purchase_count
                )
                .execute(&self.pool)
                .await?;
            }
            None => {
                // Insert new person
                let id = sqlx::query!(
                    "INSERT INTO PERSON (name, special_datetime, male, purchase_count) VALUES ($1, $2, $3, $4) RETURNING id",
                    person.name,
                    person.special_datetime,
                    person.male,
                    person.purchase_count
                )
                .fetch_one(&self.pool)
                .await?
                .id;

                person.id = Some(id);
            }
        }
        Ok(())
    }

    /// Delete a person by ID
    pub async fn delete_by_id(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM PERSON WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

/// Repository for Book entity operations
#[derive(Clone)]
pub struct BookRepository {
    pool: PgPool,
}

impl BookRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Find a book by its ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Book>> {
        sqlx::query_as!(Book, "SELECT id, title, price FROM book WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Find all books
    pub async fn find_all(&self) -> Result<Vec<Book>> {
        sqlx::query_as!(Book, "SELECT id, title, price FROM book ORDER BY title")
            .fetch_all(&self.pool)
            .await
    }

    /// Save a book - insert if id is None, update if id is Some
    pub async fn save(&self, book: &mut Book) -> Result<()> {
        match book.id {
            Some(id) => {
                // Update existing book
                sqlx::query!(
                    "UPDATE book SET title = $2, price = $3 WHERE id = $1",
                    id,
                    book.title,
                    book.price
                )
                .execute(&self.pool)
                .await?;
            }
            None => {
                // Insert new book
                let id = sqlx::query!(
                    "INSERT INTO book (title, price) VALUES ($1, $2) RETURNING id",
                    book.title,
                    book.price
                )
                .fetch_one(&self.pool)
                .await?
                .id;

                book.id = Some(id);
            }
        }
        Ok(())
    }

    /// Delete a book by ID
    pub async fn delete_by_id(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM book WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

/// Repository for Purchase entity operations
#[derive(Clone)]
pub struct PurchaseRepository {
    pool: PgPool,
}

impl PurchaseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Find a purchase by its composite primary key
    pub async fn find_by_id(&self, id: &PurchasePrimaryKey) -> Result<Option<Purchase>> {
        let row = sqlx::query!(
            "SELECT date_time, person_id, book_id, volume, amount FROM purchase WHERE date_time = $1 AND person_id = $2 AND book_id = $3",
            id.date_time,
            id.person_id,
            id.book_id
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(Purchase {
                id: id.clone(),
                volume: row.volume,
                amount: row.amount,
                date_time: row.date_time,
                person_id: row.person_id,
                book_id: row.book_id,
            })),
            None => Ok(None),
        }
    }

    /// Find all purchases
    pub async fn find_all(&self) -> Result<Vec<Purchase>> {
        let rows = sqlx::query!(
            "SELECT date_time, person_id, book_id, volume, amount FROM purchase ORDER BY date_time DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        let mut purchases = Vec::new();
        for row in rows {
            purchases.push(Purchase {
                id: PurchasePrimaryKey {
                    date_time: row.date_time,
                    person_id: row.person_id,
                    book_id: row.book_id,
                },
                volume: row.volume,
                amount: row.amount,
                date_time: row.date_time,
                person_id: row.person_id,
                book_id: row.book_id,
            });
        }

        Ok(purchases)
    }

    /// Delete a purchase by its composite primary key
    pub async fn delete_by_id(&self, id: &PurchasePrimaryKey) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM purchase WHERE date_time = $1 AND person_id = $2 AND book_id = $3",
            id.date_time,
            id.person_id,
            id.book_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
