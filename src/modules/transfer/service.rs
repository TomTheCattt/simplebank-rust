use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use anyhow::Result;
use sqlx::PgPool;
use crate::modules::transfer::{model::{Transfer, TransferStatus}, repository::TransferRepository};
use crate::modules::account::service::AccountService;

pub struct TransferService;

impl TransferService {
    pub async fn create_transfer(
        pool: &PgPool,
        from_account_id: Uuid,
        to_account_id: Uuid,
        amount: Decimal,
        currency: String,
        description: Option<String>,
        user_id: Uuid,
    ) -> Result<Transfer> {
        // Verify accounts exist and belong to user
        let from_account = AccountService::get_account(pool, from_account_id).await?;
        let to_account = AccountService::get_account(pool, to_account_id).await?;

        if from_account.user_id != user_id {
            anyhow::bail!("Source account does not belong to user");
        }

        if from_account.currency != currency || to_account.currency != currency {
            anyhow::bail!("Currency mismatch");
        }

        if !from_account.is_active || !to_account.is_active {
            anyhow::bail!("Account is not active");
        }

        if from_account.balance < amount {
            anyhow::bail!("Insufficient funds");
        }

        if from_account_id == to_account_id {
            anyhow::bail!("Cannot transfer to same account");
        }

        // Start transaction
        let mut tx = pool.begin().await?;

        // Subtract from source account
        AccountService::subtract_balance(&mut *tx, from_account_id, amount).await?;

        // Add to destination account
        AccountService::add_balance(&mut *tx, to_account_id, amount).await?;

        // Create transfer record
        let now = Utc::now();
        let transfer = Transfer {
            id: Uuid::new_v4(),
            from_account_id,
            to_account_id,
            amount,
            currency,
            status: TransferStatus::Completed,
            description,
            created_at: now,
            completed_at: Some(now),
        };

        let transfer = TransferRepository::create(&mut *tx, &transfer).await?;

        tx.commit().await?;

        Ok(transfer)
    }

    pub async fn get_transfer(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Transfer> {
        let transfer = TransferRepository::find_by_id(pool, id).await?
            .ok_or_else(|| anyhow::anyhow!("Transfer not found"))?;

        // Verify user owns one of the accounts
        let from_account = AccountService::get_account(pool, transfer.from_account_id).await?;
        let to_account = AccountService::get_account(pool, transfer.to_account_id).await?;

        if from_account.user_id != user_id && to_account.user_id != user_id {
            anyhow::bail!("Access denied");
        }

        Ok(transfer)
    }

    pub async fn list_transfers(pool: &PgPool, account_id: Uuid, user_id: Uuid) -> Result<Vec<Transfer>> {
        // Verify account belongs to user
        let account = AccountService::get_account(pool, account_id).await?;
        if account.user_id != user_id {
            anyhow::bail!("Access denied");
        }

        TransferRepository::find_by_account_id(pool, account_id).await
    }
}

// Extend AccountService to work with transactions
impl AccountService {
    pub async fn add_balance(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, id: Uuid, amount: Decimal) -> Result<crate::modules::account::model::Account> {
        let account = sqlx::query_as!(
            crate::modules::account::model::Account,
            r#"
            UPDATE accounts 
            SET balance = balance + $2, updated_at = $3
            WHERE id = $1
            RETURNING id, user_id, name, account_type as "account_type: crate::modules::account::model::AccountType", currency, balance, is_active, created_at, updated_at
            "#,
            id,
            amount,
            chrono::Utc::now()
        )
        .fetch_one(&mut **tx)
        .await?;
        Ok(account)
    }

    pub async fn subtract_balance(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, id: Uuid, amount: Decimal) -> Result<crate::modules::account::model::Account> {
        let account = sqlx::query_as!(
            crate::modules::account::model::Account,
            r#"
            UPDATE accounts 
            SET balance = balance - $2, updated_at = $3
            WHERE id = $1 AND balance >= $2
            RETURNING id, user_id, name, account_type as "account_type: crate::modules::account::model::AccountType", currency, balance, is_active, created_at, updated_at
            "#,
            id,
            amount,
            chrono::Utc::now()
        )
        .fetch_one(&mut **tx)
        .await?;
        Ok(account)
    }
}
