use std::collections::HashMap;

use diesel::ExpressionMethods;
use diesel_async::RunQueryDsl;
use postgres_models::{
    DbConnection, DbError,
    models::RateLimit,
    schema::rate_limits::{self},
};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct RateLimitsRepository;

impl RateLimitsRepository {
    pub async fn get_by_account_id(
        &self,
        db_conn: &mut DbConnection,
        account_id: &str,
    ) -> Result<RateLimit, DbError> {
        let rate_limits =
            diesel::QueryDsl::filter(rate_limits::table, rate_limits::account_id.eq(account_id))
                .first::<RateLimit>(db_conn)
                .await?;

        Ok(rate_limits)
    }

    pub async fn get_all(&self, db_conn: &mut DbConnection) -> Result<Vec<RateLimit>, DbError> {
        let all = rate_limits::table.load::<RateLimit>(db_conn).await?;

        Ok(all)
    }
}

pub struct CachedRateLimitsRepository {
    inner: RateLimitsRepository,
    cache: RwLock<HashMap<String, RateLimit>>,
}

impl CachedRateLimitsRepository {
    pub fn new(inner: RateLimitsRepository) -> Self {
        Self {
            inner,
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn warm_up(&self, db_conn: &mut DbConnection) -> Result<(), DbError> {
        let all = self.inner.get_all(db_conn).await?;

        let mut cache = self.cache.write().await;
        cache.clear();
        for rl in all {
            cache.insert(rl.account_id.clone(), rl);
        }

        Ok(())
    }

    pub async fn get_by_account_id(
        &self,
        db_conn: &mut DbConnection,
        account_id: &str,
    ) -> Result<RateLimit, DbError> {
        {
            let cache = self.cache.read().await;
            if let Some(rate_limit) = cache.get(account_id) {
                return Ok(rate_limit.clone());
            }
        }

        let rate_limit = self.inner.get_by_account_id(db_conn, account_id).await?;

        {
            let mut cache = self.cache.write().await;
            cache.insert(rate_limit.account_id.clone(), rate_limit.clone());
        }

        Ok(rate_limit)
    }
}
