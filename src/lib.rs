//! SimpleBank - Core library

pub mod modules;
pub mod shared;

use axum::{Router, routing::{get, post, patch, delete}, middleware};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use std::sync::Arc;

pub use shared::config::Config;
pub use shared::auth::auth_middleware;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub config: Config,
}

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let app = create_router(Arc::new(state));

    let listener = tokio::net::TcpListener::bind(&state.config.server_addr()).await?;
    tracing::info!("Server listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;
    Ok(())
}

fn create_router(state: Arc<AppState>) -> Router {
    let protected_routes = modules::routes(state.clone())
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api/v1/auth", modules::user::routes())
        .nest("/api/v1", protected_routes)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health_check() -> &'static str {
    "OK"
}
