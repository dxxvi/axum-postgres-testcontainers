use apt::models::{Book, Person, PurchasePrimaryKey};
use apt::repositories::{BookRepository, PersonRepository, PurchaseRepository};
use apt::services::{PurchaseData, PurchaseService};
use sqlx::PgPool;
use std::str::FromStr;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;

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

#[tokio::test]
async fn test_person_repository() {
    let (pool, _container) = setup_test_db().await;
    let repo = PersonRepository::new(pool.clone());

    // Test data
    let mut person = Person {
        id: None,
        name: "Test Person".to_string(),
        special_datetime: Some(chrono::NaiveDateTime::from_str("2024-01-01T12:00:00").unwrap()),
        male: Some(true),
        purchase_count: Some(5),
    };

    // Test save (insert)
    repo.save(&mut person).await.expect("Failed to save person");
    assert!(person.id.is_some(), "Person should have an ID after save");

    let saved_id = person.id.unwrap();

    // Test find_by_id
    let found_person = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to find person");
    assert!(found_person.is_some(), "Person should be found");
    let found_person = found_person.unwrap();
    assert_eq!(found_person.name, "Test Person");
    assert_eq!(found_person.purchase_count, Some(5));

    // Test save (update)
    person.name = "Updated Test Person".to_string();
    person.purchase_count = Some(10);
    repo.save(&mut person)
        .await
        .expect("Failed to update person");

    let updated_person = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to find updated person");
    assert!(updated_person.is_some());
    let updated_person = updated_person.unwrap();
    assert_eq!(updated_person.name, "Updated Test Person");
    assert_eq!(updated_person.purchase_count, Some(10));

    // Test find_all
    let all_persons = repo.find_all().await.expect("Failed to find all persons");
    assert!(all_persons.len() > 0, "Should find at least one person");

    // Test delete_by_id
    let deleted = repo
        .delete_by_id(saved_id)
        .await
        .expect("Failed to delete person");
    assert!(deleted, "Person should be deleted");

    // Verify deletion
    let deleted_person = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to verify deletion");
    assert!(
        deleted_person.is_none(),
        "Person should not be found after deletion"
    );
}

#[tokio::test]
async fn test_book_repository() {
    let (pool, _container) = setup_test_db().await;
    let repo = BookRepository::new(pool.clone());

    // Test data
    let mut book = Book {
        id: None,
        title: "Test Book".to_string(),
        price: Some(sqlx::types::BigDecimal::from_str("29.99").unwrap()),
    };

    // Test save (insert)
    repo.save(&mut book).await.expect("Failed to save book");
    assert!(book.id.is_some(), "Book should have an ID after save");

    let saved_id = book.id.unwrap();

    // Test find_by_id
    let found_book = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to find book");
    assert!(found_book.is_some(), "Book should be found");
    let found_book = found_book.unwrap();
    assert_eq!(found_book.title, "Test Book");
    assert_eq!(
        found_book.price,
        Some(sqlx::types::BigDecimal::from_str("29.99").unwrap())
    );

    // Test save (update)
    book.title = "Updated Test Book".to_string();
    book.price = Some(sqlx::types::BigDecimal::from_str("39.99").unwrap());
    repo.save(&mut book).await.expect("Failed to update book");

    let updated_book = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to find updated book");
    assert!(updated_book.is_some());
    let updated_book = updated_book.unwrap();
    assert_eq!(updated_book.title, "Updated Test Book");
    assert_eq!(
        updated_book.price,
        Some(sqlx::types::BigDecimal::from_str("39.99").unwrap())
    );

    // Test find_all
    let all_books = repo.find_all().await.expect("Failed to find all books");
    assert!(all_books.len() > 0, "Should find at least one book");

    // Test delete_by_id
    let deleted = repo
        .delete_by_id(saved_id)
        .await
        .expect("Failed to delete book");
    assert!(deleted, "Book should be deleted");

    // Verify deletion
    let deleted_book = repo
        .find_by_id(saved_id)
        .await
        .expect("Failed to verify deletion");
    assert!(
        deleted_book.is_none(),
        "Book should not be found after deletion"
    );
}

