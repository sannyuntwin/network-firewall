pub mod core;
pub mod rules;
pub mod state;
pub mod network;
pub mod api;
pub mod logging;
pub mod utils;
pub mod errors;

// Re-export main types
pub use core::{FirewallEngine, FirewallStats};
pub use rules::{Rule, RuleAction, RuleEngine, RuleMatcher, RuleLoader};
pub use state::{Connection, StateTable, ConnectionState};
pub use network::{PacketCapture, InterfaceManager, NetworkInterface};
pub use api::{ApiRoutes, ApiHandlers};
pub use logging::{Logger, LogLevel, LogEntry};
pub use errors::{FirewallError, Result};

use std::sync::Arc;
use tokio::sync::RwLock;

/// Main Firewall Application
pub struct Firewall {
    engine: Arc<FirewallEngine>,
    rule_engine: Arc<RuleEngine>,
    state_table: Arc<StateTable>,
    logger: Arc<Logger>,
    api_handlers: Arc<ApiHandlers>,
    config: FirewallConfig,
}

impl Firewall {
    pub async fn new(config_path: &str) -> Result<Self> {
        let config = FirewallConfig::load(config_path).await?;
        
        // Initialize logger
        let logger = Arc::new(Logger::new(
            config.logging.level.clone(),
            config.logging.file_path.clone(),
            config.logging.console_output,
        ));
        
        // Initialize rule engine
        let rule_loader = RuleLoader::new(config.rules.file_path.clone());
        let rule_set = rule_loader.load_rules().await?;
        let rule_engine = Arc::new(RuleMatcher::new().with_rules(rule_set.rules));
        
        // Initialize state table
        let state_table = Arc::new(StateTable::new(
            config.state.max_connections,
            config.state.connection_timeout,
        ));
        
        // Initialize firewall engine
        let default_action = match config.rules.default_action.as_str() {
            "allow" => crate::core::action::Action::Allow,
            "deny" => crate::core::action::Action::Deny,
            "log" => crate::core::action::Action::Log,
            _ => crate::core::action::Action::Deny,
        };
        
        let engine = Arc::new(FirewallEngine::new(
            rule_engine.clone(),
            state_table.clone(),
            logger.clone(),
            default_action,
        ));
        
        // Initialize API handlers
        let api_handlers = Arc::new(ApiHandlers::new(
            Arc::new(RwLock::new(FirewallStats {
                active_connections: 0,
                total_packets_processed: 0,
                packets_allowed: 0,
                packets_denied: 0,
            })),
            Arc::new(RwLock::new(rule_set.rules)),
            Arc::new(RwLock::new(Vec::new())),
        ));
        
        Ok(Self {
            engine,
            rule_engine,
            state_table,
            logger,
            api_handlers,
            config,
        })
    }

    pub async fn start(&self) -> Result<()> {
        self.logger.log_info("Starting Network Firewall...");
        
        // Initialize components
        self.engine.start().await?;
        
        // Start state table cleanup task
        let state_table = self.state_table.clone();
        tokio::spawn(async move {
            state_table.start_cleanup_task().await;
        });
        
        // Start API server if enabled
        if self.config.api.enabled {
            self.start_api_server().await?;
        }
        
        // Start packet capture
        self.start_packet_capture().await?;
        
        self.logger.log_info("Network Firewall started successfully");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        self.logger.log_info("Stopping Network Firewall...");
        
        self.engine.stop().await?;
        
        self.logger.log_info("Network Firewall stopped");
        Ok(())
    }

