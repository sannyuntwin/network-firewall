# 📚 Network Firewall Documentation

## 📋 Documentation Index

### **📖 Main Documentation**
- **[README.md](./README.md)** - Complete project overview and usage guide
- **[PROJECT_STRUCTURE_CLEAN.md](./PROJECT_STRUCTURE_CLEAN.md)** - Clean project structure and organization
- **[FINAL_STATUS.md](./FINAL_STATUS.md)** - Final project status and achievements

### **🚀 Quick Start**
1. **Installation** - See README.md for setup instructions
2. **Configuration** - Check `configs/` directory for configuration files
3. **Running** - Use `cargo run --release -- --framework axum`
4. **API Access** - Available at `http://localhost:3000/api/*`

### **🌐 Web Framework Options**
- **Axum** (Default) - Modern, performant web framework
- **Actix Web** - High-performance, enterprise-ready
- **Rocket** - Type-safe, developer-friendly

### **📁 Project Structure**
```
network-firewall/
├── 📁 docs/              # Documentation (this folder)
├── 📁 configs/           # Configuration files
├── 📁 src/               # Source code
├── 📁 web-ui/            # React frontend
├── 📁 examples/          # Usage examples
├── 📁 tests/             # Test suite
├── 📄 Cargo.toml         # Dependencies
├── 📄 Dockerfile         # Docker setup
└── 📄 docker-compose.yml # Docker orchestration
```

### **🔥 Features**
- **Stateful Packet Inspection** - Connection tracking
- **Rule-Based Filtering** - Priority-based evaluation
- **Real-time Statistics** - Live monitoring
- **REST API** - Complete management interface
- **React Dashboard** - Modern web interface
- **Multi-Framework Support** - Axum, Actix Web, Rocket

### **📊 API Endpoints**
- `GET /api/stats` - Firewall statistics
- `GET /api/rules` - Firewall rules
- `GET /api/health` - Health check
- `GET /api/connections` - Active connections
- `GET /api/system` - System information

### **🐳 Docker Deployment**
```bash
# Build and run with Docker
docker-compose up --build

# Access the firewall
# API: http://localhost:3000
# Frontend: http://localhost:8080
```

### **🛠️ Development**
```bash
# Development mode
cargo run --release

# Specific framework
cargo run --release -- --framework axum
cargo run --release -- --framework actix
cargo run --release -- --framework rocket

# Build with features
cargo build --release --features axum
cargo build --release --features actix
cargo build --release --features rocket
```

### **📞 Support**
- **Issues**: Check GitHub repository
- **Documentation**: See files in this folder
- **Configuration**: Edit files in `configs/` directory

---

**🔥 Network Firewall - Production-ready security solution**