#[tokio::test]
async fn test_purchase_repository() {
    let (pool, _container) = setup_test_db().await;
    let person_repo = PersonRepository::new(pool.clone());
    let book_repo = BookRepository::new(pool.clone());
    let purchase_repo = PurchaseRepository::new(pool.clone());

    // Create test person and book first
    let mut person = Person {
        id: None,
        name: "Test Person".to_string(),
        special_datetime: None,
        male: None,
        purchase_count: Some(0),
    };
    person_repo
        .save(&mut person)
        .await
        .expect("Failed to save person");
    let person_id = person.id.unwrap();

    let mut book = Book {
        id: None,
        title: "Test Book".to_string(),
        price: Some(sqlx::types::BigDecimal::from_str("19.99").unwrap()),
    };
    book_repo
        .save(&mut book)
        .await
        .expect("Failed to save book");
    let book_id = book.id.unwrap();

    // Test data - create a purchase
    let purchase_key = PurchasePrimaryKey {
        date_time: chrono::NaiveDateTime::from_str("2024-01-15T14:30:00").unwrap(),
        person_id,
        book_id,
    };

    // Note: We can't directly test save for Purchase since it wasn't implemented as requested
    // Instead, we'll insert test data directly and test find/delete operations

    // Insert test purchase directly
    sqlx::query!(
        "INSERT INTO purchase (date_time, person_id, book_id, volume, amount) VALUES ($1, $2, $3, $4, $5)",
        purchase_key.date_time,
        purchase_key.person_id,
        purchase_key.book_id,
        2,
        sqlx::types::BigDecimal::from_str("39.98").unwrap()
    )
    .execute(&pool)
    .await
    .expect("Failed to insert test purchase");

    // Test find_by_id
    let found_purchase = purchase_repo
        .find_by_id(&purchase_key)
        .await
        .expect("Failed to find purchase");
    assert!(found_purchase.is_some(), "Purchase should be found");
    let found_purchase = found_purchase.unwrap();
    assert_eq!(found_purchase.volume, 2);
    assert_eq!(
        found_purchase.amount,
        sqlx::types::BigDecimal::from_str("39.98").unwrap()
    );

    // Test find_all
    let all_purchases = purchase_repo
        .find_all()
        .await
        .expect("Failed to find all purchases");
    assert!(all_purchases.len() > 0, "Should find at least one purchase");

    // Test delete_by_id
    let deleted = purchase_repo
        .delete_by_id(&purchase_key)
        .await
        .expect("Failed to delete purchase");
    assert!(deleted, "Purchase should be deleted");

    // Verify deletion
    let deleted_purchase = purchase_repo
        .find_by_id(&purchase_key)
        .await
        .expect("Failed to verify deletion");
    assert!(
        deleted_purchase.is_none(),
        "Purchase should not be found after deletion"
    );
}

