mod api;
mod collectors;
mod config;
mod types;

use api::routes::{create_router, AppState};
use collectors::{
    docker::DockerCollector, network::NetworkCollector, services::ServicesCollector,
    system::SystemCollector, tailscale::TailscaleCollector,
};
use config::Config;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "pulsed=info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🚀 Starting pulsed v{}", env!("CARGO_PKG_VERSION"));

    // Load config
    let config = Config::load()?;
    tracing::info!("Config loaded: port={}, poll_interval={}s", 
        config.api_port, config.poll_interval_secs);

    // Initialize collectors
    let state = Arc::new(AppState {
        start_time: Instant::now(),
        system: RwLock::new(SystemCollector::new()),
        docker: DockerCollector::with_socket(&config.docker_socket),
        network: RwLock::new(NetworkCollector::new()),
        tailscale: TailscaleCollector::new(),
        services: ServicesCollector::new(config.services.clone()),
    });

    // Check Docker connectivity
    if state.docker.is_connected() {
        tracing::info!("✅ Docker connected");
    } else {
        tracing::warn!("⚠️  Docker not available");
    }

    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = create_router(state)
        .layer(cors)
        .layer(tower_http::trace::TraceLayer::new_for_http());

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.api_port));
    tracing::info!("🌐 Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
