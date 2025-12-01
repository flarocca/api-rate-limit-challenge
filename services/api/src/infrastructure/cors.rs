use axum::Router;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

pub trait CorsExtensions {
    fn with_cors(self) -> Self;
}

impl<S> CorsExtensions for Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn with_cors(self) -> Self {
        self.layer(ServiceBuilder::new().layer(CorsLayer::permissive()))
    }
}