#[tokio::test]
async fn test_repository_integration() {
    let (pool, _container) = setup_test_db().await;
    let person_repo = PersonRepository::new(pool.clone());
    let book_repo = BookRepository::new(pool.clone());
    let purchase_repo = PurchaseRepository::new(pool.clone());

    // Create test data
    let mut person = Person {
        id: None,
        name: "Integration Person".to_string(),
        special_datetime: None,
        male: Some(true),
        purchase_count: Some(0),
    };
    person_repo
        .save(&mut person)
        .await
        .expect("Failed to save person");
    let person_id = person.id.unwrap();

    let mut book = Book {
        id: None,
        title: "Integration Book".to_string(),
        price: Some(sqlx::types::BigDecimal::from_str("25.00").unwrap()),
    };
    book_repo
        .save(&mut book)
        .await
        .expect("Failed to save book");
    let book_id = book.id.unwrap();

    // Create multiple purchases
    let purchase1_key = PurchasePrimaryKey {
        date_time: chrono::NaiveDateTime::from_str("2024-02-01T10:00:00").unwrap(),
        person_id: person_id,
        book_id: book_id,
    };

    let purchase2_key = PurchasePrimaryKey {
        date_time: chrono::NaiveDateTime::from_str("2024-02-02T15:30:00").unwrap(),
        person_id: person_id,
        book_id: book_id,
    };

    // Insert test purchases
    sqlx::query!(
        "INSERT INTO purchase (date_time, person_id, book_id, volume, amount) VALUES ($1, $2, $3, $4, $5)",
        purchase1_key.date_time,
        purchase1_key.person_id,
        purchase1_key.book_id,
        1,
        sqlx::types::BigDecimal::from_str("25.00").unwrap()
    )
    .execute(&pool)
    .await
    .expect("Failed to insert purchase 1");

    sqlx::query!(
        "INSERT INTO purchase (date_time, person_id, book_id, volume, amount) VALUES ($1, $2, $3, $4, $5)",
        purchase2_key.date_time,
        purchase2_key.person_id,
        purchase2_key.book_id,
        3,
        sqlx::types::BigDecimal::from_str("75.00").unwrap()
    )
    .execute(&pool)
    .await
    .expect("Failed to insert purchase 2");

    // Test finding all purchases for the person
    let all_purchases = purchase_repo
        .find_all()
        .await
        .expect("Failed to find all purchases");
    assert_eq!(all_purchases.len(), 2, "Should find exactly 2 purchases");

    // Test finding specific purchases
    let found_purchase1 = purchase_repo
        .find_by_id(&purchase1_key)
        .await
        .expect("Failed to find purchase 1");
    assert!(found_purchase1.is_some());
    assert_eq!(found_purchase1.unwrap().volume, 1);

    let found_purchase2 = purchase_repo
        .find_by_id(&purchase2_key)
        .await
        .expect("Failed to find purchase 2");
    assert!(found_purchase2.is_some());
    assert_eq!(found_purchase2.unwrap().volume, 3);

    // Test deleting one purchase
    let deleted = purchase_repo
        .delete_by_id(&purchase1_key)
        .await
        .expect("Failed to delete purchase 1");
    assert!(deleted, "Purchase 1 should be deleted");

    // Verify only one purchase remains
    let remaining_purchases = purchase_repo
        .find_all()
        .await
        .expect("Failed to find remaining purchases");
    assert_eq!(
        remaining_purchases.len(),
        1,
        "Should find exactly 1 purchase after deletion"
    );
}

