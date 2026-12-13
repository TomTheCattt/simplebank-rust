use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use anyhow::Result;
use sqlx::PgPool;
use crate::modules::entry::{model::{Entry, EntryType}, repository::EntryRepository};
use crate::modules::account::service::AccountService;

pub struct EntryService;

impl EntryService {
    pub async fn create_entry(
        pool: &PgPool,
        account_id: Uuid,
        transfer_id: Option<Uuid>,
        amount: Decimal,
        currency: String,
        entry_type: EntryType,
        description: Option<String>,
    ) -> Result<Entry> {
        // Get current balance
        let account = AccountService::get_account(pool, account_id).await?;
        let balance_after = match entry_type {
            EntryType::Deposit | EntryType::TransferIn | EntryType::Interest => account.balance + amount,
            EntryType::Withdrawal | EntryType::TransferOut | EntryType::Fee => account.balance - amount,
        };

        let now = Utc::now();
        let entry = Entry {
            id: Uuid::new_v4(),
            account_id,
            transfer_id,
            amount,
            currency,
            entry_type,
            description,
            balance_after,
            created_at: now,
        };

        EntryRepository::create(pool, &entry).await
    }

    pub async fn get_entry(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Entry> {
        let entry = EntryRepository::find_by_id(pool, id).await?
            .ok_or_else(|| anyhow::anyhow!("Entry not found"))?;

        // Verify user owns the account
        let account = AccountService::get_account(pool, entry.account_id).await?;
        if account.user_id != user_id {
            anyhow::bail!("Access denied");
        }

        Ok(entry)
    }

    pub async fn list_entries(
        pool: &PgPool,
        account_id: Uuid,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Entry>> {
        // Verify account belongs to user
        let account = AccountService::get_account(pool, account_id).await?;
        if account.user_id != user_id {
            anyhow::bail!("Access denied");
        }

        EntryRepository::find_by_account_id(pool, account_id, limit, offset).await
    }

    pub async fn create_entry_with_tx(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        account_id: Uuid,
        transfer_id: Option<Uuid>,
        amount: Decimal,
        currency: String,
        entry_type: EntryType,
        description: Option<String>,
        balance_after: Decimal,
    ) -> Result<Entry> {
        let now = Utc::now();
        let entry = Entry {
            id: Uuid::new_v4(),
            account_id,
            transfer_id,
            amount,
            currency,
            entry_type,
            description,
            balance_after,
            created_at: now,
        };

        EntryRepository::create_with_tx(tx, &entry).await
    }
}
