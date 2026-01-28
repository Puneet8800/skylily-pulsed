use crate::types::{Container, DockerResponse, LogsResponse};
use anyhow::{Context, Result};
use bollard::container::{ListContainersOptions, LogsOptions, RestartContainerOptions};
use bollard::Docker;
use futures::StreamExt;
use std::collections::HashMap;

pub struct DockerCollector {
    client: Option<Docker>,
}

impl DockerCollector {
    pub fn new() -> Self {
        let client = Docker::connect_with_socket_defaults()
            .map_err(|e| {
                tracing::warn!("Failed to connect to Docker: {}", e);
                e
            })
            .ok();

        Self { client }
    }

    pub fn with_socket(socket_path: &str) -> Self {
        let client = Docker::connect_with_unix(socket_path, 120, bollard::API_DEFAULT_VERSION)
            .map_err(|e| {
                tracing::warn!("Failed to connect to Docker at {}: {}", socket_path, e);
                e
            })
            .ok();

        Self { client }
    }

    pub async fn collect(&self) -> Result<DockerResponse> {
        let client = self
            .client
            .as_ref()
            .context("Docker not connected")?;

        let mut filters = HashMap::new();
        filters.insert("status", vec!["running", "exited", "paused", "restarting"]);

        let options = ListContainersOptions {
            all: true,
            filters,
            ..Default::default()
        };

        let containers_list = client
            .list_containers(Some(options))
            .await
            .context("Failed to list containers")?;

        let mut containers = Vec::new();
        let mut running_count = 0;

        for c in containers_list {
            let name = c
                .names
                .and_then(|n| n.first().cloned())
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();

            let state = c.state.unwrap_or_default();
            if state == "running" {
                running_count += 1;
            }

            let ports: Option<Vec<String>> = c.ports.map(|ports| {
                ports
                    .iter()
                    .filter_map(|p| {
                        p.public_port.map(|pub_port| {
                            format!(
                                "{}:{}",
                                pub_port,
                                p.private_port
                            )
                        })
                    })
                    .collect()
            });

            containers.push(Container {
                id: c.id.unwrap_or_default(),
                name,
                image: c.image.unwrap_or_default(),
                status: c.status.unwrap_or_default(),
                state,
                created: c.created.unwrap_or(0),
                ports,
                cpu_percent: None,  // Would need stats API call
                memory_usage: None,
                memory_limit: None,
            });
        }

        let total = containers.len();

        Ok(DockerResponse {
            containers,
            running: running_count,
            total,
        })
    }

    pub async fn get_logs(&self, container_id: &str, lines: usize) -> Result<LogsResponse> {
        let client = self
            .client
            .as_ref()
            .context("Docker not connected")?;

        let options = LogsOptions::<String> {
            stdout: true,
            stderr: true,
            tail: lines.to_string(),
            ..Default::default()
        };

        let mut stream = client.logs(container_id, Some(options));
        let mut log_lines = Vec::new();

        while let Some(result) = stream.next().await {
            match result {
                Ok(output) => {
                    log_lines.push(output.to_string().trim().to_string());
                }
                Err(e) => {
                    tracing::warn!("Error reading logs: {}", e);
                    break;
                }
            }
        }

        Ok(LogsResponse {
            container: container_id.to_string(),
            lines: log_lines,
        })
    }

    pub async fn restart_container(&self, container_id: &str) -> Result<()> {
        let client = self
            .client
            .as_ref()
            .context("Docker not connected")?;

        let options = RestartContainerOptions { t: 10 };

        client
            .restart_container(container_id, Some(options))
            .await
            .context("Failed to restart container")?;

        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }
}

impl Default for DockerCollector {
    fn default() -> Self {
        Self::new()
    }
}
