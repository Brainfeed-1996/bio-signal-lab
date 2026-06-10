use axum::{
    extract::{Path, Query, State, WebSocketUpgrade, ws::WebSocket},
    response::IntoResponse,
    Json, http::StatusCode,
};
use axum::extract::ws::Message;
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::models::*;
use crate::signal_processor::PipelineEngine;

#[derive(Deserialize)]
pub struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub format: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub redis_client: redis::Client,
    pub pipeline_engine: std::sync::Arc<PipelineEngine>,
    pub signals: Arc<RwLock<HashMap<String, StoredSignal>>>,
}

#[derive(Clone)]
pub struct StoredSignal {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub format: String,
    pub sample_rate_hz: Option<f64>,
    pub channels: Vec<String>,
    pub data: Vec<Vec<f64>>,
    pub created_at: String,
}

pub async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "bio-signal-lab-api",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

pub async fn list_signals(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListQuery>,
) -> impl IntoResponse {
    let signals = state.signals.read().await;
    let limit = params.limit.unwrap_or(50).min(1000);
    let offset = params.offset.unwrap_or(0);
    let mut out: Vec<_> = signals.values().cloned().collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let paged = out.into_iter().skip(offset as usize).take(limit as usize);
    Json(serde_json::json!({
        "signals": paged.collect::<Vec<_>>(),
        "total": signals.len()
    }))
}

