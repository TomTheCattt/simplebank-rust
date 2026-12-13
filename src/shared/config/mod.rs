use config::{Config as ConfigBuilder, Environment, File};
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub app_env: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        
        let builder = ConfigBuilder::builder()
            .add_source(File::with_name(".env").required(false))
            .add_source(Environment::with_prefix("APP").separator("_"));

        let config: Config = builder.build()?.try_deserialize()?;
        Ok(config)
    }

    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}
