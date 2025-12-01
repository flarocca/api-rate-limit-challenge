use anyhow::Result;
use axum::Router;
use postgres_models::DbPool;
use std::net::SocketAddr;
use tokio::{sync::mpsc, task::JoinHandle};
use tracing::info;
use transaction_queue_api::{
    AppState,
    config::Config,
    event_processors::transaction_processor::{TransactionEvent, TransactionProcessor},
    health::HealthRoutesExtensions,
    infrastructure::{self, CorsExtensions, ServerUtilsExtensions, TracingExtensions},
    v1::V1RoutesExtensions,
};

#[tokio::main]
async fn main() -> Result<()> {
    infrastructure::init_infrastructure().await;

    let config = Config::from_env()?;

    let db_pool = postgres_models::create_pool_from_config(&config.database_config)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to create database pool: {}", e))?;

    let (tx, handle) = spawn_transaction_processor(db_pool.clone());

    let state = AppState::new(&config.redis_config, db_pool, tx).await?;

    let app = Router::new()
        .add_health_routes()
        .add_v1_routes()
        .with_concurrency_limit()
        .with_compression()
        .with_cors()
        .with_state(state)
        .with_tracing()
        .with_request_id()
        .with_correlation_id()
        // Chose 10MB arbitrarily to match the test
        .with_body_limit_10mb()
        .with_timeout();

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    handle.abort();

    Ok(())
}

pub fn spawn_transaction_processor(
    db_pool: DbPool,
) -> (mpsc::Sender<TransactionEvent>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel::<TransactionEvent>(10000);

    let processor = TransactionProcessor::new(rx, db_pool);

    let handle = processor.start();

    (tx, handle)
}
