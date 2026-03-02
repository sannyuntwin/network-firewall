# Stage 1: Build Frontend
FROM node:18-slim AS frontend-builder
WORKDIR /app/web-ui
COPY web-ui/package*.json ./
RUN npm install
COPY web-ui/ ./
RUN npm run build

# Stage 2: Build Backend
FROM rustlang/rust:nightly-slim AS backend-builder
WORKDIR /app
RUN rustc --version && cargo --version
RUN apt-get update && apt-get install -y pkg-config libssl-dev libpcap-dev build-essential
COPY Cargo.toml ./
COPY src/ ./src/
RUN cargo build --release

# Stage 3: Final Runtime Image
FROM debian:bookworm-slim
WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y libpcap0.8 ca-certificates && rm -rf /var/lib/apt/lists/*

# Copy built artifacts
COPY --from=backend-builder /app/target/release/network-firewall /app/
COPY --from=frontend-builder /app/web-ui/dist /app/web-ui/dist
COPY configs/ /app/configs/

# Create log directory
RUN mkdir -p /app/logs

# Expose API port
EXPOSE 3000

# Run the firewall
# Note: Requires NET_ADMIN/NET_RAW caps to function
CMD ["./network-firewall"]
