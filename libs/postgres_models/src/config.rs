use config::{Config, Environment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_size: usize,
    pub min_idle: usize,
    pub connection_timeout_ms: u64,
    pub idle_timeout_ms: u64,
}

impl DatabaseConfig {
    const CONFIG_PREFIX: &'static str = "DATABASE";

    pub fn from_env() -> Self {
        Config::builder()
            .add_source(Environment::with_prefix(Self::CONFIG_PREFIX).separator("__"))
            .build()
            .unwrap()
            .try_deserialize::<DatabaseConfig>()
            .expect("Failed to deserialize Database config")
    }
}
