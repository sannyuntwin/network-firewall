// Integrated server that serves both frontend and API with advanced firewall features
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
struct SimpleStats {
    packets_processed: u64,
    packets_allowed: u64,
    packets_blocked: u64,
    active_connections: usize,
    threats_blocked: u64,
    vpn_connections: usize,
    nat_rules: usize,
    ids_alerts: u64,
    ddos_attacks_blocked: u64,
}

#[derive(Debug, Clone)]
struct SimpleRule {
    id: String,
    name: String,
    action: String,
    enabled: bool,
    priority: u32,
    category: String,
    hits: u64,
    conditions: Option<RuleConditions>,
}

#[derive(Debug, Clone)]
struct RuleConditions {
    source_ip: Option<String>,
    dest_ip: Option<String>,
    source_port: Option<u16>,
    dest_port: Option<u16>,
    protocol: Option<String>,
    state: Option<String>,
}

#[derive(Debug, Clone)]
struct Connection {
    id: String,
    source_ip: String,
    dest_ip: String,
    source_port: u16,
    dest_port: u16,
    protocol: String,
    state: String,
    bytes_sent: u64,
    bytes_received: u64,
    duration: u64,
}

#[derive(Debug, Clone)]
struct VpnConnection {
    id: String,
    type_: String,
    remote_gateway: String,
    local_network: String,
    user: String,
    status: String,
}

#[derive(Debug, Clone)]
struct IdsAlert {
    id: String,
    type_: String,
    severity: String,
    pattern: String,
    source_ip: String,
    timestamp: String,
    status: String,
}

#[derive(Debug, Clone)]
struct NatRule {
    id: String,
    type_: String,
    external_ip: String,
    internal_ip: String,
    external_port: u16,
    internal_port: u16,
    protocol: String,
    status: String,
}

#[derive(Debug, Clone)]
struct DdosAttack {
    id: String,
    attack_type: String,
    source_ip: String,
    country: String,
    status: String,
    blocked: bool,
}

struct SimpleFirewall {
    stats: Arc<Mutex<SimpleStats>>,
    rules: Arc<Mutex<Vec<SimpleRule>>>,
    connections: Arc<Mutex<Vec<Connection>>>,
    vpn_connections: Arc<Mutex<Vec<VpnConnection>>>,
    ids_alerts: Arc<Mutex<Vec<IdsAlert>>>,
    nat_rules: Arc<Mutex<Vec<NatRule>>>,
    ddos_attacks: Arc<Mutex<Vec<DdosAttack>>>,
}

