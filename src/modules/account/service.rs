use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use anyhow::Result;
use crate::modules::account::{model::{Account, AccountType}, repository::AccountRepository};

pub struct AccountService;

impl AccountService {
    pub async fn create_account(
        pool: &sqlx::PgPool,
        user_id: Uuid,
        name: String,
        account_type: AccountType,
        currency: String,
        initial_balance: Decimal,
    ) -> Result<Account> {
        let now = Utc::now();
        let account = Account {
            id: Uuid::new_v4(),
            user_id,
            name,
            account_type,
            currency,
            balance: initial_balance,
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        AccountRepository::create(pool, &account).await
    }

    pub async fn get_account(pool: &sqlx::PgPool, id: Uuid) -> Result<Account> {
        AccountRepository::find_by_id(pool, id).await?
            .ok_or_else(|| anyhow::anyhow!("Account not found"))
    }

    pub async fn list_accounts(pool: &sqlx::PgPool, user_id: Uuid) -> Result<Vec<Account>> {
        AccountRepository::find_by_user_id(pool, user_id).await
    }

    pub async fn update_account(
        pool: &sqlx::PgPool,
        id: Uuid,
        name: Option<String>,
        is_active: Option<bool>,
    ) -> Result<Account> {
        let mut account = Self::get_account(pool, id).await?;

        if let Some(name) = name {
            account.name = name;
        }
        if let Some(is_active) = is_active {
            account.is_active = is_active;
        }
        account.updated_at = Utc::now();

        AccountRepository::update(pool, &account).await
    }

    pub async fn add_balance(pool: &sqlx::PgPool, id: Uuid, amount: Decimal) -> Result<Account> {
        AccountRepository::update_balance(pool, id, amount).await
    }

    pub async fn subtract_balance(pool: &sqlx::PgPool, id: Uuid, amount: Decimal) -> Result<Account> {
        let account = Self::get_account(pool, id).await?;
        if account.balance < amount {
            anyhow::bail!("Insufficient funds");
        }
        AccountRepository::update_balance(pool, id, -amount).await
    }
}
