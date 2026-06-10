use axum::{
    body::Body,
    http::{Request, StatusCode},
    router::Router,
    Json,
};
use tower::ServiceExt;
use serde_json::json;
use std::net::SocketAddr;

async fn spawn_server() -> (SocketAddr, Router) {
    let state = api_server::AppState::test().await;
    let app = api_server::create_router(state);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let app_clone = app.clone();
    tokio::spawn(async move {
        axum::serve(listener, app.into_make_service()).await.ok();
    });
    (addr, app_clone)
}

#[tokio::test]
async fn test_health_endpoint() {
    let (addr, app) = spawn_server().await;
    let response = app
        .clone()
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_ingest_signal() {
    let (addr, app) = spawn_server().await;
    let payload = json!({
        "name": "test-signal",
        "description": "Test signal for unit tests",
        "format": "json",
        "sample_rate_hz": 1000.0,
        "channels": ["ch1"],
        "data": [vec![0.0; 100]]
    });
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/signals")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_string(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["id"].is_string());
}

#[tokio::test]
async fn test_list_signals() {
    let (addr, app) = spawn_server().await;
    let response = app
        .clone()
        .oneshot(Request::builder().uri("/api/v1/signals").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_api_versioned() {
    let (addr, app) = spawn_server().await;
    let response = app
        .clone()
        .oneshot(Request::builder().uri("/api/v1/docs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