impl SimpleFirewall {
    fn new() -> Self {
        let rules = vec![
            SimpleRule {
                id: "block_malicious".to_string(),
                name: "Block Malicious IPs".to_string(),
                action: "deny".to_string(),
                enabled: true,
                priority: 10,
                category: "basic".to_string(),
                hits: 42,
                conditions: Some(RuleConditions {
                    source_ip: Some("192.168.1.100".to_string()),
                    dest_ip: None,
                    source_port: None,
                    dest_port: None,
                    protocol: Some("tcp".to_string()),
                    state: None,
                }),
            },
            SimpleRule {
                id: "allow_ssh".to_string(),
                name: "Allow SSH".to_string(),
                action: "allow".to_string(),
                enabled: true,
                priority: 20,
                category: "basic".to_string(),
                hits: 156,
                conditions: Some(RuleConditions {
                    source_ip: None,
                    dest_ip: None,
                    source_port: None,
                    dest_port: Some(22),
                    protocol: Some("tcp".to_string()),
                    state: None,
                }),
            },
            SimpleRule {
                id: "allow_http".to_string(),
                name: "Allow HTTP/HTTPS".to_string(),
                action: "allow".to_string(),
                enabled: true,
                priority: 30,
                category: "basic".to_string(),
                hits: 312,
                conditions: Some(RuleConditions {
                    source_ip: None,
                    dest_ip: None,
                    source_port: None,
                    dest_port: Some(80),
                    protocol: Some("tcp".to_string()),
                    state: None,
                }),
            },
            SimpleRule {
                id: "stateful_tracking".to_string(),
                name: "Stateful Connection Tracking".to_string(),
                action: "allow".to_string(),
                enabled: true,
                priority: 5,
                category: "stateful".to_string(),
                hits: 1250,
                conditions: Some(RuleConditions {
                    source_ip: None,
                    dest_ip: None,
                    source_port: None,
                    dest_port: None,
                    protocol: None,
                    state: Some("established".to_string()),
                }),
            },
            SimpleRule {
                id: "snat_internal".to_string(),
                name: "SNAT Internal Network".to_string(),
                action: "nat".to_string(),
                enabled: true,
                priority: 15,
                category: "nat".to_string(),
                hits: 45,
                conditions: Some(RuleConditions {
                    source_ip: Some("192.168.1.0/24".to_string()),
                    dest_ip: None,
                    source_port: None,
                    dest_port: None,
                    protocol: None,
                    state: None,
                }),
            },
            SimpleRule {
                id: "ids_sql_injection".to_string(),
                name: "SQL Injection Protection".to_string(),
                action: "block".to_string(),
                enabled: true,
                priority: 1,
                category: "ids".to_string(),
                hits: 1247,
                conditions: Some(RuleConditions {
                    source_ip: None,
                    dest_ip: None,
                    source_port: None,
                    dest_port: Some(80),
                    protocol: Some("tcp".to_string()),
                    state: None,
                }),
            },
            SimpleRule {
                id: "ddos_protection".to_string(),
                name: "DDoS Rate Limiting".to_string(),
                action: "limit".to_string(),
                enabled: true,
                priority: 2,
                category: "ddos".to_string(),
                hits: 847,
                conditions: Some(RuleConditions {
                    source_ip: None,
                    dest_ip: None,
                    source_port: None,
                    dest_port: None,
                    protocol: None,
                    state: None,
                }),
            },
        ];

        let connections = vec![
            Connection {
                id: "conn_1".to_string(),
                source_ip: "192.168.1.1".to_string(),
                dest_ip: "10.0.0.100".to_string(),
                source_port: 80,
                dest_port: 8080,
                protocol: "TCP".to_string(),
                state: "established".to_string(),
                bytes_sent: 1024,
                bytes_received: 2048,
                duration: 120,
            },
            Connection {
                id: "conn_2".to_string(),
                source_ip: "192.168.1.2".to_string(),
                dest_ip: "8.8.8.8".to_string(),
                source_port: 53,
                dest_port: 53,
                protocol: "UDP".to_string(),
                state: "new".to_string(),
                bytes_sent: 64,
                bytes_received: 128,
                duration: 5,
            },
        ];

        let vpn_connections = vec![
            VpnConnection {
                id: "vpn_1".to_string(),
                type_: "ipsec".to_string(),
                remote_gateway: "203.0.113.1".to_string(),
                local_network: "192.168.1.0/24".to_string(),
                user: "admin".to_string(),
                status: "connected".to_string(),
            },
            VpnConnection {
                id: "vpn_2".to_string(),
                type_: "ssl".to_string(),
                remote_gateway: "203.0.113.2".to_string(),
                local_network: "10.0.0.0/24".to_string(),
                user: "user1".to_string(),
                status: "connected".to_string(),
            },
        ];

        let ids_alerts = vec![
            IdsAlert {
                id: "alert_1".to_string(),
                type_: "signature".to_string(),
                severity: "high".to_string(),
                pattern: "SQL Injection".to_string(),
                source_ip: "192.168.1.100".to_string(),
                timestamp: "2024-01-01T00:00:00Z".to_string(),
                status: "blocked".to_string(),
            },
            IdsAlert {
                id: "alert_2".to_string(),
                type_: "anomaly".to_string(),
                severity: "medium".to_string(),
                pattern: "Port Scan".to_string(),
                source_ip: "192.168.1.101".to_string(),
                timestamp: "2024-01-01T00:01:00Z".to_string(),
                status: "detected".to_string(),
            },
        ];

        let nat_rules = vec![
            NatRule {
                id: "nat_1".to_string(),
                type_: "snat".to_string(),
                external_ip: "203.0.113.10".to_string(),
                internal_ip: "192.168.1.0/24".to_string(),
                external_port: 0,
                internal_port: 0,
                protocol: "any".to_string(),
                status: "active".to_string(),
            },
            NatRule {
                id: "nat_2".to_string(),
                type_: "dnat".to_string(),
                external_ip: "203.0.113.20".to_string(),
                internal_ip: "192.168.1.100".to_string(),
                external_port: 80,
                internal_port: 8080,
                protocol: "tcp".to_string(),
                status: "active".to_string(),
            },
        ];

        let ddos_attacks = vec![
            DdosAttack {
                id: "ddos_1".to_string(),
                attack_type: "syn".to_string(),
                source_ip: "192.168.1.200".to_string(),
                country: "China".to_string(),
                status: "blocked".to_string(),
                blocked: true,
            },
            DdosAttack {
                id: "ddos_2".to_string(),
                attack_type: "udp".to_string(),
                source_ip: "192.168.1.201".to_string(),
                country: "Russia".to_string(),
                status: "monitored".to_string(),
                blocked: false,
            },
        ];

        Self {
            stats: Arc::new(Mutex::new(SimpleStats {
                packets_processed: 1000,
                packets_allowed: 800,
                packets_blocked: 200,
                active_connections: 10,
                threats_blocked: 1247,
                vpn_connections: 23,
                nat_rules: 5,
                ids_alerts: 156,
                ddos_attacks_blocked: 847,
            })),
            rules: Arc::new(Mutex::new(rules)),
            connections: Arc::new(Mutex::new(connections)),
            vpn_connections: Arc::new(Mutex::new(vpn_connections)),
            ids_alerts: Arc::new(Mutex::new(ids_alerts)),
            nat_rules: Arc::new(Mutex::new(nat_rules)),
            ddos_attacks: Arc::new(Mutex::new(ddos_attacks)),
        }
    }

