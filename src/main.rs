//! SimpleBank - Main entry point

use simplebank::{run, AppState};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    simplebank::shared::observability::init_tracing_stdout()?;

    // Load configuration
    let config = simplebank::shared::config::Config::load()?;
    info!("Configuration loaded");

    // Initialize database
    let pool = simplebank::shared::database::create_pool(&config.database_url, config.database_max_connections).await?;
    info!("Database pool created");

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    info!("Migrations applied");

    // Create app state
    let state = AppState { pool, config };

    // Run server
    run(state).await?;

    Ok(())
}
