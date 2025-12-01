use crate::{
    AppState, event_processors::transaction_processor::TransactionEvent,
    extractors::database::DatabaseConnection,
};
use axum::{
    Json,
    extract::{FromRef, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use redis_cache::{QueueManager, RateLimiter};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc::error::TrySendError;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::errors::{AppError, AppResult};

const MAX_TRANSACTION_DATA_BYTES: usize = 1_000_000; // 1MB

#[derive(Debug, Deserialize, Validate)]
pub struct SubmitTransactionRequest {
    #[validate(length(
        min = 1,
        max = 255,
        message = "account_id must be 1-255 characters",
        code = "account_id_invalid_length"
    ))]
    pub account_id: String,

    #[validate(custom(function = "SubmitTransactionRequest::validate_transaction_data"))]
    pub transaction_data: Value,

    #[validate(range(min = -1000, max = 1000, message = "priority must be between -1000 and 1000", code = "priority_out_of_range"))]
    pub priority: Option<i32>,
}

impl SubmitTransactionRequest {
    fn validate_transaction_data(value: &Value) -> Result<(), ValidationError> {
        if value.is_null() {
            let mut err = ValidationError::new("transaction_data_null");
            err.message = Some("transaction_data cannot be null".into());
            return Err(err);
        }

        match serde_json::to_vec(value) {
            Ok(bytes) => {
                if bytes.len() > MAX_TRANSACTION_DATA_BYTES {
                    let mut err = ValidationError::new("transaction_data_too_large");
                    err.message = Some("transaction_data too large (max 1MB)".into());
                    return Err(err);
                }
            }
            Err(_) => {
                let mut err = ValidationError::new("transaction_data_invalid");
                err.message = Some("transaction_data must be valid JSON".into());
                return Err(err);
            }
        }

        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct SubmitTransactionResponse {
    pub transaction_id: Uuid,
    pub queue_position: i64,
    pub estimated_processing_time_seconds: i64,
    pub status: String,
    #[serde(skip)]
    headers: HeaderMap,
}

impl SubmitTransactionResponse {
    pub fn new(
        transaction_id: Uuid,
        queue_position: i64,
        estimated_processing_time_seconds: i64,
        status: String,
    ) -> Self {
        Self {
            transaction_id,
            queue_position,
            estimated_processing_time_seconds,
            status,
            headers: HeaderMap::new(),
        }
    }

    pub fn with_rate_limit_info(self, limit: u32, remaining: u32, reset_at: u64) -> Self {
        let mut headers = HeaderMap::new();

        headers.insert(
            "X-RateLimit-Limit",
            HeaderValue::from_str(&limit.to_string()).unwrap(),
        );
        headers.insert(
            "X-RateLimit-Remaining",
            HeaderValue::from_str(&remaining.to_string()).unwrap(),
        );
        headers.insert(
            "X-RateLimit-Reset",
            HeaderValue::from_str(&reset_at.to_string()).unwrap(),
        );

        Self { headers, ..self }
    }
}

impl IntoResponse for SubmitTransactionResponse {
    fn into_response(self) -> Response {
        let headers = self.headers.clone();
        (StatusCode::OK, headers, Json(self)).into_response()
    }
}

/// Submit a transaction to the queue
///
/// This is the main endpoint that candidates need to implement.
/// It should handle high-performance transaction queuing with proper
/// rate limiting, validation, and queue management.
///
/// Expected Performance: <100ms p99 latency, 10k+ concurrent requests
///
/// TODO: Implement the following steps in order:
///
/// Step 1: INPUT VALIDATION (Security Critical)
/// - Validate account_id: non-empty, reasonable length (< 255 chars)
/// - Validate transaction_data: not null, reasonable size (< 1MB)
/// - Validate priority: if provided, should be reasonable range (-1000 to 1000)
/// - Return 400 Bad Request for invalid input with descriptive errors
///
/// Step 2: RATE LIMITING (Performance Critical)
/// - Get rate limiter from state: &state.redis_pool
/// - Use libs/redis_cache/src/rate_limiter.rs::RateLimiter::check_rate_limit()
/// - Check account-specific limits from account_rate_limits table
/// - Return 429 Too Many Requests if exceeded
/// - MUST include rate limit headers in ALL responses:
///   - X-RateLimit-Limit: requests per minute allowed
///   - X-RateLimit-Remaining: requests remaining in current window
///   - X-RateLimit-Reset: timestamp when window resets
///
/// Step 3: DATABASE PERSISTENCE (Reliability Critical)
/// - Create NewTransactionQueue using libs/postgres_models/src/models.rs
/// - Generate UUID for transaction_id using Uuid::new_v4()
/// - Set created_at to current UTC timestamp
/// - Set status to "pending"
/// - Insert into transaction_queue table using diesel
/// - Handle database errors gracefully (return 500 Internal Server Error)
///
/// Step 4: QUEUE MANAGEMENT (Business Logic Critical)
/// - Use libs/redis_cache/src/queue_manager.rs::QueueManager
/// - Add transaction to Redis queue with priority
/// - Get current queue position considering priority ordering
/// - Higher priority numbers should be processed first
/// - Use Redis sorted sets for efficient priority queue
///
/// Step 5: RESPONSE CALCULATION
/// - Calculate estimated_processing_time_seconds:
///   - Base time: 30 seconds per transaction
///   - Multiply by queue position ahead of current transaction
///   - Cap at reasonable maximum (e.g., 3600 seconds)
/// - Return proper JSON response with all fields
///
/// Step 6: ERROR HANDLING
/// - All database errors should return 500 with generic message
/// - All Redis errors should return 500 with generic message  
/// - Invalid input should return 400 with specific validation errors
/// - Rate limiting should return 429 with retry information
/// - Log all errors for debugging but don't expose internals to client
///
/// PERFORMANCE REQUIREMENTS:
/// - This endpoint MUST handle 10,000+ concurrent requests
/// - p99 latency MUST be under 100ms
/// - Success rate MUST be >99% under normal load
/// - Use connection pooling efficiently (don't hold connections unnecessarily)
/// - Use prepared statements for database operations
///
/// SECURITY REQUIREMENTS:
/// - NO authentication required (this is intentional for the exercise)
/// - Validate ALL input thoroughly
/// - Prevent JSON injection attacks
/// - Don't expose internal error details
/// - Log security-relevant events
pub async fn handler<S>(
    State(state): State<S>,
    DatabaseConnection(mut db_conn): DatabaseConnection,
    Json(request): Json<SubmitTransactionRequest>,
) -> AppResult<SubmitTransactionResponse>
where
    S: Clone + Send + Sync + 'static,
    AppState: FromRef<S>,
{
    if let Err(e) = request.validate() {
        return Err(AppError::bad_request(format!("Invalid input: {e}")));
    }

    let account_id = request.account_id.as_str();
    let priority = request.priority;
    let transaction_data = request.transaction_data;

    let app_state = AppState::from_ref(&state);

    let rate_limiter = RateLimiter::new(&app_state.redis_pool);
    let queue_manager = QueueManager::new(&app_state.redis_pool);

    let account_rate_limits = app_state
        .rate_limits_repository
        .get_by_account_id(&mut db_conn, account_id)
        .await?;

    let rate_limit_result = rate_limiter
        .check_rate_limit(
            account_id,
            account_rate_limits
                .max_requests
                .try_into()
                .unwrap_or(u32::MAX),
            account_rate_limits
                .window_seconds
                .try_into()
                .unwrap_or(u64::MAX),
        )
        .await?;

    if !rate_limit_result.allowed {
        return Err(
            AppError::too_many_requests("Rate limit exceeded").with_rate_limit_info(
                account_rate_limits.max_requests as u32,
                rate_limit_result.remaining,
                rate_limit_result.reset_at,
            ),
        );
    }

    let id = Uuid::new_v4();
    let status = "pending".to_string();
    let new_transaction = TransactionEvent::NewTransaction {
        id,
        account_id: account_id.to_owned(),
        transaction_data: transaction_data.clone(),
        priority: priority.unwrap_or(0),
        status: status.to_owned(),
    };

    app_state
        .event_sender
        .try_send(new_transaction)
        .map_err(|e| match e {
            TrySendError::Full(_) => AppError::too_many_requests("Rate limit exceeded"),
            TrySendError::Closed(_) => {
                AppError::internal_server_error("Transaction processor is unavailable")
            }
        })?;

    let queue_position = queue_manager
        .enqueue_with_priority("transactions", &id.to_string(), priority.unwrap_or(0))
        .await?;

    let estimated_processing_time_seconds = std::cmp::min(queue_position * 30, 3600);

    let response = SubmitTransactionResponse::new(
        id,
        queue_position,
        estimated_processing_time_seconds,
        status,
    )
    .with_rate_limit_info(
        account_rate_limits.max_requests as u32,
        rate_limit_result.remaining,
        rate_limit_result.reset_at,
    );

    Ok(response)
}