    fn process_packet(&self, source_ip: &str, dest_port: u16) -> bool {
        let mut stats = self.stats.lock().unwrap();
        stats.packets_processed += 1;

        // Simple rule matching
        let rules = self.rules.lock().unwrap();
        let mut should_allow = false;

        for rule in rules.iter() {
            if !rule.enabled {
                continue;
            }

            match rule.id.as_str() {
                "block_malicious" => {
                    if source_ip == "192.168.1.100" {
                        should_allow = false;
                        break;
                    }
                }
                "allow_ssh" => {
                    if dest_port == 22 {
                        should_allow = true;
                        break;
                    }
                }
                "allow_http" => {
                    if dest_port == 80 || dest_port == 443 {
                        should_allow = true;
                        break;
                    }
                }
                _ => {}
            }
        }

        if should_allow {
            stats.packets_allowed += 1;
        } else {
            stats.packets_blocked += 1;
        }

        should_allow
    }

    fn get_stats(&self) -> SimpleStats {
        self.stats.lock().unwrap().clone()
    }

    fn get_rules(&self) -> Vec<SimpleRule> {
        self.rules.lock().unwrap().clone()
    }

    fn get_connections(&self) -> Vec<Connection> {
        self.connections.lock().unwrap().clone()
    }

    fn get_vpn_connections(&self) -> Vec<VpnConnection> {
        self.vpn_connections.lock().unwrap().clone()
    }

    fn get_ids_alerts(&self) -> Vec<IdsAlert> {
        self.ids_alerts.lock().unwrap().clone()
    }

    fn get_nat_rules(&self) -> Vec<NatRule> {
        self.nat_rules.lock().unwrap().clone()
    }

    fn get_ddos_attacks(&self) -> Vec<DdosAttack> {
        self.ddos_attacks.lock().unwrap().clone()
    }
}

