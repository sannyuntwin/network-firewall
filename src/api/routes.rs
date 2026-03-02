use crate::api::handlers::{ApiHandlers, ApiError};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

pub struct ApiRoutes {
    handlers: Arc<ApiHandlers>,
}

impl ApiRoutes {
    pub fn new(handlers: Arc<ApiHandlers>) -> Self {
        Self { handlers }
    }

    pub async fn handle_request(
        &self,
        method: &str,
        path: &str,
        query_params: HashMap<String, String>,
        body: Option<Value>,
    ) -> Result<Value, ApiError> {
        let path_parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();

        match (method, path_parts.as_slice()) {
            // API Root
            ("GET", []) => self.handlers.get_system_info().await,

            // Stats endpoints
            ("GET", ["api", "stats"]) => self.handlers.get_stats().await,

            // Rules endpoints
            ("GET", ["api", "rules"]) => self.handlers.get_rules().await,
            ("POST", ["api", "rules"]) => {
                let rule_data = body.ok_or_else(|| ApiError::BadRequest("Missing rule data".to_string()))?;
                self.handlers.add_rule(&rule_data).await
            }
            ("PUT", ["api", "rules", rule_id]) => {
                let rule_data = body.ok_or_else(|| ApiError::BadRequest("Missing rule data".to_string()))?;
                self.handlers.update_rule(rule_id, &rule_data).await
            }
            ("DELETE", ["api", "rules", rule_id]) => {
                self.handlers.delete_rule(rule_id).await
            }

            // Connections endpoints
            ("GET", ["api", "connections"]) => self.handlers.get_connections().await,

            // Interfaces endpoints
            ("GET", ["api", "interfaces"]) => self.handlers.get_interfaces().await,

            // Logs endpoints
            ("GET", ["api", "logs"]) => self.handlers.get_logs(&query_params).await,

            // System endpoints
            ("GET", ["api", "system"]) => self.handlers.get_system_info().await,

            // Health check
            ("GET", ["api", "health"]) => Ok(serde_json::json!({
                "success": true,
                "status": "healthy",
                "timestamp": chrono::Utc::now().to_rfc3339()
            })),

            // CORS preflight
            ("OPTIONS", _) => Ok(serde_json::json!({
                "success": true,
                "message": "CORS preflight successful"
            })),

            _ => Err(ApiError::NotFound("Endpoint not found".to_string())),
        }
    }

    pub fn parse_query_string(query: &str) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if query.is_empty() {
            return params;
        }

        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                params.insert(
                    url::percent_decode_str(key).unwrap_or_default(),
                    url::percent_decode_str(value).unwrap_or_default(),
                );
            }
        }
        
        params
    }

    pub fn extract_path_params(path: &str, pattern: &str) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        let path_parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        let pattern_parts: Vec<&str> = pattern.trim_start_matches('/').split('/').collect();
        
        for (path_part, pattern_part) in path_parts.iter().zip(pattern_parts.iter()) {
            if pattern_part.starts_with(':') {
                let param_name = pattern_part.trim_start_matches(':');
                params.insert(param_name.to_string(), path_part.to_string());
            }
        }
        
        params
    }
}

pub struct ResponseBuilder {
    status_code: u16,
    headers: HashMap<String, String>,
    body: String,
}

impl ResponseBuilder {
    pub fn new() -> Self {
        Self {
            status_code: 200,
            headers: HashMap::new(),
            body: String::new(),
        }
    }

    pub fn status(mut self, code: u16) -> Self {
        self.status_code = code;
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_string(), value.to_string());
        self
    }

    pub fn json(mut self, data: Value) -> Self {
        self.headers.insert("Content-Type".to_string(), "application/json".to_string());
        self.body = serde_json::to_string(&data).unwrap_or_default();
        self
    }

    pub fn cors(mut self) -> Self {
        self.headers.insert("Access-Control-Allow-Origin".to_string(), "*".to_string());
        self.headers.insert("Access-Control-Allow-Methods".to_string(), "GET, POST, PUT, DELETE, OPTIONS".to_string());
        self.headers.insert("Access-Control-Allow-Headers".to_string(), "Content-Type, Authorization".to_string());
        self
    }

    pub fn build(self) -> String {
        let status_text = match self.status_code {
            200 => "OK",
            201 => "Created",
            400 => "Bad Request",
            404 => "Not Found",
            409 => "Conflict",
            500 => "Internal Server Error",
            _ => "Unknown",
        };

        let mut response = format!("HTTP/1.1 {} {}\r\n", self.status_code, status_text);
        
        for (name, value) in self.headers {
            response.push_str(&format!("{}: {}\r\n", name, value));
        }
        
        response.push_str("\r\n");
        response.push_str(&self.body);
        
        response
    }
}

pub fn create_cors_response() -> String {
    ResponseBuilder::new()
        .status(200)
        .cors()
        .json(serde_json::json!({
            "success": true,
            "message": "CORS preflight successful"
        }))
        .build()
}

pub fn create_error_response(error: ApiError) -> String {
    let status_code = error.status_code();
    let error_json = error.error_response();
    
    ResponseBuilder::new()
        .status(status_code)
        .cors()
        .json(error_json)
        .build()
}

pub fn create_success_response(data: Value) -> String {
    ResponseBuilder::new()
        .status(200)
        .cors()
        .json(data)
        .build()
}

pub fn create_created_response(data: Value) -> String {
    ResponseBuilder::new()
        .status(201)
        .cors()
        .json(data)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_route_parsing() {
        let handlers = Arc::new(ApiHandlers::new(
            Arc::new(tokio::sync::RwLock::new(crate::core::engine::FirewallStats {
                active_connections: 0,
                total_packets_processed: 0,
                packets_allowed: 0,
                packets_denied: 0,
            })),
            Arc::new(tokio::sync::RwLock::new(Vec::new())),
            Arc::new(tokio::sync::RwLock::new(Vec::new())),
        ));

        let routes = ApiRoutes::new(handlers);
        
        // Test health endpoint
        let result = routes.handle_request("GET", "/api/health", HashMap::new(), None).await;
        assert!(result.is_ok());
        
        // Test unknown endpoint
        let result = routes.handle_request("GET", "/api/unknown", HashMap::new(), None).await;
        assert!(result.is_err());
    }

    #[test]
    fn test_query_parsing() {
        let query = "limit=10&level=info&filter=blocked";
        let params = ApiRoutes::parse_query_string(query);
        
        assert_eq!(params.get("limit"), Some("10"));
        assert_eq!(params.get("level"), Some("info"));
        assert_eq!(params.get("filter"), Some("blocked"));
    }

    #[test]
    fn test_path_params() {
        let path = "/api/rules/123";
        let pattern = "/api/rules/:id";
        let params = ApiRoutes::extract_path_params(path, pattern);
        
        assert_eq!(params.get("id"), Some("123"));
    }

    #[test]
    fn test_response_builder() {
        let response = ResponseBuilder::new()
            .status(200)
            .cors()
            .json(serde_json::json!({"message": "test"}))
            .build();
        
        assert!(response.contains("HTTP/1.1 200 OK"));
        assert!(response.contains("Access-Control-Allow-Origin: *"));
        assert!(response.contains("Content-Type: application/json"));
        assert!(response.contains("\"message\":\"test\""));
    }
}
