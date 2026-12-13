use axum::{
    extract::{State, Path, Extension, Query},
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use validator::Validate;
use uuid::Uuid;
use anyhow::Result;
use crate::{AppState, modules::user::dto::Claims, modules::transfer::{service::TransferService, dto::{CreateTransferRequest, TransferResponse}}};

pub async fn create_transfer(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(payload): Json<CreateTransferRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let transfer = TransferService::create_transfer(
        &state.pool,
        payload.from_account_id,
        payload.to_account_id,
        payload.amount,
        payload.currency,
        payload.description,
        user_id,
    ).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(TransferResponse::from(transfer.into()))))
}

pub async fn list_transfers(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Query(params): Query<ListTransfersQuery>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let account_id = params.account_id
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "account_id query parameter required".to_string()))?;

    let transfers = TransferService::list_transfers(&state.pool, account_id, user_id)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response: Vec<TransferResponse> = transfers.into_iter().map(|t| TransferResponse::from(t.into())).collect();
    Ok(Json(response))
}

pub async fn get_transfer(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let transfer = TransferService::get_transfer(&state.pool, id, user_id)
        .await.map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(Json(TransferResponse::from(transfer.into())))
}

#[derive(Debug, Deserialize)]
pub struct ListTransfersQuery {
    pub account_id: Option<Uuid>,
}
