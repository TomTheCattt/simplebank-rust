use axum::{
    extract::{State, Extension},
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use validator::Validate;
use anyhow::Result;
use crate::{AppState, modules::user::{service::UserService, dto::{RegisterRequest, LoginRequest, AuthResponse, UpdateProfileRequest, UserResponse, Claims}}};

pub async fn register(
    State(state): State<crate::AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user = UserService::register(
        &state.pool,
        payload.username,
        payload.email,
        payload.password,
        payload.full_name,
    ).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let token = UserService::generate_token(&user, &state.config)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AuthResponse {
        token,
        user: UserResponse::from(user.into()),
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn login(
    State(state): State<crate::AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user = UserService::login(&state.pool, &payload.email, &payload.password)
        .await.map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;

    let token = UserService::generate_token(&user, &state.config)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = AuthResponse {
        token,
        user: UserResponse::from(user.into()),
    };

    Ok(Json(response))
}

pub async fn get_profile(
    Extension(claims): Extension<Claims>,
    State(state): State<crate::AppState>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let user = UserService::get_profile(&state.pool, user_id)
        .await.map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;

    Ok(Json(UserResponse::from(user.into())))
}

pub async fn update_profile(
    Extension(claims): Extension<Claims>,
    State(state): State<crate::AppState>,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    payload.validate().map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid user ID".to_string()))?;

    let user = UserService::update_profile(&state.pool, user_id, payload.full_name)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(UserResponse::from(user.into())))
}
