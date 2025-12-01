use config::{Config, Environment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub max_size: usize,
    pub timeout_wait_ms: u64,
    pub timeout_create_ms: u64,
    pub timeout_recycle_ms: u64,
}

impl RedisConfig {
    const CONFIG_PREFIX: &'static str = "REDIS";

    pub fn from_env() -> Self {
        Config::builder()
            .add_source(Environment::with_prefix(Self::CONFIG_PREFIX).separator("__"))
            .build()
            .unwrap()
            .try_deserialize::<RedisConfig>()
            .expect("Failed to deserialize Redis config")
    }
}
