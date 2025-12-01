pub mod config;
mod errors;
pub mod event_processors;
mod extractors;
pub mod health;
pub mod infrastructure;
mod repositories;
pub mod v1;

use std::sync::Arc;

use postgres_models::DbPool;
use redis_cache::{RedisConfig, RedisPool};
use tokio::sync::mpsc;

use crate::{
    event_processors::transaction_processor::TransactionEvent,
    repositories::rate_limit_repository::{CachedRateLimitsRepository, RateLimitsRepository},
};

#[derive(Clone)]
pub struct AppState {
    pub db_pool: DbPool,
    pub redis_pool: RedisPool,
    pub event_sender: mpsc::Sender<TransactionEvent>,
    pub rate_limits_repository: Arc<CachedRateLimitsRepository>,
}

impl AppState {
    pub async fn new(
        redis_config: &RedisConfig,
        db_pool: DbPool,
        event_sender: mpsc::Sender<TransactionEvent>,
    ) -> anyhow::Result<Self> {
        let redis_pool = redis_cache::create_pool_from_config(redis_config)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to create Redis pool: {}", e))?;
        let cached_rate_limits_repository = CachedRateLimitsRepository::new(RateLimitsRepository);

        let mut db_conn = db_pool
            .get_owned()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to get DB connection: {}", e))?;

        cached_rate_limits_repository.warm_up(&mut db_conn).await?;

        Ok(Self {
            db_pool,
            redis_pool,
            event_sender,
            rate_limits_repository: Arc::new(cached_rate_limits_repository),
        })
    }
}
