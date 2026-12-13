use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use anyhow::Result;
use crate::modules::entry::model::{Entry, EntryType};

pub struct EntryRepository;

impl EntryRepository {
    pub async fn create(pool: &PgPool, entry: &Entry) -> Result<Entry> {
        let entry = sqlx::query_as!(
            Entry,
            r#"
            INSERT INTO entries (id, account_id, transfer_id, amount, currency, entry_type, description, balance_after, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, account_id, transfer_id, amount, currency, entry_type as "entry_type: EntryType", description, balance_after, created_at
            "#,
            entry.id,
            entry.account_id,
            entry.transfer_id,
            entry.amount,
            entry.currency,
            entry.entry_type as EntryType,
            entry.description,
            entry.balance_after,
            entry.created_at
        )
        .fetch_one(pool)
        .await?;
        Ok(entry)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Entry>> {
        let entry = sqlx::query_as!(
            Entry,
            r#"
            SELECT id, account_id, transfer_id, amount, currency, entry_type as "entry_type: EntryType", description, balance_after, created_at
            FROM entries WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await?;
        Ok(entry)
    }

    pub async fn find_by_account_id(
        pool: &PgPool, 
        account_id: Uuid, 
        limit: i64, 
        offset: i64
    ) -> Result<Vec<Entry>> {
        let entries = sqlx::query_as!(
            Entry,
            r#"
            SELECT id, account_id, transfer_id, amount, currency, entry_type as "entry_type: EntryType", description, balance_after, created_at
            FROM entries 
            WHERE account_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            account_id,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?;
        Ok(entries)
    }

    pub async fn create_with_tx(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        entry: &Entry
    ) -> Result<Entry> {
        let entry = sqlx::query_as!(
            Entry,
            r#"
            INSERT INTO entries (id, account_id, transfer_id, amount, currency, entry_type, description, balance_after, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, account_id, transfer_id, amount, currency, entry_type as "entry_type: EntryType", description, balance_after, created_at
            "#,
            entry.id,
            entry.account_id,
            entry.transfer_id,
            entry.amount,
            entry.currency,
            entry.entry_type as EntryType,
            entry.description,
            entry.balance_after,
            entry.created_at
        )
        .fetch_one(&mut **tx)
        .await?;
        Ok(entry)
    }
}
