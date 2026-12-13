use axum::{Router, routing::get};
use crate::AppState;
use std::sync::Arc;

pub mod model;
pub mod repository;
pub mod service;
pub mod handler;
pub mod dto;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handler::list_entries))
        .route("/:id", get(handler::get_entry))
}
