# 🔥 Network Firewall

A high-performance, production-ready network firewall implemented in Rust with comprehensive security features, real-time monitoring, and modern web interface.

## 🚀 Features

### **Core Firewall Engine**
- **Stateful Packet Inspection** - Track connections and state
- **Rule-Based Filtering** - Flexible rule engine with priority system
- **Multi-Protocol Support** - TCP, UDP, ICMP packet processing
- **High Performance** - Zero-copy packet processing where possible
- **Real-time Statistics** - Live monitoring and metrics

### **Advanced Rule System**
- **Flexible Conditions** - IP, port, protocol, state-based rules
- **Priority Evaluation** - Ordered rule processing
- **Dynamic Reloading** - Hot-reload rules without restart
- **Rule Validation** - Comprehensive rule syntax checking
- **Multiple Formats** - JSON and TOML rule files

### **Stateful Connection Tracking**
- **Connection Table** - Efficient connection state management
- **Timeout Handling** - Automatic connection cleanup
- **Bandwidth Monitoring** - Per-connection usage tracking
- **Connection Analytics** - Top talkers and usage patterns

### **Network Interface Management**
- **Auto-Discovery** - Automatic interface detection
- **Multi-Interface Support** - Monitor multiple interfaces
- **Interface Statistics** - Real-time interface metrics
- **Capture Capabilities** - Raw packet capture support

### **REST API Server**
- **Comprehensive Endpoints** - Full firewall management via API
- **Real-time Updates** - Live statistics and connection data
- **CORS Support** - Cross-origin web interface compatibility
- **JSON Responses** - Structured API responses with error handling

### **Modern Web Interface**
- **React Dashboard** - Modern, responsive web UI
- **Real-time Updates** - WebSocket-based live updates
- **Interactive Management** - Rule management via web interface
- **Mobile Responsive** - Works on all device sizes

### **Enterprise Logging**
- **Structured Logging** - JSON-formatted logs with metadata
- **Multiple Levels** - Trace, Debug, Info, Warn, Error
- **File Rotation** - Automatic log file management
- **Log Search** - Query and filter log entries

## 📁 Project Structure

```
rust-firewall/
├── 📁 configs/              # Configuration files
│   ├── firewall.toml        # Main firewall configuration
│   └── rules.json          # Firewall rules definition
├── 📁 src/                  # Source code
│   ├── main.rs             # CLI entry point
│   ├── 📁 core/           # Firewall engine
│   │   ├── engine.rs       # Core firewall logic
│   │   ├── packet.rs       # Packet structures & parsing
│   │   ├── parser.rs       # Raw packet parsing
│   │   └── action.rs       # Action handling
│   ├── 📁 rules/          # Rule system
│   │   ├── rule.rs         # Rule definitions
│   │   ├── matcher.rs      # Rule evaluation engine
│   │   └── loader.rs       # Rule loading/saving
│   ├── 📁 state/          # Stateful inspection
│   │   ├── connection.rs   # Connection tracking
│   │   └── table.rs        # State table management
│   ├── 📁 network/        # Network handling
│   │   ├── interface.rs    # Interface management
│   │   └── capture.rs      # Packet capture
│   ├── 📁 api/            # REST API server
│   │   ├── routes.rs       # API routing
│   │   └── handlers.rs     # Request handlers
│   ├── 📁 logging/        # Logging system
│   │   └── logger.rs       # Structured logging
│   ├── 📁 utils/          # Utilities
│   │   └── helpers.rs      # Helper functions
│   └── errors.rs           # Error types
├── 📁 tests/               # Test suite
└── 📁 web-ui/              # React frontend
```

## 🛠️ Installation

### **From Source**
```bash
git clone https://github.com/network-firewall/network-firewall.git
cd network-firewall
cargo build --release
```

### **System Requirements**
- **Rust 1.70+** - Latest stable Rust toolchain
- **Linux/macOS/Windows** - Cross-platform support
- **Root/Admin Privileges** - Required for packet capture
- **Network Interface** - At least one available network interface

## ⚙️ Configuration

### **Firewall Configuration** (`configs/firewall.toml`)
```toml
[firewall]
interface = "eth0"
logging = true
log_level = "info"
log_file = "logs/firewall.log"

[api]
enabled = true
port = 3000
bind_address = "0.0.0.0"
cors_enabled = true

[state]
stateful = true
connection_timeout = 300
max_connections = 10000

[rules]
default_action = "deny"
rules_file = "configs/rules.json"
auto_reload = true

[performance]
worker_threads = 4
buffer_size = 65536
zero_copy = true
```

### **Rules Configuration** (`configs/rules.json`)
```json
{
  "rules": [
    {
      "id": "block_malicious_ips",
      "name": "Block Malicious IPs",
      "action": "deny",
      "enabled": true,
      "priority": 10,
      "conditions": {
        "source_ip": ["192.168.1.100", "10.0.0.50"]
      }
    },
    {
      "id": "allow_ssh",
      "name": "Allow SSH",
      "action": "allow",
      "enabled": true,
      "priority": 20,
      "conditions": {
        "destination_port": 22,
        "protocol": "tcp"
      }
    }
  ]
}
```

## 🚀 Usage

### **Command Line Interface**
```bash
# Basic usage with default config
sudo cargo run --bin network-firewall

# Custom configuration
sudo cargo run --bin network-firewall --config /path/to/config.toml

# Specify interface
sudo cargo run --bin network-firewall --interface eth1

# Set log level
sudo cargo run --bin network-firewall --log-level debug

# Run in daemon mode
sudo cargo run --bin network-firewall --daemon
```

### **API Endpoints**
```bash
# Get firewall statistics
curl http://localhost:3000/api/stats

# Get all rules
curl http://localhost:3000/api/rules

# Add new rule
curl -X POST http://localhost:3000/api/rules \
  -H "Content-Type: application/json" \
  -d '{
    "id": "new_rule",
    "name": "Allow HTTPS",
    "action": "allow",
    "enabled": true,
    "priority": 30,
    "conditions": {
      "destination_port": 443,
      "protocol": "tcp"
    }
  }'

# Get active connections
curl http://localhost:3000/api/connections

# Get system information
curl http://localhost:3000/api/system

# Health check
curl http://localhost:3000/api/health
```

### **Web Interface**
Access the modern web dashboard at:
- No unsafe code in packet processing
- Privilege separation recommended for production
- Web dashboard with CORS protection
- Input validation for all API endpoints

## Examples

### Block Specific Port
```json
{
  "name": "Block Port 4444",
  "action": "Block",
  "enabled": true,
  "priority": 10,
  "dest_port": 4444,
  "protocol": "TCP"
}
```

### Allow Only HTTP/HTTPS
```json
{
  "name": "Allow HTTP",
  "action": "Allow",
  "enabled": true,
  "priority": 10,
  "dest_port": 80,
  "protocol": "TCP"
},
{
  "name": "Allow HTTPS",
  "action": "Allow", 
  "enabled": true,
  "priority": 10,
  "dest_port": 443,
  "protocol": "TCP"
},
{
  "name": "Block everything else",
  "action": "Block",
  "enabled": true,
  "priority": 100
}
```

## Development

### Running Tests
```bash
cargo test
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

### Web Development
The web dashboard is built with vanilla HTML, CSS, and JavaScript. To modify:

1. Edit `static/dashboard.html` for UI changes
2. Modify `src/web.rs` for API changes
3. Restart the server to see changes

## License

This project is licensed under the MIT License.