#[tokio::test]
async fn test_purchase_service() {
    let (pool, _container) = setup_test_db().await;
    let person_repo = PersonRepository::new(pool.clone());
    let book_repo = BookRepository::new(pool.clone());
    let purchase_repo = PurchaseRepository::new(pool.clone());
    let purchase_service = PurchaseService::new(
        person_repo.clone(),
        book_repo.clone(),
        purchase_repo.clone(),
    );

    // Create test person with initial purchase_count of 0
    let mut person = Person {
        id: None,
        name: "Purchase Test Person".to_string(),
        special_datetime: None,
        male: Some(true),
        purchase_count: Some(0),
    };
    person_repo
        .save(&mut person)
        .await
        .expect("Failed to save person");
    let person_id = person.id.unwrap();

    // Create test book
    let mut book = Book {
        id: None,
        title: "Purchase Test Book".to_string(),
        price: Some(sqlx::types::BigDecimal::from_str("15.99").unwrap()),
    };
    book_repo
        .save(&mut book)
        .await
        .expect("Failed to save book");
    let book_id = book.id.unwrap();

    // Test purchase data
    let purchase_data = PurchaseData {
        person_id,
        book_id,
        volume: 3,
        amount: sqlx::types::BigDecimal::from_str("47.97").unwrap(),
    };

    // Execute purchase
    let created_purchase = purchase_service
        .purchase(purchase_data)
        .await
        .expect("Failed to execute purchase");

    // Validate the created purchase
    assert_eq!(created_purchase.person_id, person_id);
    assert_eq!(created_purchase.book_id, book_id);
    assert_eq!(created_purchase.volume, 3);
    assert_eq!(
        created_purchase.amount,
        sqlx::types::BigDecimal::from_str("47.97").unwrap()
    );

    // Validate that person's purchase_count was incremented
    let updated_person = person_repo
        .find_by_id(person_id)
        .await
        .expect("Failed to find updated person")
        .expect("Person should exist");
    assert_eq!(updated_person.purchase_count, Some(3));

    // Test purchase with null initial purchase_count (should treat as 0)
    let mut person2 = Person {
        id: None,
        name: "Null Count Person".to_string(),
        special_datetime: None,
        male: None,
        purchase_count: None, // This should be treated as 0
    };
    person_repo
        .save(&mut person2)
        .await
        .expect("Failed to save person with null count");
    let person2_id = person2.id.unwrap();

    let purchase_data2 = PurchaseData {
        person_id: person2_id,
        book_id,
        volume: 2,
        amount: sqlx::types::BigDecimal::from_str("31.98").unwrap(),
    };

    let created_purchase2 = purchase_service
        .purchase(purchase_data2)
        .await
        .expect("Failed to execute purchase with null initial count");

    // Validate the second purchase
    assert_eq!(created_purchase2.person_id, person2_id);
    assert_eq!(created_purchase2.book_id, book_id);
    assert_eq!(created_purchase2.volume, 2);

    // Validate that null count was treated as 0 and incremented to 2
    let updated_person2 = person_repo
        .find_by_id(person2_id)
        .await
        .expect("Failed to find updated person 2")
        .expect("Person 2 should exist");
    assert_eq!(updated_person2.purchase_count, Some(2));

    // Test that we can find the purchases using the repository
    let found_purchase = purchase_repo
        .find_by_id(&created_purchase.id)
        .await
        .expect("Failed to find created purchase");
    assert!(
        found_purchase.is_some(),
        "Purchase should be found in repository"
    );

    let found_purchase2 = purchase_repo
        .find_by_id(&created_purchase2.id)
        .await
        .expect("Failed to find second created purchase");
    assert!(
        found_purchase2.is_some(),
        "Second purchase should be found in repository"
    );

    // Test that all purchases are returned
    let all_purchases = purchase_repo
        .find_all()
        .await
        .expect("Failed to find all purchases");
    assert!(all_purchases.len() >= 2, "Should find at least 2 purchases");
}

#[tokio::test]
async fn test_purchase_service_validation() {
    let (pool, _container) = setup_test_db().await;
    let person_repo = PersonRepository::new(pool.clone());
    let book_repo = BookRepository::new(pool.clone());
    let purchase_repo = PurchaseRepository::new(pool.clone());
    let purchase_service = PurchaseService::new(
        person_repo.clone(),
        book_repo.clone(),
        purchase_repo.clone(),
    );

    // Create test book for validation tests
    let mut book = Book {
        id: None,
        title: "Validation Test Book".to_string(),
        price: Some(sqlx::types::BigDecimal::from_str("10.00").unwrap()),
    };

    let book_repo = BookRepository::new(pool.clone());
    book_repo
        .save(&mut book)
        .await
        .expect("Failed to save book");
    let book_id = book.id.unwrap();

    // Test purchase with non-existent person (should fail)
    let invalid_purchase_data = PurchaseData {
        person_id: uuid::Uuid::nil(), // Non-existent person ID
        book_id,
        volume: 1,
        amount: sqlx::types::BigDecimal::from_str("10.00").unwrap(),
    };

    let result = purchase_service.purchase(invalid_purchase_data).await;

    assert!(
        result.is_err(),
        "Purchase with non-existent person should fail"
    );

    // Test purchase with non-existent book (should fail)
    let invalid_purchase_data2 = PurchaseData {
        person_id: uuid::Uuid::nil(), // Non-existent person ID
        book_id: uuid::Uuid::nil(),   // Non-existent book ID
        volume: 1,
        amount: sqlx::types::BigDecimal::from_str("10.00").unwrap(),
    };

    let result2 = purchase_service.purchase(invalid_purchase_data2).await;

    assert!(
        result2.is_err(),
        "Purchase with non-existent book should fail"
    );
}