    async fn start_api_server(&self) -> Result<()> {
        use crate::api::routes::ApiRoutes;
        use std::collections::HashMap;
        use std::sync::Arc;
        
        let routes = Arc::new(ApiRoutes::new(self.api_handlers.clone()));
        let port = self.config.api.port;
        let bind_address = self.config.api.bind_address.clone();
        
        self.logger.log_info(&format!("Starting API server on {}:{}", bind_address, port));
        
        // Simple HTTP server implementation
        let listener = std::net::TcpListener::bind(format!("{}:{}", bind_address, port))?;
        
        loop {
            match listener.accept() {
                Ok((stream, addr)) => {
                    let routes = routes.clone();
                    let logger = self.logger.clone();
                    
                    tokio::spawn(async move {
                        Self::handle_connection(stream, addr, routes, logger).await;
                    });
                }
                Err(e) => {
                    self.logger.log_error(&format!("Failed to accept connection: {}", e));
                }
            }
        }
    }

    async fn start_packet_capture(&self) -> Result<()> {
        use crate::network::capture::CaptureManager;
        
        let mut capture_manager = CaptureManager::new();
        
        // Get the interface to monitor
        let interface_name = &self.config.network.interface;
        
        // Create packet handler
        let engine = self.engine.clone();
        let state_table = self.state_table.clone();
        let logger = self.logger.clone();
        
        let packet_handler = Arc::new(move |parsed_packet| {
            let packet = &parsed_packet.packet;
            
            // Process packet through firewall engine
            let action_result = futures::executor::block_on(engine.process_packet(packet));
            
            // Update state table
            futures::executor::block_on(state_table.process_packet(packet));
            
            // Log the action
            match action_result.action {
                crate::core::action::Action::Allow => {
                    logger.log_info(&format!("Allowed: {} -> {}", 
                        packet.source_ip, packet.dest_ip));
                }
                crate::core::action::Action::Deny => {
                    logger.log_warn(&format!("Denied: {} -> {}", 
                        packet.source_ip, packet.dest_ip));
                }
                crate::core::action::Action::Log => {
                    logger.log_info(&format!("Logged: {} -> {}", 
                        packet.source_ip, packet.dest_ip));
                }
                crate::core::action::Action::Drop => {
                    logger.log_warn(&format!("Dropped: {} -> {}", 
                        packet.source_ip, packet.dest_ip));
                }
            }
        });
        
        capture_manager.start_capture_on_interface(interface_name, packet_handler).await?;
        
        self.logger.log_info(&format!("Packet capture started on interface: {}", interface_name));
        Ok(())
    }

    async fn handle_connection(
        mut stream: std::net::TcpStream,
        addr: std::net::SocketAddr,
        routes: Arc<ApiRoutes>,
        logger: Arc<Logger>,
    ) {
        use std::io::{Read, Write};
        
        let mut buffer = [0; 8192];
        let request = match stream.read(&mut buffer) {
            Ok(size) => {
                String::from_utf8_lossy(&buffer[..size])
            }
            Err(e) => {
                logger.log_error(&format!("Failed to read from {}: {}", addr, e));
                return;
            }
        };

        // Parse HTTP request
        let lines: Vec<&str> = request.lines().collect();
        if lines.is_empty() {
            return;
        }

        let request_line = lines[0];
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        
        if parts.len() < 2 {
            return;
        }

        let method = parts[0];
        let path = parts[1];
        
        // Parse query parameters
        let (path_without_query, query) = if let Some(query_pos) = path.find('?') {
            (&path[..query_pos], Some(&path[query_pos + 1..]))
        } else {
            (path, None)
        };

        // Parse body for POST/PUT requests
        let body = if method == "POST" || method == "PUT" {
            if let Some(body_start) = request.find("\r\n\r\n") {
                let body_str = &request[body_start + 4..];
                serde_json::from_str(body_str).ok()
            } else {
                None
            }
        } else {
            None
        };

        // Parse query parameters
        let query_params = if let Some(query_str) = query {
            crate::api::routes::ApiRoutes::parse_query_string(query_str)
        } else {
            std::collections::HashMap::new()
        };

        // Handle the request
        let response = match routes.handle_request(method, path_without_query, query_params, body).await {
            Ok(data) => {
                crate::api::routes::create_success_response(data)
            }
            Err(error) => {
                crate::api::routes::create_error_response(error)
            }
        };

        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }

