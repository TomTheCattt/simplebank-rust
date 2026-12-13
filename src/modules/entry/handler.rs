use axum::{
    extract::{State, Path, Extension, Query},
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;
use anyhow::Result;
use crate::{AppState, modules::user::dto::Claims, modules::entry::{service::EntryService, dto::{EntryResponse, ListEntriesQuery}}};

pub async fn list_entries(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Query(params): Query<ListEntriesQuery>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let entries = EntryService::list_entries(
        &state.pool,
        params.account_id,
        user_id,
        params.limit,
        params.offset,
    ).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response: Vec<EntryResponse> = entries.into_iter().map(|e| EntryResponse::from(e.into())).collect();
    Ok(Json(response))
}

pub async fn get_entry(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let entry = EntryService::get_entry(&state.pool, id, user_id)
        .await.map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(Json(EntryResponse::from(entry.into())))
}
