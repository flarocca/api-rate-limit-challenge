use axum::Json;
use axum::{Router, routing::get};
use serde_json::{Value, json};

pub trait HealthRoutesExtensions {
    fn add_health_routes(self) -> Self;
}

impl<S> HealthRoutesExtensions for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn add_health_routes(self) -> Self {
        self.nest("/health", router::<S>())
    }
}

fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/", get(handler))
}

async fn handler() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "transaction-queue-api"
    }))
}
