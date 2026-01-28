use crate::config::ServiceConfig;
use crate::types::{ServiceCheck, ServicesResponse};
use chrono::Utc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

pub struct ServicesCollector {
    services: Vec<ServiceConfig>,
    last_results: Arc<RwLock<Vec<ServiceCheck>>>,
}

impl ServicesCollector {
    pub fn new(services: Vec<ServiceConfig>) -> Self {
        Self {
            services,
            last_results: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn check_all(&self) -> ServicesResponse {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_default();

        let mut results = Vec::new();
        let mut healthy = 0;

        for service in &self.services {
            let start = Instant::now();
            
            let (status, latency_ms) = match client.get(&service.url).send().await {
                Ok(response) => {
                    let latency = start.elapsed().as_millis() as u64;
                    if response.status().is_success() {
                        healthy += 1;
                        ("healthy".to_string(), Some(latency))
                    } else {
                        (format!("error:{}", response.status().as_u16()), Some(latency))
                    }
                }
                Err(e) => {
                    let error_type = if e.is_timeout() {
                        "timeout"
                    } else if e.is_connect() {
                        "connection_refused"
                    } else {
                        "error"
                    };
                    (error_type.to_string(), None)
                }
            };

            results.push(ServiceCheck {
                name: service.name.clone(),
                url: service.url.clone(),
                status,
                latency_ms,
                last_check: Utc::now().to_rfc3339(),
            });
        }

        let total = results.len();

        // Cache results
        {
            let mut cached = self.last_results.write().await;
            *cached = results.clone();
        }

        ServicesResponse {
            services: results,
            healthy,
            total,
        }
    }

    pub async fn get_cached(&self) -> ServicesResponse {
        let cached = self.last_results.read().await;
        let healthy = cached.iter().filter(|s| s.status == "healthy").count();
        ServicesResponse {
            services: cached.clone(),
            healthy,
            total: cached.len(),
        }
    }
}
