use axum::{Router, routing::{get, post}};
use crate::AppState;
use std::sync::Arc;

pub mod model;
pub mod repository;
pub mod service;
pub mod handler;
pub mod dto;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(handler::create_transfer).get(handler::list_transfers))
        .route("/:id", get(handler::get_transfer))
}
