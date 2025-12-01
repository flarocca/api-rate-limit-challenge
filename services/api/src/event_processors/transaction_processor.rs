use diesel_async::RunQueryDsl;
use postgres_models::{DbPool, models::NewTransactionQueue, schema::transaction_queue};
use serde_json::Value;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum TransactionEvent {
    NewTransaction {
        id: Uuid,
        account_id: String,
        transaction_data: serde_json::Value,
        priority: i32,
        status: String,
    },
}

pub struct TransactionProcessor {
    receiver: Receiver<TransactionEvent>,
    db_pool: DbPool,
}

impl TransactionProcessor {
    pub fn new(receiver: Receiver<TransactionEvent>, db_pool: DbPool) -> Self {
        Self { receiver, db_pool }
    }

    pub fn start(mut self) -> JoinHandle<()> {
        tokio::spawn(async move {
            info!("TransactionProcessor started");

            while let Some(event) = self.receiver.recv().await {
                if let Err(err) = self.handle_event(event).await {
                    error!("Failed to process transaction: {}", err);
                }
            }

            // let mut buffer: Vec<NewTransactionQueue> = Vec::with_capacity(1024);
            // let mut interval = time::interval(Duration::from_millis(100));
            //
            // loop {
            //     tokio::select! {
            //         maybe_event = self.receiver.recv() => {
            //             match maybe_event {
            //                 Some(event) => {
            //                     if let Some(new_tx) = Self::map_event(event) {
            //                         buffer.push(new_tx);
            //                     }
            //                 }
            //                 None => {
            //                     if let Err(err) = self.flush_batch(&mut buffer).await {
            //                         error!("Failed to flush final batch: {}", err);
            //                     }
            //                     break;
            //                 }
            //             }
            //         }
            //         _ = interval.tick() => {
            //             if let Err(err) = self.flush_batch(&mut buffer).await {
            //                 error!("Failed to flush batch: {}", err);
            //             }
            //         }
            //     }
            // }

            info!("TransactionProcessor stopped (channel closed)");
        })
    }

    async fn handle_event(&self, event: TransactionEvent) -> anyhow::Result<()> {
        match event {
            TransactionEvent::NewTransaction {
                id,
                account_id,
                transaction_data,
                priority,
                status,
            } => {
                self.handle_new_transaction(id, account_id, transaction_data, priority, status)
                    .await?;
            }
        }

        Ok(())
    }

    async fn handle_new_transaction(
        &self,
        id: Uuid,
        account_id: String,
        transaction_data: Value,
        priority: i32,
        status: String,
    ) -> anyhow::Result<()> {
        let mut conn = self
            .db_pool
            .get_owned()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to get DB connection: {}", e))?;

        let new_tx = NewTransactionQueue {
            id,
            account_id,
            transaction_data,
            priority,
            status,
            scheduled_at: Some(chrono::Utc::now()),
            retry_count: 1, // TODO: Revisit
            max_retries: 3, // TODO: Revisit
        };

        diesel::insert_into(transaction_queue::table)
            .values(&new_tx)
            .execute(&mut conn)
            .await?;

        Ok(())
    }

    // async fn flush_batch(&self, buffer: &mut Vec<NewTransactionQueue>) -> anyhow::Result<()> {
    //     if buffer.is_empty() {
    //         return Ok(());
    //     }
    //
    //     let mut batch = Vec::with_capacity(buffer.len());
    //     std::mem::swap(buffer, &mut batch);
    //
    //     let mut conn = self
    //         .db_pool
    //         .get_owned()
    //         .await
    //         .map_err(|e| anyhow::anyhow!("Failed to get DB connection: {}", e))?;
    //
    //     diesel::insert_into(transaction_queue::table)
    //         .values(&batch)
    //         .execute(&mut conn)
    //         .await?;
    //
    //     Ok(())
    // }

    // fn map_event(event: TransactionEvent) -> Option<NewTransactionQueue> {
    //     match event {
    //         TransactionEvent::NewTransaction {
    //             id,
    //             account_id,
    //             transaction_data,
    //             priority,
    //             status,
    //         } => {
    //             Some(NewTransactionQueue {
    //                 id,
    //                 account_id,
    //                 transaction_data,
    //                 priority,
    //                 status,
    //                 scheduled_at: Some(chrono::Utc::now()),
    //                 retry_count: 1, // TODO: revisit
    //                 max_retries: 3, // TODO: revisit
    //             })
    //         }
    //     }
    // }
}