pub async fn ingest_signal(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SignalIngestRequest>,
) -> impl IntoResponse {
    let signal_id = Uuid::new_v4().to_string();
    let num_samples = req.data.first().map(|c| c.len()).unwrap_or(0);
    let sample_rate = req.sample_rate_hz.unwrap_or(1000.0);
    let duration_sec = num_samples as f64 / sample_rate;

    let stored = StoredSignal {
        id: signal_id.clone(),
        name: req.name,
        description: req.description,
        format: req.format.clone(),
        sample_rate_hz: req.sample_rate_hz,
        channels: req.channels.clone(),
        data: req.data.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    state.signals.write().await.insert(signal_id.clone(), stored);

    info!("Ingested signal {} with {} channels and {} samples", signal_id, req.channels.len(), num_samples);

    (StatusCode::CREATED, Json(SignalResponse {
        id: signal_id,
        name: req.name,
        description: req.description,
        format: req.format,
        sample_rate_hz: req.sample_rate_hz,
        num_channels: req.channels.len(),
        num_samples,
        duration_sec,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn get_signal(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let signals = state.signals.read().await;
    match signals.get(&id) {
        Some(s) => {
            let response = SignalResponse {
                id: s.id.clone(),
                name: s.name.clone(),
                description: s.description.clone(),
                format: s.format.clone(),
                sample_rate_hz: s.sample_rate_hz,
                num_channels: s.channels.len(),
                num_samples: s.data.first().map(|c| c.len()).unwrap_or(0),
                duration_sec: s.data.first().map(|c| c.len() as f64 / s.sample_rate_hz.unwrap_or(1000.0)).unwrap_or(0.0),
                created_at: s.created_at.clone(),
            };
            Json(response)
        }
        None => {
            warn!("Signal not found: {}", id);
            (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Signal not found"})))
        }
    }
}

pub async fn get_features(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let signals = state.signals.read().await;
    match signals.get(&id) {
        Some(s) => {
            let mut all_features = Vec::new();
            for (ch_idx, ch_data) in s.data.iter().enumerate() {
                let features = signal_core::features::FeatureSet::new(
                    id.clone(),
                    0,
                    ch_data.len(),
                    s.sample_rate_hz.unwrap_or(1000.0),
                    ch_data,
                );
                let mut feature_map = HashMap::new();
                feature_map.insert("mean".to_string(), serde_json::json!(features.time.mean));
                feature_map.insert("std".to_string(), serde_json::json!(features.time.std));
                feature_map.insert("min".to_string(), serde_json::json!(features.time.min));
                feature_map.insert("max".to_string(), serde_json::json!(features.time.max));
                feature_map.insert("rms".to_string(), serde_json::json!(features.time.rms));
                feature_map.insert("zcr".to_string(), serde_json::json!(features.time.zcr));
                feature_map.insert("entropy".to_string(), serde_json::json!(features.time.entropy));
                feature_map.insert("kurtosis".to_string(), serde_json::json!(features.time.kurtosis));
                feature_map.insert("skewness".to_string(), serde_json::json!(features.time.skewness));
                feature_map.insert("spectral_centroid".to_string(), serde_json::json!(features.freq.spectral_centroid));
                feature_map.insert("spectral_bandwidth".to_string(), serde_json::json!(features.freq.spectral_bandwidth));
                feature_map.insert("dominant_freq".to_string(), serde_json::json!(features.freq.dominant_freq));
                feature_map.insert("power_bands".to_string(), serde_json::json!(features.freq.power_bands));
                all_features.push(FeatureResult {
                    signal_id: id.clone(),
                    channel: ch_idx,
                    channel_name: if ch_idx < s.channels.len() { s.channels[ch_idx].clone() } else { format!("ch{}", ch_idx + 1) },
                    features: feature_map,
                    window: None,
                });
            }
            Json(serde_json::json!({"signal_id": id, "features": all_features}))
        }
        None => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Signal not found"}))),
    }
}

pub async fn run_pipeline(State(state): State<Arc<AppState>>, Json(req): Json<PipelineRequest>) -> impl IntoResponse {
    let signals = state.signals.read().await;
    let signal = match signals.get(&req.signal_id) {
        Some(s) => s,
        None => return (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Signal not found"}))),
    };
    drop(signals);

    let job = state.pipeline_engine.submit_job(req.clone()).await;
    let state_clone = state.clone();
    let job_id = job.id.clone();

    tokio::spawn(async move {
        let mut data = signal.data.clone();
        let sr = signal.sample_rate_hz.unwrap_or(1000.0);
        if let Err(e) = state_clone.pipeline_engine.run_job(&job_id, &mut data, sr).await {
            error!("Pipeline job {} failed: {}", job_id, e);
        }
    });

    info!("Submitted pipeline job {} for signal {}", job_id, req.signal_id);
    (StatusCode::ACCEPTED, Json(serde_json::json!({"job_id": job_id, "status": "pending"})))
}

pub async fn docs() -> impl IntoResponse {
    Json(serde_json::json!({
        "openapi": "3.0.0",
        "info": {"title": "Bio Signal Lab API", "version": "0.1.0"},
        "paths": {
            "/health": {"get": {"summary": "Health check"}},
            "/api/v1/signals": {"post": {"summary": "Ingest signal"}, "get": {"summary": "List signals"}},
            "/api/v1/signals/{id}": {"get": {"summary": "Get signal"}},
            "/api/v1/features/{id}": {"get": {"summary": "Get features"}},
            "/api/v1/pipeline/run": {"post": {"summary": "Run pipeline"}},
        }
    }))
}

pub async fn get_analysis_status(
    State(state): State<Arc<AppState>>,
    Path((signal_id, job_id)): Path<(String, String)>,
) -> impl IntoResponse {
    let jobs = state.pipeline_engine.jobs.read().await;
    if let Some(job) = jobs.get(&job_id) {
        Json(serde_json::json!({
            "job_id": job.id,
            "status": job.status,
            "progress": job.progress,
            "result": job.result,
            "error": job.error,
            "updated_at": job.updated_at
        }))
    } else {
        (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Job not found"})))
    }
}

pub async fn delete_signal(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let existed = state.signals.write().await.remove(&id).is_some();
    if existed {
        info!("Deleted signal {}", id);
        (StatusCode::NO_CONTENT, Json(serde_json::json!({"message": "Deleted"})))
    } else {
        (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Signal not found"})))
    }
}

pub async fn export_features(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match get_features(State(state.clone()), Path(id)).await.into_response() {
        response => {
            let (parts, body) = response.into_parts();
            (parts, axum::body::Body::from(format!("export: {}", std::str::from_utf8(body.to_bytes().await.unwrap().as_ref()).unwrap_or(""))))
        }
    }
}

pub async fn docs() -> impl IntoResponse {
    Json(serde_json::json!({
        "openapi": "3.0.0",
        "info": {"title": "Bio Signal Lab API", "version": "0.1.0"},
        "paths": {
            "/health": {"get": {"summary": "Health check"}},
            "/api/v1/signals": {"post": {"summary": "Ingest signal"}, "get": {"summary": "List signals"}},
            "/api/v1/signals/{id}": {"get": {"summary": "Get signal"}},
            "/api/v1/signals/{id}/features": {"get": {"summary": "Get features"}},
            "/api/v1/signals/{id}/analyze": {"post": {"summary": "Run pipeline"}},
        }
    }))
}

pub async fn stream_signal_ws(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state, id))
}

async fn handle_ws(socket: WebSocket, state: Arc<AppState>, signal_id: String) {
    let (mut sender, mut receiver) = socket.split();
    let signals = state.signals.read().await;
    let signal = signals.get(&signal_id).cloned();
    drop(signals);

    if let Some(sig) = signal {
        if let Some(first_chunk) = sig.data.first() {
            let chunk_size = 256;
            for (i, chunk) in first_chunk.chunks(chunk_size).enumerate() {
                let payload = serde_json::json!({
                    "signal_id": signal_id,
                    "sequence": i,
                    "data": chunk,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                });
                if sender.send(Message::Text(serde_json::to_string(&payload).unwrap())).await.is_err() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
    } else {
        let _ = sender.send(Message::Text(r#"{"error":"Signal not found"}"#.to_string())).await;
    }
}
