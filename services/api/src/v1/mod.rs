use axum::{Router, extract::FromRef};

use crate::AppState;

mod transactions;

pub trait V1RoutesExtensions {
    fn add_v1_routes(self) -> Self;
}

impl<S> V1RoutesExtensions for Router<S>
where
    S: Clone + Send + Sync + 'static,
    AppState: FromRef<S>,
{
    fn add_v1_routes(self) -> Self {
        self.nest("/v1", router::<S>())
    }
}

fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AppState: FromRef<S>,
{
    Router::new().nest("/transactions", transactions::router::<S>())
}
