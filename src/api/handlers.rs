use crate::core::engine::FirewallStats;
use crate::rules::rule::{Rule, RuleAction};
use crate::state::connection::ConnectionSummary;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct ApiHandlers {
    firewall_stats: Arc<RwLock<FirewallStats>>,
    rules: Arc<RwLock<Vec<Rule>>>,
    connections: Arc<RwLock<Vec<ConnectionSummary>>>,
}

impl ApiHandlers {
    pub fn new(
        firewall_stats: Arc<RwLock<FirewallStats>>,
        rules: Arc<RwLock<Vec<Rule>>>,
        connections: Arc<RwLock<Vec<ConnectionSummary>>>,
    ) -> Self {
        Self {
            firewall_stats,
            rules,
            connections,
        }
    }

    pub async fn get_stats(&self) -> Result<Value, ApiError> {
        let stats = self.firewall_stats.read().await;
        Ok(json!({
            "success": true,
            "data": {
                "active_connections": stats.active_connections,
                "total_packets_processed": stats.total_packets_processed,
                "packets_allowed": stats.packets_allowed,
                "packets_denied": stats.packets_denied,
                "uptime_seconds": chrono::Utc::now().timestamp() as u64,
                "memory_usage": self.get_memory_usage(),
                "cpu_usage": self.get_cpu_usage()
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn get_rules(&self) -> Result<Value, ApiError> {
        let rules = self.rules.read().await;
        let rules_json: Vec<Value> = rules.iter().map(|rule| {
            json!({
                "id": rule.id,
                "name": rule.name,
                "action": rule.action,
                "enabled": rule.enabled,
                "priority": rule.priority,
                "conditions": rule.conditions,
                "description": rule.description,
                "created_at": rule.created_at,
                "hits": rule.hits
            })
        }).collect();

        Ok(json!({
            "success": true,
            "data": rules_json,
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn add_rule(&self, rule_data: &Value) -> Result<Value, ApiError> {
        let rule: Rule = serde_json::from_value(rule_data.clone())
            .map_err(|e| ApiError::BadRequest(format!("Invalid rule data: {}", e)))?;

        let mut rules = self.rules.write().await;
        
        // Check for duplicate ID
        if rules.iter().any(|r| r.id == rule.id) {
            return Err(ApiError::Conflict("Rule with this ID already exists".to_string()));
        }

        rules.push(rule.clone());
        rules.sort_by_key(|r| r.priority);

        Ok(json!({
            "success": true,
            "data": {
                "id": rule.id,
                "name": rule.name,
                "action": rule.action,
                "enabled": rule.enabled,
                "priority": rule.priority,
                "created_at": rule.created_at,
                "hits": rule.hits
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn update_rule(&self, rule_id: &str, rule_data: &Value) -> Result<Value, ApiError> {
        let updated_rule: Rule = serde_json::from_value(rule_data.clone())
            .map_err(|e| ApiError::BadRequest(format!("Invalid rule data: {}", e)))?;

        let mut rules = self.rules.write().await;
        
        if let Some(rule) = rules.iter_mut().find(|r| r.id == rule_id) {
            *rule = updated_rule;
            rules.sort_by_key(|r| r.priority);

            Ok(json!({
                "success": true,
                "data": {
                    "id": rule.id,
                    "name": rule.name,
                    "action": rule.action,
                    "enabled": rule.enabled,
                    "priority": rule.priority,
                    "updated_at": chrono::Utc::now().to_rfc3339()
                },
                "timestamp": chrono::Utc::now().to_rfc3339()
            }))
        } else {
            Err(ApiError::NotFound("Rule not found".to_string()))
        }
    }

    pub async fn delete_rule(&self, rule_id: &str) -> Result<Value, ApiError> {
        let mut rules = self.rules.write().await;
        
        if let Some(pos) = rules.iter().position(|r| r.id == rule_id) {
            let removed_rule = rules.remove(pos);
            
            Ok(json!({
                "success": true,
                "data": {
                    "id": removed_rule.id,
                    "name": removed_rule.name,
                    "deleted_at": chrono::Utc::now().to_rfc3339()
                },
                "timestamp": chrono::Utc::now().to_rfc3339()
            }))
        } else {
            Err(ApiError::NotFound("Rule not found".to_string()))
        }
    }

    pub async fn get_connections(&self) -> Result<Value, ApiError> {
        let connections = self.connections.read().await;
        
        Ok(json!({
            "success": true,
            "data": {
                "connections": *connections,
                "total_count": connections.len(),
                "active_count": connections.iter().filter(|c| !matches!(c.state, crate::state::connection::ConnectionState::Closed)).count()
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn get_interfaces(&self) -> Result<Value, ApiError> {
        let interfaces = crate::network::interface::InterfaceManager::new();
        let mut interface_manager = interfaces;
        
        if let Err(e) = tokio::block_on(interface_manager.discover_interfaces()) {
            return Err(ApiError::InternalError(format!("Failed to discover interfaces: {}", e)));
        }

        let interfaces_json: Vec<Value> = interface_manager.get_interfaces().iter().map(|iface| {
            json!({
                "name": iface.name,
                "description": iface.description,
                "is_up": iface.is_up,
                "is_loopback": iface.is_loopback,
                "mtu": iface.mtu,
                "mac_address": iface.mac_address,
                "ipv4_addresses": iface.ipv4_addresses,
                "ipv6_addresses": iface.ipv6_addresses,
                "speed": iface.speed,
                "supports_capture": iface.supports_packet_capture()
            })
        }).collect();

        Ok(json!({
            "success": true,
            "data": interfaces_json,
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn get_logs(&self, query_params: &HashMap<String, String>) -> Result<Value, ApiError> {
        let limit = query_params.get("limit")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(100);
        
        let level = query_params.get("level").cloned().unwrap_or_else(|| "info".to_string());

        // In a real implementation, this would query the log storage
        let logs = vec![
            json!({
                "id": "1",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "level": "info",
                "message": "Firewall started successfully",
                "source": "system"
            }),
            json!({
                "id": "2",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "level": "info",
                "message": "Packet allowed: 192.168.1.1 -> 192.168.1.2:80",
                "source": "firewall",
                "details": {
                    "source_ip": "192.168.1.1",
                    "dest_ip": "192.168.1.2",
                    "port": 80,
                    "action": "allow"
                }
            }),
        ];

        let filtered_logs: Vec<_> = logs
            .into_iter()
            .filter(|log| {
                let log_level = log.get("level").unwrap().as_str().unwrap();
                level == "all" || log_level == level
            })
            .take(limit)
            .collect();

        Ok(json!({
            "success": true,
            "data": {
                "logs": filtered_logs,
                "total_count": filtered_logs.len(),
                "limit": limit,
                "level": level
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    pub async fn get_system_info(&self) -> Result<Value, ApiError> {
        Ok(json!({
            "success": true,
            "data": {
                "version": env!("CARGO_PKG_VERSION"),
                "build_date": env!("VERGEN_BUILD_DATE"),
                "git_commit": env!("VERGEN_GIT_SHA"),
                "hostname": self.get_hostname(),
                "os": self.get_os_info(),
                "uptime": self.get_system_uptime(),
                "memory": self.get_memory_info(),
                "cpu": self.get_cpu_info()
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }

    fn get_memory_usage(&self) -> u64 {
        // In a real implementation, this would get actual memory usage
        128 * 1024 * 1024 // 128MB simulated
    }

    fn get_cpu_usage(&self) -> f64 {
        // In a real implementation, this would get actual CPU usage
        15.5 // 15.5% simulated
    }

    fn get_hostname(&self) -> String {
        std::env::var("HOSTNAME").unwrap_or_else(|_| "unknown".to_string())
    }

    fn get_os_info(&self) -> Value {
        json!({
            "platform": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "family": std::env::consts::FAMILY
        })
    }

    fn get_system_uptime(&self) -> u64 {
        // In a real implementation, this would get actual system uptime
        3600 // 1 hour simulated
    }

    fn get_memory_info(&self) -> Value {
        json!({
            "total": 4 * 1024 * 1024 * 1024, // 4GB
            "available": 2 * 1024 * 1024 * 1024, // 2GB
            "used": 2 * 1024 * 1024 * 1024 // 2GB
        })
    }

    fn get_cpu_info(&self) -> Value {
        json!({
            "cores": 4,
            "model": "Unknown CPU",
            "frequency": "2.4GHz"
        })
    }
}

#[derive(Debug, Clone)]
pub enum ApiError {
    BadRequest(String),
    NotFound(String),
    Conflict(String),
    InternalError(String),
}

impl ApiError {
    pub fn status_code(&self) -> u16 {
        match self {
            ApiError::BadRequest(_) => 400,
            ApiError::NotFound(_) => 404,
            ApiError::Conflict(_) => 409,
            ApiError::InternalError(_) => 500,
        }
    }

    pub fn error_response(&self) -> Value {
        let (error_type, message) = match self {
            ApiError::BadRequest(msg) => ("bad_request", msg),
            ApiError::NotFound(msg) => ("not_found", msg),
            ApiError::Conflict(msg) => ("conflict", msg),
            ApiError::InternalError(msg) => ("internal_error", msg),
        };

        json!({
            "success": false,
            "error": {
                "type": error_type,
                "message": message
            },
            "timestamp": chrono::Utc::now().to_rfc3339()
        })
    }
}
