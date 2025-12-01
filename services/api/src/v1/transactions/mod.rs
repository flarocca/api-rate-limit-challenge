use crate::AppState;
use axum::{Router, extract::FromRef, routing::post};

mod submit;

pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AppState: FromRef<S>,
{
    Router::new().route("/submit", post(submit::handler::<S>))
}
