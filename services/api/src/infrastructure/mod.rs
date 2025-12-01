mod cors;
mod server_utils;
mod tracing;

use dotenvy::dotenv;

pub use crate::infrastructure::cors::*;
pub use crate::infrastructure::server_utils::*;
pub use crate::infrastructure::tracing::*;

pub async fn init_infrastructure() {
    dotenv().ok();
    init_tracing();
}
