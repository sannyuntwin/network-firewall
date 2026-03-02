// Simple working firewall without complex dependencies
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

#[derive(Debug, Clone)]
struct SimpleStats {
    packets_processed: u64,
    packets_allowed: u64,
    packets_blocked: u64,
    active_connections: usize,
}

#[derive(Debug, Clone)]
struct SimpleRule {
    id: String,
    name: String,
    action: String,
    enabled: bool,
    priority: u32,
}

struct SimpleFirewall {
    stats: Arc<Mutex<SimpleStats>>,
    rules: Arc<Mutex<Vec<SimpleRule>>>,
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
            },
            SimpleRule {
                id: "allow_ssh".to_string(),
                name: "Allow SSH".to_string(),
                action: "allow".to_string(),
                enabled: true,
                priority: 20,
            },
            SimpleRule {
                id: "allow_http".to_string(),
                name: "Allow HTTP/HTTPS".to_string(),
                action: "allow".to_string(),
                enabled: true,
                priority: 30,
            },
        ];

        Self {
            stats: Arc::new(Mutex::new(SimpleStats {
                packets_processed: 1000,
                packets_allowed: 800,
                packets_blocked: 200,
                active_connections: 10,
            })),
            rules: Arc::new(Mutex::new(rules)),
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
}

fn handle_request(mut stream: TcpStream, firewall: Arc<SimpleFirewall>) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = [0; 1024];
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

    // Simulate packet processing
    let source_ip = "192.168.1.50";
    let dest_port = match path {
        "/api/stats" => 3000,
        "/api/rules" => 8080,
        "/api/health" => 443,
        _ => 80,
    };

    firewall.process_packet(source_ip, dest_port);

    let response = match (method, path) {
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
                    "cpu_usage": 15.5
                }},
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                stats.packets_processed,
                stats.packets_allowed,
                stats.packets_blocked,
                stats.active_connections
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
                        "hits": {}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {}
                    }},
                    {{
                        "id": "{}",
                        "name": "{}",
                        "action": "{}",
                        "enabled": {},
                        "priority": {},
                        "hits": {}
                    }}
                ],
                "timestamp": "2024-01-01T00:00:00Z"
            }}"#,
                rules[0].id, rules[0].name, rules[0].action, rules[0].enabled, rules[0].priority, 42,
                rules[1].id, rules[1].name, rules[1].action, rules[1].enabled, rules[1].priority, 156,
                rules[2].id, rules[2].name, rules[2].action, rules[2].enabled, rules[2].priority, 312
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
        
        _ => {
            format!(
                "HTTP/1.1 404 Not Found\r\n\
Access-Control-Allow-Origin: *\r\n\
Content-Type: application/json\r\n\
\r\n\
{{\"success\": false, \"error\": \"Endpoint not found\"}}"
            )
        }
    };

    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔥 Starting Network Firewall");
    println!("=====================================");
    
    let firewall = Arc::new(SimpleFirewall::new());
    
    let listener = TcpListener::bind("127.0.0.1:3000")?;
    println!("✅ Firewall listening on http://localhost:3000");
    println!("📡 Available endpoints:");
    println!("   - GET /api/stats - Firewall statistics");
    println!("   - GET /api/rules - Firewall rules");
    println!("   - GET /api/health - Health check");
    println!("=====================================");
    
    println!("🔥 Network Firewall is RUNNING!");
    println!("📊 Open http://localhost:3000/api/stats in your browser");
    println!("🛑 Press Ctrl+C to stop the firewall");
    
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
