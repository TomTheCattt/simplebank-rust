pub mod user;
pub mod account;
pub mod transfer;
pub mod entry;

use axum::{Router, routing::{get, post, patch, delete}};
use crate::AppState;
use std::sync::Arc;

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .nest("/auth", user::routes())
        .nest("/users", user::protected_routes())
        .nest("/accounts", account::routes())
        .nest("/transfers", transfer::routes())
        .nest("/entries", entry::routes())
        .with_state(state)
}