fn handle_request(mut stream: TcpStream, firewall: Arc<SimpleFirewall>) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = [0; 2048];
    let bytes_read = stream.read(&mut buffer)?;
    let request = String::from_utf8_lossy(&buffer[..bytes_read]);
    
    let lines: Vec<&str> = request.lines().collect();
    if lines.is_empty() {
        return Ok(());
    }

    let request_line = lines[0];
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    
    if parts.len() < 2 {
        return Ok(());
    }

    let method = parts[0];
    let path = parts[1];

    // Handle both frontend and API requests
    let response = match (method, path) {
        // API endpoints
        ("GET", "/api/stats") => {
            let stats = firewall.get_stats();
            let stats_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "packets_processed": {},
                    "packets_allowed": {},
                    "packets_blocked": {},
                    "active_connections": {},
                    "uptime_seconds": 3600,
                    "memory_usage": 134217728,
                    "cpu_usage": 15.5,
                    "threats_blocked": {},
                    "vpn_connections": {},
                    "nat_rules": {},
                    "ids_alerts": {},
                    "ddos_attacks_blocked": {},
                    "stateful_sessions": 1250,
                    "return_traffic": 890,
                    "session_timeouts": 3600,
                    "active_vpn_tunnels": 23,
                    "connected_vpn_users": 156,
                    "active_site_to_site": 5,
                    "blocked_threats": 1247,
                    "false_positives": 3,
                    "protection_status": 95,
                    "active_snat": 45,
                    "port_forwarding": 12,
                    "active_dnat": 8,
                    "one_to_one_nat": 3,
                    "blocked_attacks": 847,
                    "monitored_ips": 12,
                    "rate_limiting_usage": 75,
                    "geo_blocked_countries": 3
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                stats.packets_processed,
                stats.packets_allowed,
                stats.packets_blocked,
                stats.active_connections,
                stats.threats_blocked,
                stats.vpn_connections,
                stats.nat_rules,
                stats.ids_alerts,
                stats.ddos_attacks_blocked
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                stats_json
            )
        }
        
        ("GET", "/api/rules") => {
            let rules = firewall.get_rules();
            let rules_json = format!(
                r#"{{
                "success": true,
                "data": [
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {},
                        "category": "{}",
                        "conditions": {{
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}"
                        }}
                    }}
                ],
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                rules[0].id, rules[0].name, rules[0].action, rules[0].enabled, rules[0].priority, rules[0].hits, rules[0].category,
                rules[0].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[0].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[0].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[0].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[0].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[0].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[1].id, rules[1].name, rules[1].action, rules[1].enabled, rules[1].priority, rules[1].hits, rules[1].category,
                rules[1].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[1].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[1].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[1].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[1].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[1].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[2].id, rules[2].name, rules[2].action, rules[2].enabled, rules[2].priority, rules[2].hits, rules[2].category,
                rules[2].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[2].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[2].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[2].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[2].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[2].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[3].id, rules[3].name, rules[3].action, rules[3].enabled, rules[3].priority, rules[3].hits, rules[3].category,
                rules[3].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[3].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[3].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[3].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[3].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[3].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[4].id, rules[4].name, rules[4].action, rules[4].enabled, rules[4].priority, rules[4].hits, rules[4].category,
                rules[4].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[4].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[4].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[4].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[4].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[4].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[5].id, rules[5].name, rules[5].action, rules[5].enabled, rules[5].priority, rules[5].hits, rules[5].category,
                rules[5].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[5].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[5].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[5].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[5].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[5].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string()),
                
                rules[6].id, rules[6].name, rules[6].action, rules[6].enabled, rules[6].priority, rules[6].hits, rules[6].category,
                rules[6].conditions.as_ref().unwrap().source_ip.as_ref().unwrap_or(&"".to_string()),
                rules[6].conditions.as_ref().unwrap().dest_ip.as_ref().unwrap_or(&"".to_string()),
                rules[6].conditions.as_ref().unwrap().source_port.unwrap_or(0),
                rules[6].conditions.as_ref().unwrap().dest_port.unwrap_or(0),
                rules[6].conditions.as_ref().unwrap().protocol.as_ref().unwrap_or(&"".to_string()),
                rules[6].conditions.as_ref().unwrap().state.as_ref().unwrap_or(&"".to_string())
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                rules_json
            )
        }
        
        ("GET", "/api/health") => {
            let health_json = r#"{
                "success": true,
                "status": "healthy",
                "timestamp": "2024-01-01T00:00:00Z"
            }"#.to_string();
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                health_json
            )
        }
        
        ("GET", "/api/connections") => {
            let connections = firewall.get_connections();
            let connections_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "connections": [
                        {{
                            "id": "{}",
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}",
                            "bytes_sent": {},
                            "bytes_received": {},
                            "duration": {}
                        }},
                        {{
                            "id": "{}",
                            "source_ip": "{}",
                            "dest_ip": "{}",
                            "source_port": {},
                            "dest_port": {},
                            "protocol": "{}",
                            "state": "{}",
                            "bytes_sent": {},
                            "bytes_received": {},
                            "duration": {}
                        }}
                    ],
                    "total_count": {},
                    "active_count": {}
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                connections[0].id, connections[0].source_ip, connections[0].dest_ip, connections[0].source_port, connections[0].dest_port, connections[0].protocol, connections[0].state, connections[0].bytes_sent, connections[0].bytes_received, connections[0].duration,
                connections[1].id, connections[1].source_ip, connections[1].dest_ip, connections[1].source_port, connections[1].dest_port, connections[1].protocol, connections[1].state, connections[1].bytes_sent, connections[1].bytes_received, connections[1].duration,
                connections.len(),
                connections.len()
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                connections_json
            )
        }
        
        ("GET", "/api/vpn") => {
            let vpn_connections = firewall.get_vpn_connections();
            let vpn_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "connections": [
                        {{
                            "id": "{}",
                            "type": "{}",
                            "remote_gateway": "{}",
                            "local_network": "{}",
                            "user": "{}",
                            "status": "{}"
                        }},
                        {{
                            "id": "{}",
                            "type": "{}",
                            "remote_gateway": "{}",
                            "local_network": "{}",
                            "user": "{}",
                            "status": "{}"
                        }}
                    ],
                    "total_count": {},
                    "connected_count": {}
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                vpn_connections[0].id, vpn_connections[0].type_, vpn_connections[0].remote_gateway, vpn_connections[0].local_network, vpn_connections[0].user, vpn_connections[0].status,
                vpn_connections[1].id, vpn_connections[1].type_, vpn_connections[1].remote_gateway, vpn_connections[1].local_network, vpn_connections[1].user, vpn_connections[1].status,
                vpn_connections.len(),
                vpn_connections.len()
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                vpn_json
            )
        }
        
        ("GET", "/api/ids") => {
            let ids_alerts = firewall.get_ids_alerts();
            let ids_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "alerts": [
                        {{
                            "id": "{}",
                            "type": "{}",
                            "severity": "{}",
                            "pattern": "{}",
                            "source_ip": "{}",
                            "timestamp": "{}",
                            "status": "{}"
                        }},
                        {{
                            "id": "{}",
                            "type": "{}",
                            "severity": "{}",
                            "pattern": "{}",
                            "source_ip": "{}",
                            "timestamp": "{}",
                            "status": "{}"
                        }}
                    ],
                    "total_count": {},
                    "blocked_count": {}
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                ids_alerts[0].id, ids_alerts[0].type_, ids_alerts[0].severity, ids_alerts[0].pattern, ids_alerts[0].source_ip, ids_alerts[0].timestamp, ids_alerts[0].status,
                ids_alerts[1].id, ids_alerts[1].type_, ids_alerts[1].severity, ids_alerts[1].pattern, ids_alerts[1].source_ip, ids_alerts[1].timestamp, ids_alerts[1].status,
                ids_alerts.len(),
                ids_alerts.iter().filter(|a| a.status == "blocked").count()
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                ids_json
            )
        }
        
        ("GET", "/api/nat") => {
            let nat_rules = firewall.get_nat_rules();
            let nat_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "rules": [
                        {{
                            "id": "{}",
                            "type": "{}",
                            "external_ip": "{}",
                            "internal_ip": "{}",
                            "external_port": {},
                            "internal_port": {},
                            "protocol": "{}",
                            "status": "{}"
                        }},
                        {{
                            "id": "{}",
                            "type": "{}",
                            "external_ip": "{}",
                            "internal_ip": "{}",
                            "external_port": {},
                            "internal_port": {},
                            "protocol": "{}",
                            "status": "{}"
                        }}
                    ],
                    "total_count": {},
                    "active_count": {}
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                nat_rules[0].id, nat_rules[0].type_, nat_rules[0].external_ip, nat_rules[0].internal_ip, nat_rules[0].external_port, nat_rules[0].internal_port, nat_rules[0].protocol, nat_rules[0].status,
                nat_rules[1].id, nat_rules[1].type_, nat_rules[1].external_ip, nat_rules[1].internal_ip, nat_rules[1].external_port, nat_rules[1].internal_port, nat_rules[1].protocol, nat_rules[1].status,
                nat_rules.len(),
                nat_rules.iter().filter(|r| r.status == "active").count()
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                nat_json
            )
        }
        
        ("GET", "/api/ddos") => {
            let ddos_attacks = firewall.get_ddos_attacks();
            let ddos_json = format!(
                r#"{{
                "success": true,
                "data": {{
                    "attacks": [
                        {{
                            "id": "{}",
                            "attack_type": "{}",
                            "source_ip": "{}",
                            "country": "{}",
                            "status": "{}",
                            "blocked": {}
                        }},
                        {{
                            "id": "{}",
                            "attack_type": "{}",
                            "source_ip": "{}",
                            "country": "{}",
                            "status": "{}",
                            "blocked": {}
                        }}
                    ],
                    "total_count": {},
                    "blocked_count": {}
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                ddos_attacks[0].id, ddos_attacks[0].attack_type, ddos_attacks[0].source_ip, ddos_attacks[0].country, ddos_attacks[0].status, ddos_attacks[0].blocked,
                ddos_attacks[1].id, ddos_attacks[1].attack_type, ddos_attacks[1].source_ip, ddos_attacks[1].country, ddos_attacks[1].status, ddos_attacks[1].blocked,
                ddos_attacks.len(),
                ddos_attacks.iter().filter(|a| a.blocked).count()
            );
            
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
Content-Type: application/json\r\n\
\r\n\
{}",
                ddos_json
            )
        }
        
        ("OPTIONS", _) => {
            format!(
                "HTTP/1.1 200 OK\r\n\
Access-Control-Allow-Origin: *\r\n\
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\n\
Access-Control-Allow-Headers: Content-Type\r\n\
\r\n\
{{\"success\": true, \"message\": \"CORS preflight successful\"}}"
            )
        }
        
        // Frontend routes
        ("GET", "/") | ("GET", "/index.html") => {
            match fs::read_to_string("web-ui/dist/index.html") {
                Ok(content) => format!(
                    "HTTP/1.1 200 OK\r\n\
Content-Type: text/html\r\n\
Content-Length: {}\r\n\
\r\n\
{}",
                    content.len(),
                    content
                ),
                Err(_) => format!(
                    "HTTP/1.1 404 Not Found\r\n\
Content-Type: text/plain\r\n\
\r\n\
404 Not Found"
                ),
            }
        }
        
        ("GET", path) if path.starts_with("/assets/") => {
            let file_path = format!("web-ui/dist{}", path);
            match fs::read(&file_path) {
                Ok(content) => {
                    let content_type = if path.ends_with(".js") {
                        "application/javascript"
                    } else if path.ends_with(".css") {
                        "text/css"
                    } else if path.ends_with(".map") {
                        "application/json"
                    } else {
                        "text/plain"
                    };
                    
                    format!(
                        "HTTP/1.1 200 OK\r\n\
Content-Type: {}\r\n\
Content-Length: {}\r\n\
Cache-Control: public, max-age=31536000\r\n\
\r\n\
{}",
                        content_type,
                        content.len(),
                        String::from_utf8_lossy(&content)
                    )
                }
                Err(_) => format!(
                    "HTTP/1.1 404 Not Found\r\n\
Content-Type: text/plain\r\n\
\r\n\
404 Not Found: {}",
                    file_path
                ),
            }
        }
        
        // Handle React Router fallback
        ("GET", path) if path.contains(".") == false => {
            // For React Router, serve index.html for all non-file routes
            match fs::read_to_string("web-ui/dist/index.html") {
                Ok(content) => format!(
                    "HTTP/1.1 200 OK\r\n\
Content-Type: text/html\r\n\
Content-Length: {}\r\n\
\r\n\
{}",
                    content.len(),
                    content
                ),
                Err(_) => format!(
                    "HTTP/1.1 404 Not Found\r\n\
Content-Type: text/plain\r\n\
\r\n\
404 Not Found"
                ),
            }
        }
        
        _ => {
            format!(
                "HTTP/1.1 404 Not Found\r\n\
Content-Type: text/plain\r\n\
\r\n\
404 Not Found"
            )
        }
    };

    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔥 Starting Integrated Network Firewall Server");
    println!("=====================================");
    
    let firewall = Arc::new(SimpleFirewall::new());
    
    let listener = TcpListener::bind("127.0.0.1:8081")?;
    println!("✅ Integrated server listening on http://localhost:8081");
    println!("📡 Available endpoints:");
    println!("   - GET / - React dashboard");
    println!("   - GET /api/stats - Firewall statistics");
    println!("   - GET /api/rules - Firewall rules");
    println!("   - GET /api/health - Health check");
    println!("   - GET /api/connections - Active connections");
    println!("   - GET /api/vpn - VPN connections");
    println!("   - GET /api/ids - IDS/IPS alerts");
    println!("   - GET /api/nat - NAT rules");
    println!("   - GET /api/ddos - DDoS attacks");
    println!("=====================================");
    
    println!("🔥 Integrated Network Firewall is RUNNING!");
    println!("🎨 Open http://localhost:8081 in your browser");
    println!("🛑 Press Ctrl+C to stop the server");
    
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let firewall_clone = firewall.clone();
                thread::spawn(move || {
                    if let Err(e) = handle_request(stream, firewall_clone) {
                        eprintln!("Error handling request: {}", e);
                    }
                });
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
    
    Ok(())
}
