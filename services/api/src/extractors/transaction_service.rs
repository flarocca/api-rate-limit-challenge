// use crate::AppState;
// use axum::{
//     extract::{FromRef, FromRequestParts},
//     http::{StatusCode, request::Parts},
// };
// use redis_cache::{QueueManager, RateLimiter};
//
// use crate::{
//     repositories::transaction_repository::TransactionsRepository,
//     services::transaction_service::TransactionService,
// };
//
// pub struct TransactionServiceEnvelope(pub TransactionService);
//
// impl<S> FromRequestParts<S> for TransactionServiceEnvelope
// where
//     AppState: FromRef<S>,
//     S: Send + Sync,
// {
//     type Rejection = StatusCode;
//
//     async fn from_request_parts(_parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
//         let app_state = AppState::from_ref(state);
//
//         let rate_limiter = RateLimiter::new(app_state.redis_pool.clone());
//         let queue_manager = QueueManager::new(app_state.redis_pool.clone());
//         let transaction_repository = TransactionsRepository::new(app_state.db_pool.clone());
//
//         let service = TransactionService::new(
//             rate_limiter,
//             queue_manager,
//             app_state.rate_limits_repository,
//             transaction_repository,
//         );
//
//         Ok(TransactionServiceEnvelope(service))
//     }
// }
