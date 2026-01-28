use serde::{Deserialize, Serialize};

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_secs: u64,
}

/// System metrics
#[derive(Debug, Serialize, Clone)]
pub struct SystemMetrics {
    pub cpu_usage: f32,
    pub cpu_count: usize,
    pub memory_used: u64,
    pub memory_total: u64,
    pub memory_percent: f32,
    pub disk_used: u64,
    pub disk_total: u64,
    pub disk_percent: f32,
    pub load_avg: [f64; 3],
    pub uptime_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperatures: Option<Vec<Temperature>>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Temperature {
    pub label: String,
    pub celsius: f32,
}

/// Docker container info
#[derive(Debug, Serialize, Clone)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub created: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_usage: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_limit: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct DockerResponse {
    pub containers: Vec<Container>,
    pub running: usize,
    pub total: usize,
}

/// Container logs
#[derive(Debug, Serialize)]
pub struct LogsResponse {
    pub container: String,
    pub lines: Vec<String>,
}

/// Network interface
#[derive(Debug, Serialize, Clone)]
pub struct NetworkInterface {
    pub name: String,
    pub ip: Option<String>,
    pub mac: Option<String>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct NetworkResponse {
    pub interfaces: Vec<NetworkInterface>,
}

/// Tailscale device
#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct TailscaleDevice {
    pub name: String,
    pub ip: String,
    pub online: bool,
    pub os: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TailscaleResponse {
    pub devices: Vec<TailscaleDevice>,
    pub online_count: usize,
}

/// Service health check
#[derive(Debug, Serialize, Clone)]
pub struct ServiceCheck {
    pub name: String,
    pub url: String,
    pub status: String,
    pub latency_ms: Option<u64>,
    pub last_check: String,
}

#[derive(Debug, Serialize)]
pub struct ServicesResponse {
    pub services: Vec<ServiceCheck>,
    pub healthy: usize,
    pub total: usize,
}

/// API error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}
