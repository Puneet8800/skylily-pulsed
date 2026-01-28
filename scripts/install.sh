#!/bin/bash
set -e

echo "🦀 Building pulsed..."
cargo build --release

echo "📦 Installing binary..."
sudo cp target/release/pulsed /usr/local/bin/
sudo chmod +x /usr/local/bin/pulsed

echo "📁 Creating directories..."
sudo mkdir -p /usr/local/var/pulsed
sudo mkdir -p /usr/local/var/log

echo "⚙️  Installing config..."
mkdir -p ~/.config/pulsed
if [ ! -f ~/.config/pulsed/config.toml ]; then
    cp config.example.toml ~/.config/pulsed/config.toml
    echo "    Created ~/.config/pulsed/config.toml"
else
    echo "    Config already exists, skipping"
fi

echo "🍎 Installing launchd service..."
cp scripts/com.skylily.pulsed.plist ~/Library/LaunchAgents/

echo "🔄 Loading service..."
launchctl unload ~/Library/LaunchAgents/com.skylily.pulsed.plist 2>/dev/null || true
launchctl load ~/Library/LaunchAgents/com.skylily.pulsed.plist

echo ""
echo "✅ pulsed installed and running!"
echo ""
echo "Check status:"
echo "  curl http://localhost:9876/health"
echo ""
echo "View logs:"
echo "  tail -f /usr/local/var/log/pulsed.log"
echo ""
echo "Stop service:"
echo "  launchctl unload ~/Library/LaunchAgents/com.skylily.pulsed.plist"
