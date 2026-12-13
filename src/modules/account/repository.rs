use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use anyhow::Result;
use crate::modules::account::model::{Account, AccountType};

pub struct AccountRepository;

impl AccountRepository {
    pub async fn create(pool: &PgPool, account: &Account) -> Result<Account> {
        let account = sqlx::query_as!(
            Account,
            r#"
            INSERT INTO accounts (id, user_id, name, account_type, currency, balance, is_active, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, user_id, name, account_type as "account_type: AccountType", currency, balance, is_active, created_at, updated_at
            "#,
            account.id,
            account.user_id,
            account.name,
            account.account_type as AccountType,
            account.currency,
            account.balance,
            account.is_active,
            account.created_at,
            account.updated_at
        )
        .fetch_one(pool)
        .await?;
        Ok(account)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Account>> {
        let account = sqlx::query_as!(
            Account,
            r#"
            SELECT id, user_id, name, account_type as "account_type: AccountType", currency, balance, is_active, created_at, updated_at
            FROM accounts WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await?;
        Ok(account)
    }

    pub async fn find_by_user_id(pool: &PgPool, user_id: Uuid) -> Result<Vec<Account>> {
        let accounts = sqlx::query_as!(
            Account,
            r#"
            SELECT id, user_id, name, account_type as "account_type: AccountType", currency, balance, is_active, created_at, updated_at
            FROM accounts WHERE user_id = $1 ORDER BY created_at DESC
            "#,
            user_id
        )
        .fetch_all(pool)
        .await?;
        Ok(accounts)
    }

    pub async fn update(pool: &PgPool, account: &Account) -> Result<Account> {
        let account = sqlx::query_as!(
            Account,
            r#"
            UPDATE accounts 
            SET name = $2, account_type = $3, currency = $4, balance = $5, is_active = $6, updated_at = $7
            WHERE id = $1
            RETURNING id, user_id, name, account_type as "account_type: AccountType", currency, balance, is_active, created_at, updated_at
            "#,
            account.id,
            account.name,
            account.account_type as AccountType,
            account.currency,
            account.balance,
            account.is_active,
            account.updated_at
        )
        .fetch_one(pool)
        .await?;
        Ok(account)
    }

    pub async fn update_balance(pool: &PgPool, id: Uuid, amount: Decimal) -> Result<Account> {
        let account = sqlx::query_as!(
            Account,
            r#"
            UPDATE accounts 
            SET balance = balance + $2, updated_at = $3
            WHERE id = $1
            RETURNING id, user_id, name, account_type as "account_type: AccountType", currency, balance, is_active, created_at, updated_at
            "#,
            id,
            amount,
            chrono::Utc::now()
        )
        .fetch_one(pool)
        .await?;
        Ok(account)
    }
}
