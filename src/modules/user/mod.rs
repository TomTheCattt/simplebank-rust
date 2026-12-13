use axum::{Router, routing::{get, post, patch}};
use crate::AppState;
use std::sync::Arc;

pub mod model;
pub mod repository;
pub mod service;
pub mod handler;
pub mod dto;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(handler::register))
        .route("/login", post(handler::login))
}

pub fn protected_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/me", get(handler::get_profile).patch(handler::update_profile))
}
