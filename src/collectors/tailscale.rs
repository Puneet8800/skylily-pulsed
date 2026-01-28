use crate::types::{TailscaleDevice, TailscaleResponse};
use anyhow::{Context, Result};
use std::process::Command;

pub struct TailscaleCollector;

impl TailscaleCollector {
    pub fn new() -> Self {
        Self
    }

    pub async fn collect(&self) -> Result<TailscaleResponse> {
        // Run tailscale status --json
        let output = Command::new("tailscale")
            .args(["status", "--json"])
            .output()
            .context("Failed to run tailscale command")?;

        if !output.status.success() {
            anyhow::bail!("tailscale status failed: {}", String::from_utf8_lossy(&output.stderr));
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)
            .context("Failed to parse tailscale output")?;

        let mut devices = Vec::new();
        let mut online_count = 0;

        if let Some(peers) = json.get("Peer").and_then(|p| p.as_object()) {
            for (_key, peer) in peers {
                let online = peer.get("Online").and_then(|v| v.as_bool()).unwrap_or(false);
                if online {
                    online_count += 1;
                }

                let device = TailscaleDevice {
                    name: peer.get("HostName")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string(),
                    ip: peer.get("TailscaleIPs")
                        .and_then(|v| v.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    online,
                    os: peer.get("OS").and_then(|v| v.as_str()).map(String::from),
                    last_seen: peer.get("LastSeen").and_then(|v| v.as_str()).map(String::from),
                };
                devices.push(device);
            }
        }

        // Add self
        if let Some(self_node) = json.get("Self") {
            let device = TailscaleDevice {
                name: self_node.get("HostName")
                    .and_then(|v| v.as_str())
                    .unwrap_or("self")
                    .to_string(),
                ip: self_node.get("TailscaleIPs")
                    .and_then(|v| v.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                online: true,
                os: self_node.get("OS").and_then(|v| v.as_str()).map(String::from),
                last_seen: None,
            };
            online_count += 1;
            devices.insert(0, device);
        }

        Ok(TailscaleResponse {
            devices,
            online_count,
        })
    }
}

impl Default for TailscaleCollector {
    fn default() -> Self {
        Self::new()
    }
}
