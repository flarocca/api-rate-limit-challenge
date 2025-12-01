use anyhow::Result;
use postgres_models::DatabaseConfig;
use redis_cache::RedisConfig;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub environment: String,
    pub database_config: DatabaseConfig,
    pub redis_config: RedisConfig,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3033".to_string())
                .parse()?,
            environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
            database_config: DatabaseConfig::from_env(),
            redis_config: RedisConfig::from_env(),
        })
    }
}
