use serde::{Deserialize, Serialize};
use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use crate::modules::entry::model::EntryType;

#[derive(Debug, Serialize)]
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

impl From<crate::modules::entry::model::EntryResponse> for EntryResponse {
    fn from(entry: crate::modules::entry::model::EntryResponse) -> Self {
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

#[derive(Debug, Deserialize)]
pub struct ListEntriesQuery {
    pub account_id: Uuid,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    50
}
