use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::DefaultBodyLimit,
    http::{Request, StatusCode},
    middleware::{self, Next},
    response::Response,
};
use tokio::time;
use tower::limit::ConcurrencyLimitLayer;
use tower_http::compression::CompressionLayer;

const MAX_BODY_SIZE_10MB: usize = 10 * 1024 * 1024;

pub trait ServerUtilsExtensions {
    fn with_compression(self) -> Self;
    fn with_concurrency_limit(self) -> Self;
    fn with_timeout(self) -> Self;
    fn with_body_limit_10mb(self) -> Self;
}

impl<S> ServerUtilsExtensions for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn with_compression(self) -> Self {
        self.layer(CompressionLayer::new())
    }

    fn with_concurrency_limit(self) -> Self {
        self.layer(ConcurrencyLimitLayer::new(1000))
    }

    fn with_timeout(self) -> Self {
        self.layer(middleware::from_fn(timeout_middleware))
    }

    fn with_body_limit_10mb(self) -> Self {
        self.layer(DefaultBodyLimit::max(MAX_BODY_SIZE_10MB))
    }
}

async fn timeout_middleware(
    req: Request<Body>,
    next: Next,
) -> Result<Response, (StatusCode, &'static str)> {
    match time::timeout(Duration::from_secs(5), next.run(req)).await {
        Ok(resp) => Ok(resp),
        Err(_) => Err((StatusCode::REQUEST_TIMEOUT, "request timed out")),
    }
}
