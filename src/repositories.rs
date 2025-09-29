use crate::models::{Book, Person, Purchase, PurchasePrimaryKey};
use chrono::NaiveDateTime;
use sqlx::PgPool;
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
    pub async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<Person>> {
        sqlx::query_as!(
            Person,
            "SELECT id, name, special_datetime, male, purchase_count FROM PERSON WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// Find all persons
    pub async fn find_all(&self) -> sqlx::Result<Vec<Person>> {
        sqlx::query_as!(
            Person,
            "SELECT id, name, special_datetime, male, purchase_count FROM PERSON ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await
    }

    /// Save a person - insert if id is None, update if id is Some
    pub async fn save(&self, person: &mut Person) -> sqlx::Result<()> {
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
    pub async fn delete_by_id(&self, id: Uuid) -> sqlx::Result<bool> {
        let result = sqlx::query!("DELETE FROM PERSON WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Update a person's purchase count
    pub async fn update_purchase_count(&self, person_id: Uuid, new_count: i16) -> sqlx::Result<()> {
        sqlx::query!(
            "UPDATE PERSON SET purchase_count = $2 WHERE id = $1",
            person_id,
            new_count
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Find a person by ID with validation (returns error if not found)
    pub async fn find_by_id_or_error(&self, id: Uuid) -> sqlx::Result<Person> {
        self.find_by_id(id)
            .await?
            .ok_or_else(|| sqlx::Error::RowNotFound)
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
    pub async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<Book>> {
        sqlx::query_as!(Book, "SELECT id, title, price FROM book WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Find all books
    pub async fn find_all(&self) -> sqlx::Result<Vec<Book>> {
        sqlx::query_as!(Book, "SELECT id, title, price FROM book ORDER BY title")
            .fetch_all(&self.pool)
            .await
    }

    /// Save a book - insert if id is None, update if id is Some
    pub async fn save(&self, book: &mut Book) -> sqlx::Result<()> {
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
    pub async fn delete_by_id(&self, id: Uuid) -> sqlx::Result<bool> {
        let result = sqlx::query!("DELETE FROM book WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Find a book by ID with validation (returns error if not found)
    pub async fn find_by_id_or_error(&self, id: Uuid) -> sqlx::Result<Book> {
        self.find_by_id(id)
            .await?
            .ok_or_else(|| sqlx::Error::RowNotFound)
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

    /// Get access to the database pool for transaction management
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Find a purchase by its composite primary key
    pub async fn find_by_id(&self, id: &PurchasePrimaryKey) -> sqlx::Result<Option<Purchase>> {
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
    pub async fn find_all(&self) -> sqlx::Result<Vec<Purchase>> {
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
    pub async fn delete_by_id(&self, id: &PurchasePrimaryKey) -> sqlx::Result<bool> {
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

    /// Save a purchase - insert new purchase record
    pub async fn save(&self, purchase: &mut Purchase) -> sqlx::Result<()> {
        let id = sqlx::query!(
            "INSERT INTO purchase (person_id, book_id, volume, amount) VALUES ($1, $2, $3, $4) RETURNING date_time",
            purchase.person_id,
            purchase.book_id,
            purchase.volume,
            purchase.amount
        )
        .fetch_one(&self.pool)
        .await?
        .date_time;

        // Update the purchase with the generated date_time
        purchase.id.date_time = id;
        purchase.date_time = id;

        Ok(())
    }

    /// Find a purchase for a specific person, book, and date_time combination
    pub async fn find_by_person_id_and_book_id_and_date_time(
        &self,
        person_id: Uuid,
        book_id: Uuid,
        date_time: NaiveDateTime,
    ) -> sqlx::Result<Option<Purchase>> {
        let row = sqlx::query!(
            "SELECT date_time, person_id, book_id, volume, amount FROM purchase WHERE person_id = $1 AND book_id = $2 AND date_time = $3",
            person_id,
            book_id,
            date_time
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let id = PurchasePrimaryKey {
                    date_time: row.date_time,
                    person_id: row.person_id,
                    book_id: row.book_id,
                };
                Ok(Some(Purchase {
                    id,
                    volume: row.volume,
                    amount: row.amount,
                    date_time: row.date_time,
                    person_id: row.person_id,
                    book_id: row.book_id,
                }))
            }
            None => Ok(None),
        }
    }
}