    pub async fn get_stats(&self) -> FirewallStats {
        self.engine.get_stats().await
    }

    pub async fn reload_rules(&self) -> Result<()> {
        self.logger.log_info("Reloading firewall rules...");
        
        let rule_loader = RuleLoader::new(self.config.rules.file_path.clone());
        let rule_set = rule_loader.load_rules().await?;
        
        // Update rule engine (would need mutable reference in real implementation)
        self.logger.log_info(&format!("Loaded {} rules", rule_set.rules.len()));
        
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct FirewallConfig {
    pub network: NetworkConfig,
    pub api: ApiConfig,
    pub state: StateConfig,
    pub rules: RulesConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub interface: String,
}

#[derive(Debug, Clone)]
pub struct ApiConfig {
    pub enabled: bool,
    pub port: u16,
    pub bind_address: String,
    pub cors_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct StateConfig {
    pub enabled: bool,
    pub connection_timeout: u64,
    pub max_connections: usize,
}

#[derive(Debug, Clone)]
pub struct RulesConfig {
    pub file_path: String,
    pub default_action: String,
    pub auto_reload: bool,
}

#[derive(Debug, Clone)]
pub struct LoggingConfig {
    pub enabled: bool,
    pub level: LogLevel,
    pub file_path: Option<String>,
    pub console_output: bool,
}

impl FirewallConfig {
    pub async fn load(config_path: &str) -> Result<Self> {
        let config_content = tokio::fs::read_to_string(config_path).await?;
        
        // Parse TOML config
        let config: toml::Value = toml::from_str(&config_content)?;
        
        let network_config = NetworkConfig {
            interface: config.get("firewall")
                .and_then(|f| f.get("interface"))
                .and_then(|v| v.as_str())
                .unwrap_or("eth0")
                .to_string(),
        };

        let api_config = ApiConfig {
            enabled: config.get("api")
                .and_then(|a| a.get("enabled"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            port: config.get("api")
                .and_then(|a| a.get("port"))
                .and_then(|v| v.as_integer())
                .unwrap_or(3000) as u16,
            bind_address: config.get("api")
                .and_then(|a| a.get("bind_address"))
                .and_then(|v| v.as_str())
                .unwrap_or("0.0.0.0")
                .to_string(),
            cors_enabled: config.get("api")
                .and_then(|a| a.get("cors_enabled"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
        };

        let state_config = StateConfig {
            enabled: config.get("state")
                .and_then(|s| s.get("stateful"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            connection_timeout: config.get("state")
                .and_then(|s| s.get("connection_timeout"))
                .and_then(|v| v.as_integer())
                .unwrap_or(300) as u64,
            max_connections: config.get("state")
                .and_then(|s| s.get("max_connections"))
                .and_then(|v| v.as_integer())
                .unwrap_or(10000) as usize,
        };

        let rules_config = RulesConfig {
            file_path: config.get("rules")
                .and_then(|r| r.get("rules_file"))
                .and_then(|v| v.as_str())
                .unwrap_or("configs/rules.json")
                .to_string(),
            default_action: config.get("rules")
                .and_then(|r| r.get("default_action"))
                .and_then(|v| v.as_str())
                .unwrap_or("deny")
                .to_string(),
            auto_reload: config.get("rules")
                .and_then(|r| r.get("auto_reload"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
        };

        let logging_config = LoggingConfig {
            enabled: config.get("firewall")
                .and_then(|f| f.get("logging"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            level: config.get("firewall")
                .and_then(|f| f.get("log_level"))
                .and_then(|v| v.as_str())
                .map(|s| LogLevel::from_str(s))
                .unwrap_or(LogLevel::Info),
            file_path: config.get("firewall")
                .and_then(|f| f.get("log_file"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            console_output: true,
        };

        Ok(Self {
            network: network_config,
            api: api_config,
            state: state_config,
            rules: rules_config,
            logging: logging_config,
        })
    }
}
