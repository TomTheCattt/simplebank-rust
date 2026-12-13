use tracing_subscriber::{fmt, EnvFilter, prelude::*};
use tracing_appender::rolling;
use std::io;

pub fn init_tracing() -> anyhow::Result<()> {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,axum=debug,tower_http=debug"));

    let (non_blocking, _guard) = rolling::daily("logs", "simplebank.log")
        .try_init()?;

    let fmt_layer = fmt::layer()
        .with_writer(non_blocking)
        .json()
        .with_current_span(true)
        .with_span_list(true);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .init();

    Ok(())
}

// For development with stdout
pub fn init_tracing_stdout() -> anyhow::Result<()> {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,axum=debug,tower_http=debug"));

    let fmt_layer = fmt::layer()
        .with_writer(io::stdout)
        .pretty()
        .with_thread_ids(true)
        .with_thread_names(true);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .init();

    Ok(())
}
