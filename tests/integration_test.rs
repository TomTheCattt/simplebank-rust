use reqwest::Client;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const BASE_URL: &str = "http://localhost:8080/api/v1";

#[tokio::test]
async fn test_full_flow() {
    let pool = setup_db().await;
    let client = Client::new();

    // 1. Register user
    let register_payload = json!({
        "username": "testuser",
        "email": "test@example.com",
        "password": "password123",
        "full_name": "Test User"
    });

    let resp = client
        .post(format!("{}/auth/register", BASE_URL))
        .json(&register_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let auth_resp: serde_json::Value = resp.json().await.unwrap();
    let token = auth_resp["token"].as_str().unwrap().to_string();
    println!("Token: {}", token);

    // 2. Login
    let login_payload = json!({
        "email": "test@example.com",
        "password": "password123"
    });

    let resp = client
        .post(format!("{}/auth/login", BASE_URL))
        .json(&login_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);

    // 3. Create account
    let account_payload = json!({
        "name": "My Checking",
        "account_type": "checking",
        "currency": "USD",
        "initial_balance": "1000.00"
    });

    let resp = client
        .post(format!("{}/accounts", BASE_URL))
        .bearer_auth(&token)
        .json(&account_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let account: serde_json::Value = resp.json().await.unwrap();
    let account_id = account["id"].as_str().unwrap();
    println!("Account ID: {}", account_id);

    // 4. Create second account
    let account_payload2 = json!({
        "name": "My Savings",
        "account_type": "savings",
        "currency": "USD",
        "initial_balance": "500.00"
    });

    let resp = client
        .post(format!("{}/accounts", BASE_URL))
        .bearer_auth(&token)
        .json(&account_payload2)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let account2: serde_json::Value = resp.json().await.unwrap();
    let account_id2 = account2["id"].as_str().unwrap();
    println!("Account 2 ID: {}", account_id2);

    // 5. Transfer between accounts
    let transfer_payload = json!({
        "from_account_id": account_id,
        "to_account_id": account_id2,
        "amount": "100.00",
        "currency": "USD",
        "description": "Test transfer"
    });

    let resp = client
        .post(format!("{}/transfers", BASE_URL))
        .bearer_auth(&token)
        .json(&transfer_payload)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let transfer: serde_json::Value = resp.json().await.unwrap();
    println!("Transfer: {}", transfer);

    // 6. List accounts
    let resp = client
        .get(format!("{}/accounts", BASE_URL))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let accounts: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert_eq!(accounts.len(), 2);

    // 7. List transfers
    let resp = client
        .get(format!("{}/transfers?account_id={}", BASE_URL, account_id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let transfers: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert_eq!(transfers.len(), 1);

    // 8. List entries
    let resp = client
        .get(format!("{}/entries?account_id={}", BASE_URL, account_id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let entries: Vec<serde_json::Value> = resp.json().await.unwrap();
    // Should have at least 2 entries (transfer_out and transfer_in)
    assert!(entries.len() >= 2);

    println!("All tests passed!");
}

async fn setup_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/simplebank_test?sslmode=disable".to_string());
    
    let pool = PgPool::connect(&database_url).await.unwrap();
    
    // Clean up
    sqlx::query("DELETE FROM entries").execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM transfers").execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM accounts").execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM users").execute(&pool).await.unwrap();
    
    pool
}
