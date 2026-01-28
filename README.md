# 🦀 pulsed

Lightweight metrics daemon for Skylily Dashboard. Collects system, Docker, network, and service health data.

## Features

- 🖥️ **System Metrics** - CPU, RAM, disk, temps, load average
- 🐳 **Docker** - Container status, logs, restart
- 🌐 **Network** - Interface stats, bandwidth
- 📡 **Tailscale** - Device status, online/offline
- ⬆️ **Services** - HTTP health checks

## Quick Start

```bash
# Build
cargo build --release

# Run
./target/release/pulsed

# Or with logging
RUST_LOG=pulsed=debug ./target/release/pulsed
```

## Installation (macOS)

```bash
# Install as launchd service
chmod +x scripts/install.sh
./scripts/install.sh
```

## Configuration

Create `~/.config/pulsed/config.toml`:

```toml
api_port = 9876
poll_interval_secs = 5
docker_socket = "/var/run/docker.sock"

[[services]]
name = "my-service"
url = "http://localhost:8080"
interval_secs = 30
```

## API

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Health check |
| `/api/v1/system` | GET | System metrics |
| `/api/v1/docker` | GET | Container list |
| `/api/v1/docker/:id/logs` | GET | Container logs |
| `/api/v1/docker/:id/restart` | POST | Restart container |
| `/api/v1/network` | GET | Network stats |
| `/api/v1/tailscale` | GET | Tailscale devices |
| `/api/v1/services` | GET | Service health |

## Example Responses

### System Metrics
```json
{
  "cpu_usage": 34.5,
  "cpu_count": 12,
  "memory_used": 12884901888,
  "memory_total": 34359738368,
  "memory_percent": 37.5,
  "disk_used": 500000000000,
  "disk_total": 2000000000000,
  "disk_percent": 25.0,
  "load_avg": [2.5, 2.1, 1.8],
  "uptime_secs": 86400
}
```

### Docker
```json
{
  "containers": [
    {
      "id": "abc123",
      "name": "uptime-kuma",
      "image": "louislam/uptime-kuma",
      "status": "Up 2 days",
      "state": "running"
    }
  ],
  "running": 8,
  "total": 10
}
```

## Docker Deployment

```bash
docker build -t pulsed .
docker run -d \
  -p 9876:9876 \
  -v /var/run/docker.sock:/var/run/docker.sock \
  --name pulsed \
  pulsed
```

## License

MIT
