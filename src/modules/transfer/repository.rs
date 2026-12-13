use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use anyhow::Result;
use crate::modules::transfer::model::{Transfer, TransferStatus};

pub struct TransferRepository;

impl TransferRepository {
    pub async fn create(pool: &PgPool, transfer: &Transfer) -> Result<Transfer> {
        let transfer = sqlx::query_as!(
            Transfer,
            r#"
            INSERT INTO transfers (id, from_account_id, to_account_id, amount, currency, status, description, created_at, completed_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING id, from_account_id, to_account_id, amount, currency, status as "status: TransferStatus", description, created_at, completed_at
            "#,
            transfer.id,
            transfer.from_account_id,
            transfer.to_account_id,
            transfer.amount,
            transfer.currency,
            transfer.status as TransferStatus,
            transfer.description,
            transfer.created_at,
            transfer.completed_at
        )
        .fetch_one(pool)
        .await?;
        Ok(transfer)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Transfer>> {
        let transfer = sqlx::query_as!(
            Transfer,
            r#"
            SELECT id, from_account_id, to_account_id, amount, currency, status as "status: TransferStatus", description, created_at, completed_at
            FROM transfers WHERE id = $1
            "#,
            id
        )
        .fetch_optional(pool)
        .await?;
        Ok(transfer)
    }

    pub async fn find_by_account_id(pool: &PgPool, account_id: Uuid) -> Result<Vec<Transfer>> {
        let transfers = sqlx::query_as!(
            Transfer,
            r#"
            SELECT id, from_account_id, to_account_id, amount, currency, status as "status: TransferStatus", description, created_at, completed_at
            FROM transfers 
            WHERE from_account_id = $1 OR to_account_id = $1
            ORDER BY created_at DESC
            "#,
            account_id
        )
        .fetch_all(pool)
        .await?;
        Ok(transfers)
    }

    pub async fn update_status(pool: &PgPool, id: Uuid, status: TransferStatus, completed_at: Option<chrono::DateTime<chrono::Utc>>) -> Result<Transfer> {
        let transfer = sqlx::query_as!(
            Transfer,
            r#"
            UPDATE transfers 
            SET status = $2, completed_at = $3
            WHERE id = $1
            RETURNING id, from_account_id, to_account_id, amount, currency, status as "status: TransferStatus", description, created_at, completed_at
            "#,
            id,
            status as TransferStatus,
            completed_at
        )
        .fetch_one(pool)
        .await?;
        Ok(transfer)
    }
}
