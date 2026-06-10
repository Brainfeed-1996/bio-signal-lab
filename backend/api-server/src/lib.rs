use std::sync::Arc;
use axum::{
    Router, Extension,
    routing::{get, post},
};
use tokio::sync::RwLock;
use tracing::info;

mod routes;
mod models;
mod signal_processor;

use routes::create_router;
use models::AppState;

pub fn init(state: Arc<AppState>) -> Router {
    create_router(state)
}
