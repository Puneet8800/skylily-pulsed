use crate::collectors::{docker::DockerCollector, system::SystemCollector, network::NetworkCollector, tailscale::TailscaleCollector, services::ServicesCollector};
use crate::types::{ErrorResponse, HealthResponse};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;

pub struct AppState {
    pub start_time: Instant,
    pub system: RwLock<SystemCollector>,
    pub docker: DockerCollector,
    pub network: RwLock<NetworkCollector>,
    pub tailscale: TailscaleCollector,
    pub services: ServicesCollector,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/system", get(system_metrics))
        .route("/api/v1/docker", get(docker_list))
        .route("/api/v1/docker/:id/logs", get(docker_logs))
        .route("/api/v1/docker/:id/restart", post(docker_restart))
        .route("/api/v1/network", get(network_stats))
        .route("/api/v1/tailscale", get(tailscale_status))
        .route("/api/v1/services", get(services_status))
        .with_state(state)
}

// Health check
async fn health(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let uptime = state.start_time.elapsed().as_secs();
    
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: uptime,
    })
}

// System metrics
async fn system_metrics(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let mut collector = state.system.write().await;
    let metrics = collector.collect();
    Json(metrics)
}

// Docker containers list
async fn docker_list(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.docker.collect().await {
        Ok(response) => (StatusCode::OK, Json(serde_json::to_value(response).unwrap())),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::to_value(ErrorResponse {
                error: "docker_unavailable".to_string(),
                message: e.to_string(),
            }).unwrap()),
        ),
    }
}

#[derive(Deserialize)]
pub struct LogsQuery {
    #[serde(default = "default_lines")]
    lines: usize,
}

fn default_lines() -> usize {
    100
}

// Docker container logs
async fn docker_logs(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<LogsQuery>,
) -> impl IntoResponse {
    match state.docker.get_logs(&id, query.lines).await {
        Ok(response) => (StatusCode::OK, Json(serde_json::to_value(response).unwrap())),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::to_value(ErrorResponse {
                error: "logs_failed".to_string(),
                message: e.to_string(),
            }).unwrap()),
        ),
    }
}

// Docker container restart
async fn docker_restart(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.docker.restart_container(&id).await {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "restarted", "container": id })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": "restart_failed", "message": e.to_string() })),
        ),
    }
}

// Network stats
async fn network_stats(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let mut collector = state.network.write().await;
    let response = collector.collect();
    Json(response)
}

// Tailscale status
async fn tailscale_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.tailscale.collect().await {
        Ok(response) => (StatusCode::OK, Json(serde_json::to_value(response).unwrap())),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::to_value(ErrorResponse {
                error: "tailscale_unavailable".to_string(),
                message: e.to_string(),
            }).unwrap()),
        ),
    }
}

// Services health status
async fn services_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let response = state.services.check_all().await;
    Json(response)
}
