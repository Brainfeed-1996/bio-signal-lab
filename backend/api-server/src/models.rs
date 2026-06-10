use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

use crate::signal_core::segmentation::WindowConfig;
use crate::signal_core::event_detection::DetectionConfig;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Signal not found: {0}")]
    NotFound(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("IO error")]
    Io(#[from] std::io::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, detail) = match &self {
            AppError::Validation(_) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", self.to_string()),
            AppError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND", self.to_string()),
            AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", self.to_string()),
            AppError::Io(_) => (StatusCode::INTERNAL_SERVER_ERROR, "IO_ERROR", self.to_string()),
        };
        let body = Json(serde_json::json!({
            "error": { "code": error_code, "detail": detail }
        }));
        (status, body).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalIngestRequest {
    pub name: String,
    pub description: Option<String>,
    pub format: String,
    pub sample_rate_hz: Option<f64>,
    pub channels: Vec<String>,
    pub data: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub format: String,
    pub sample_rate_hz: Option<f64>,
    pub num_channels: usize,
    pub num_samples: usize,
    pub duration_sec: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineRequest {
    pub signal_id: String,
    pub steps: Vec<PipelineStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PipelineStep {
    Filter { config: FilterStepConfig },
    Preprocess { config: PreprocessStepConfig },
    Segment { config: WindowConfig },
    Features { config: FeatureStepConfig },
    Detect { config: DetectionConfig },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterStepConfig {
    pub filter_type: String,
    pub cutoff_low_hz: f64,
    pub cutoff_high_hz: Option<f64>,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreprocessStepConfig {
    pub normalize: Option<String>,
    pub resample: Option<f64>,
    pub notch_hz: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureStepConfig {
    pub compute_time: bool,
    pub compute_freq: bool,
    pub compute_entropy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisJob {
    pub id: String,
    pub pipeline: PipelineRequest,
    pub status: JobStatus,
    pub progress: f64,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureResult {
    pub signal_id: String,
    pub channel: usize,
    pub channel_name: String,
    pub features: HashMap<String, serde_json::Value>,
    pub window: Option<WindowSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSummary {
    pub start_sample: usize,
    pub end_sample: usize,
    pub start_time_sec: f64,
    pub end_time_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub channel: usize,
    pub detections: Vec<serde_json::Value>,
}
