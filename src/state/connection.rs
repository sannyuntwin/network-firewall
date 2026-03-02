use std::net::IpAddr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConnectionState {
    New,
    Established,
    Closing,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub source_ip: IpAddr,
    pub source_port: u16,
    pub dest_ip: IpAddr,
    pub dest_port: u16,
    pub protocol: String,
    pub state: ConnectionState,
    pub created_at: u64,
    pub last_seen: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
}

impl Connection {
    pub fn new(
        source_ip: IpAddr,
        source_port: u16,
        dest_ip: IpAddr,
        dest_port: u16,
        protocol: String,
    ) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            id: Self::generate_connection_id(&source_ip, source_port, &dest_ip, dest_port, &protocol),
            source_ip,
            source_port,
            dest_ip,
            dest_port,
            protocol,
            state: ConnectionState::New,
            created_at: now,
            last_seen: now,
            bytes_sent: 0,
            bytes_received: 0,
            packets_sent: 0,
            packets_received: 0,
        }
    }

    pub fn generate_connection_id(
        source_ip: &IpAddr,
        source_port: u16,
        dest_ip: &IpAddr,
        dest_port: u16,
        protocol: &str,
    ) -> String {
        format!("{}:{}->{}:{}:{}", source_ip, source_port, dest_ip, dest_port, protocol)
    }

    pub fn update_activity(&mut self) {
        self.last_seen = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    pub fn is_expired(&self, timeout_seconds: u64) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        now.saturating_sub(self.last_seen) > timeout_seconds
    }

    pub fn set_state(&mut self, state: ConnectionState) {
        self.state = state;
        self.update_activity();
    }

    pub fn add_packet_sent(&mut self, bytes: u64) {
        self.packets_sent += 1;
        self.bytes_sent += bytes;
        self.update_activity();
    }

    pub fn add_packet_received(&mut self, bytes: u64) {
        self.packets_received += 1;
        self.bytes_received += bytes;
        self.update_activity();
    }

    pub fn get_duration(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        now.saturating_sub(self.created_at)
    }

    pub fn is_established(&self) -> bool {
        matches!(self.state, ConnectionState::Established)
    }

    pub fn is_closed(&self) -> bool {
        matches!(self.state, ConnectionState::Closed)
    }

    pub fn get_total_bytes(&self) -> u64 {
        self.bytes_sent + self.bytes_received
    }

    pub fn get_total_packets(&self) -> u64 {
        self.packets_sent + self.packets_received
    }

    pub fn get_bandwidth_usage(&self) -> (f64, f64) {
        let duration = self.get_duration() as f64;
        if duration == 0.0 {
            return (0.0, 0.0);
        }

        let upload_bps = (self.bytes_sent as f64) / duration;
        let download_bps = (self.bytes_received as f64) / duration;

        (upload_bps, download_bps)
    }

    pub fn to_summary(&self) -> ConnectionSummary {
        let (upload_bps, download_bps) = self.get_bandwidth_usage();
        
        ConnectionSummary {
            id: self.id.clone(),
            source_ip: self.source_ip.to_string(),
            source_port: self.source_port,
            dest_ip: self.dest_ip.to_string(),
            dest_port: self.dest_port,
            protocol: self.protocol.clone(),
            state: self.state.clone(),
            duration: self.get_duration(),
            bytes_sent: self.bytes_sent,
            bytes_received: self.bytes_received,
            packets_sent: self.packets_sent,
            packets_received: self.packets_received,
            upload_bps,
            download_bps,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSummary {
    pub id: String,
    pub source_ip: String,
    pub source_port: u16,
    pub dest_ip: String,
    pub dest_port: u16,
    pub protocol: String,
    pub state: ConnectionState,
    pub duration: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub upload_bps: f64,
    pub download_bps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStats {
    pub total_connections: u64,
    pub active_connections: u64,
    pub established_connections: u64,
    pub new_connections: u64,
    pub closed_connections: u64,
    pub total_bytes_transferred: u64,
    pub total_packets_transferred: u64,
}

impl Default for ConnectionStats {
    fn default() -> Self {
        Self {
            total_connections: 0,
            active_connections: 0,
            established_connections: 0,
            new_connections: 0,
            closed_connections: 0,
            total_bytes_transferred: 0,
            total_packets_transferred: 0,
        }
    }
}

impl ConnectionStats {
    pub fn update_from_connection(&mut self, connection: &Connection) {
        self.total_connections += 1;
        self.total_bytes_transferred += connection.get_total_bytes();
        self.total_packets_transferred += connection.get_total_packets();

        match connection.state {
            ConnectionState::New => self.new_connections += 1,
            ConnectionState::Established => self.established_connections += 1,
            ConnectionState::Closed => self.closed_connections += 1,
            ConnectionState::Closing => {}
        }
    }

    pub fn calculate_active_connections(&mut self, connections: &[Connection]) {
        self.active_connections = connections.iter()
            .filter(|c| !matches!(c.state, ConnectionState::Closed))
            .count() as u64;
    }
}
