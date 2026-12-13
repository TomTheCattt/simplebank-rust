use axum::{
    extract::{State, Path, Extension},
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use validator::Validate;
use uuid::Uuid;
use anyhow::Result;
use crate::{AppState, modules::user::dto::Claims, modules::account::{service::AccountService, dto::{CreateAccountRequest, UpdateAccountRequest, AccountResponse}}};

pub async fn create_account(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(payload): Json<CreateAccountRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let account = AccountService::create_account(
        &state.pool,
        user_id,
        payload.name,
        payload.account_type,
        payload.currency,
        payload.initial_balance,
    ).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(AccountResponse::from(account.into()))))
}

pub async fn list_accounts(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let accounts = AccountService::list_accounts(&state.pool, user_id)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response: Vec<AccountResponse> = accounts.into_iter().map(|a| AccountResponse::from(a.into())).collect();
    Ok(Json(response))
}

pub async fn get_account(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let account = AccountService::get_account(&state.pool, id)
        .await.map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    // Check ownership
    if account.user_id != user_id {
        return Err((StatusCode::FORBIDDEN, "Access denied".to_string()));
    }

    Ok(Json(AccountResponse::from(account.into())))
}

pub async fn update_account(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAccountRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let account = AccountService::get_account(&state.pool, id)
        .await.map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    if account.user_id != user_id {
        return Err((StatusCode::FORBIDDEN, "Access denied".to_string()));
    }

    let account = AccountService::update_account(&state.pool, id, payload.name, payload.is_active)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AccountResponse::from(account.into())))
}
