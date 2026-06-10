use axum::{
    Router, Extension, Json,
    routing::{get, post},
};
use std::sync::Arc;
use crate::models::AppState;
use crate::routes::{health, ingest_signal, list_signals, get_signal, delete_signal, get_features, run_pipeline};

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/signals", post(ingest_signal).get(list_signals))
        .route("/api/v1/signals/:id", get(get_signal).delete(delete_signal))
        .route("/api/v1/features/:id", get(get_features))
        .route("/api/v1/pipeline/run", post(run_pipeline))
        .layer(Extension(state))
}
