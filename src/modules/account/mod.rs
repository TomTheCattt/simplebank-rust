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
        .route("/", post(handler::create_account).get(handler::list_accounts))
        .route("/:id", get(handler::get_account).patch(handler::update_account))
}
