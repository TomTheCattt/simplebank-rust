use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Entry {
    pub id: Uuid,
    pub account_id: Uuid,
    pub transfer_id: Option<Uuid>,
    pub amount: Decimal,
    pub currency: String,
    pub entry_type: EntryType,
    pub description: Option<String>,
    pub balance_after: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "entry_type", rename_all = "lowercase")]
pub enum EntryType {
    Deposit,
    Withdrawal,
    TransferIn,
    TransferOut,
    Interest,
    Fee,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryResponse {
    pub id: Uuid,
    pub account_id: Uuid,
    pub transfer_id: Option<Uuid>,
    pub amount: Decimal,
    pub currency: String,
    pub entry_type: EntryType,
    pub description: Option<String>,
    pub balance_after: Decimal,
    pub created_at: DateTime<Utc>,
}

impl From<Entry> for EntryResponse {
    fn from(entry: Entry) -> Self {
        Self {
            id: entry.id,
            account_id: entry.account_id,
            transfer_id: entry.transfer_id,
            amount: entry.amount,
            currency: entry.currency,
            entry_type: entry.entry_type,
            description: entry.description,
            balance_after: entry.balance_after,
            created_at: entry.created_at,
        }
    }
}
