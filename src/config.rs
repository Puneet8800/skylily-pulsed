use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_port")]
    pub api_port: u16,

    #[serde(default = "default_poll_interval")]
    pub poll_interval_secs: u64,

    #[serde(default = "default_docker_socket")]
    pub docker_socket: String,

    #[serde(default)]
    pub services: Vec<ServiceConfig>,

    #[serde(default)]
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServiceConfig {
    pub name: String,
    pub url: String,
    #[serde(default = "default_check_interval")]
    pub interval_secs: u64,
}

fn default_port() -> u16 {
    9876
}

fn default_poll_interval() -> u64 {
    5
}

fn default_docker_socket() -> String {
    "/var/run/docker.sock".to_string()
}

fn default_check_interval() -> u64 {
    30
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_port: default_port(),
            poll_interval_secs: default_poll_interval(),
            docker_socket: default_docker_socket(),
            services: vec![],
            cors_origins: vec!["http://localhost:3000".to_string(), "http://localhost:4500".to_string()],
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_paths = vec![
            PathBuf::from("./pulsed.toml"),
            PathBuf::from("./config.toml"),
            dirs::config_dir()
                .map(|p| p.join("pulsed/config.toml"))
                .unwrap_or_default(),
            PathBuf::from("/etc/pulsed/config.toml"),
        ];

        for path in config_paths {
            if path.exists() {
                let content = std::fs::read_to_string(&path)
                    .with_context(|| format!("Failed to read config from {:?}", path))?;
                
                let config: Config = toml::from_str(&content)
                    .with_context(|| format!("Failed to parse config from {:?}", path))?;
                
                tracing::info!("Loaded config from {:?}", path);
                return Ok(config);
            }
        }

        tracing::info!("No config file found, using defaults");
        Ok(Config::default())
    }
}

// Add dirs crate for config directory
mod dirs {
    use std::path::PathBuf;
    
    pub fn config_dir() -> Option<PathBuf> {
        std::env::var("HOME")
            .ok()
            .map(|home| PathBuf::from(home).join(".config"))
    }
}
