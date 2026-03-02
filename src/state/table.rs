use crate::state::connection::{Connection, ConnectionState, ConnectionStats};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::Duration;

pub struct StateTable {
    connections: Arc<RwLock<HashMap<String, Connection>>>,
    max_connections: usize,
    connection_timeout: u64,
    cleanup_interval: Duration,
}

impl StateTable {
    pub fn new(max_connections: usize, connection_timeout: u64) -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
            max_connections,
            connection_timeout,
            cleanup_interval: Duration::from_secs(30),
        }
    }

    pub async fn initialize(&self) -> crate::errors::Result<()> {
        // Initialize empty connection table
        let mut connections = self.connections.write().await;
        connections.clear();
        Ok(())
    }

    pub async fn add_connection(&self, connection: Connection) -> crate::errors::Result<()> {
        let mut connections = self.connections.write().await;
        
        // Check connection limit
        if connections.len() >= self.max_connections {
            return Err(crate::errors::FirewallError::Network("Connection table full".to_string()));
        }

        connections.insert(connection.id.clone(), connection);
        Ok(())
    }

    pub async fn get_connection(&self, connection_id: &str) -> Option<Connection> {
        let connections = self.connections.read().await;
        connections.get(connection_id).cloned()
    }

    pub async fn update_connection(&self, connection_id: &str, connection: Connection) -> bool {
        let mut connections = self.connections.write().await;
        
        if connections.contains_key(connection_id) {
            connections.insert(connection_id.to_string(), connection);
            true
        } else {
            false
        }
    }

    pub async fn remove_connection(&self, connection_id: &str) -> Option<Connection> {
        let mut connections = self.connections.write().await;
        connections.remove(connection_id)
    }

    pub async fn check_connection(&self, packet: &crate::core::packet::Packet) -> Option<bool> {
        let connection_id = packet.get_connection_key();
        let connections = self.connections.read().await;
        
        if let Some(connection) = connections.get(&connection_id) {
            // Check if connection is expired
            if connection.is_expired(self.connection_timeout) {
                return Some(false);
            }
            
            // Allow established connections
            Some(connection.is_established())
        } else {
            // New connection - no state information
            None
        }
    }

    pub async fn process_packet(&self, packet: &crate::core::packet::Packet) -> Option<ConnectionState> {
        let connection_id = packet.get_connection_key();
        let mut connections = self.connections.write().await;
        
        if let Some(connection) = connections.get_mut(&connection_id) {
            // Update existing connection
            connection.update_activity();
            
            if packet.is_new_connection() {
                connection.set_state(ConnectionState::Established);
            }
            
            if packet.source_ip.to_string() == connection.source_ip.to_string() {
                connection.add_packet_sent(packet.payload_size as u64);
            } else {
                connection.add_packet_received(packet.payload_size as u64);
            }
            
            Some(connection.state.clone())
        } else {
            // New connection - create it
            let new_connection = Connection::new(
                packet.source_ip,
                packet.source_port,
                packet.dest_ip,
                packet.dest_port,
                format!("{:?}", packet.protocol),
            );
            
            connections.insert(connection_id, new_connection);
            Some(ConnectionState::New)
        }
    }

    pub async fn cleanup(&self) -> crate::errors::Result<()> {
        let mut connections = self.connections.write().await;
        let mut expired_connections = Vec::new();
        
        // Find expired connections
        for (id, connection) in connections.iter() {
            if connection.is_expired(self.connection_timeout) {
                expired_connections.push(id.clone());
            }
        }
        
        // Remove expired connections
        for id in expired_connections {
            connections.remove(&id);
        }
        
        Ok(())
    }

    pub async fn start_cleanup_task(&self) {
        let connections = self.connections.clone();
        let timeout = self.connection_timeout;
        let interval = self.cleanup_interval;
        
        tokio::spawn(async move {
            let mut cleanup_interval = tokio::time::interval(interval);
            
            loop {
                cleanup_interval.tick().await;
                
                let mut conn = connections.write().await;
                let mut expired_connections = Vec::new();
                
                for (id, connection) in conn.iter() {
                    if connection.is_expired(timeout) {
                        expired_connections.push(id.clone());
                    }
                }
                
                for id in expired_connections {
                    conn.remove(&id);
                }
            }
        });
    }

    pub async fn get_connection_count(&self) -> usize {
        let connections = self.connections.read().await;
        connections.len()
    }

    pub async fn get_active_connections(&self) -> Vec<Connection> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|c| !matches!(c.state, ConnectionState::Closed))
            .cloned()
            .collect()
    }

    pub async fn get_all_connections(&self) -> Vec<Connection> {
        let connections = self.connections.read().await;
        connections.values().cloned().collect()
    }

    pub async fn get_connection_summaries(&self) -> Vec<crate::state::connection::ConnectionSummary> {
        let connections = self.connections.read().await;
        connections
            .values()
            .map(|c| c.to_summary())
            .collect()
    }

    pub async fn get_stats(&self) -> ConnectionStats {
        let connections = self.connections.read().await;
        let mut stats = ConnectionStats::default();
        
        for connection in connections.values() {
            stats.update_from_connection(connection);
        }
        
        stats.calculate_active_connections(&connections.values().cloned().collect::<Vec<_>>());
        stats
    }

    pub async fn clear(&self) {
        let mut connections = self.connections.write().await;
        connections.clear();
    }

    pub async fn get_connections_by_ip(&self, ip: &str) -> Vec<Connection> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|c| {
                c.source_ip.to_string() == ip || c.dest_ip.to_string() == ip
            })
            .cloned()
            .collect()
    }

    pub async fn get_connections_by_port(&self, port: u16) -> Vec<Connection> {
        let connections = self.connections.read().await;
        connections
            .values()
            .filter(|c| c.source_port == port || c.dest_port == port)
            .cloned()
            .collect()
    }

    pub async fn get_top_talkers(&self, limit: usize) -> Vec<(String, u64)> {
        let connections = self.connections.read().await;
        let mut ip_bytes: HashMap<String, u64> = HashMap::new();
        
        for connection in connections.values() {
            let total_bytes = connection.get_total_bytes();
            
            // Count bytes for source IP
            let source_ip = connection.source_ip.to_string();
            *ip_bytes.entry(source_ip).or_insert(0) += total_bytes;
            
            // Count bytes for dest IP
            let dest_ip = connection.dest_ip.to_string();
            *ip_bytes.entry(dest_ip).or_insert(0) += total_bytes;
        }
        
        // Sort by bytes transferred and take top N
        let mut sorted_ips: Vec<_> = ip_bytes.into_iter().collect();
        sorted_ips.sort_by(|a, b| b.1.cmp(&a.1));
        
        sorted_ips.into_iter().take(limit).collect()
    }

    pub async fn export_connections(&self) -> crate::errors::Result<String> {
        let connections = self.connections.read().await;
        let summaries: Vec<_> = connections
            .values()
            .map(|c| c.to_summary())
            .collect();
        
        Ok(serde_json::to_string_pretty(&summaries)?)
    }

    pub fn get_max_connections(&self) -> usize {
        self.max_connections
    }

    pub fn get_connection_timeout(&self) -> u64 {
        self.connection_timeout
    }
}

impl Default for StateTable {
    fn default() -> Self {
        Self::new(10000, 300) // Default: 10k connections, 5 min timeout
    }
}
