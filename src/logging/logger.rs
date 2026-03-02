use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }

    pub fn from_str(level: &str) -> Self {
        match level.to_uppercase().as_str() {
            "TRACE" => LogLevel::Trace,
            "DEBUG" => LogLevel::Debug,
            "INFO" => LogLevel::Info,
            "WARN" => LogLevel::Warn,
            "ERROR" => LogLevel::Error,
            _ => LogLevel::Info,
        }
    }

    pub fn should_log(&self, target_level: &LogLevel) -> bool {
        use std::cmp::Ordering;
        
        let level_order = match self {
            LogLevel::Trace => 0,
            LogLevel::Debug => 1,
            LogLevel::Info => 2,
            LogLevel::Warn => 3,
            LogLevel::Error => 4,
        };
        
        let target_order = match target_level {
            LogLevel::Trace => 0,
            LogLevel::Debug => 1,
            LogLevel::Info => 2,
            LogLevel::Warn => 3,
            LogLevel::Error => 4,
        };
        
        target_order >= level_order
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub message: String,
    pub module: Option<String>,
    pub source: Option<String>,
    pub details: Option<serde_json::Value>,
}

impl LogEntry {
    pub fn new(level: LogLevel, message: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            level,
            message,
            module: None,
            source: None,
            details: None,
        }
    }

    pub fn with_module(mut self, module: String) -> Self {
        self.module = Some(module);
        self
    }

    pub fn with_source(mut self, source: String) -> Self {
        self.source = Some(source);
        self
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

pub struct Logger {
    level: Mutex<LogLevel>,
    file_path: Option<String>,
    console_output: bool,
    file_handle: Mutex<Option<std::fs::File>>,
}

impl Logger {
    pub fn new(level: LogLevel, file_path: Option<String>, console_output: bool) -> Self {
        let file_handle = if let Some(path) = &file_path {
            match OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                Ok(file) => Some(file),
                Err(e) => {
                    eprintln!("Failed to open log file {}: {}", path, e);
                    None
                }
            }
        } else {
            None
        };

        Self {
            level: Mutex::new(level),
            file_path,
            console_output,
            file_handle: Mutex::new(file_handle),
        }
    }

    pub fn set_level(&self, level: LogLevel) {
        if let Ok(mut current_level) = self.level.lock() {
            *current_level = level;
        }
    }

    pub fn get_level(&self) -> LogLevel {
        self.level.lock().unwrap().clone()
    }

    pub fn log_trace(&self, message: &str) {
        self.log(LogLevel::Trace, message, None, None, None);
    }

    pub fn log_debug(&self, message: &str) {
        self.log(LogLevel::Debug, message, None, None, None);
    }

    pub fn log_info(&self, message: &str) {
        self.log(LogLevel::Info, message, None, None, None);
    }

    pub fn log_warn(&self, message: &str) {
        self.log(LogLevel::Warn, message, None, None, None);
    }

    pub fn log_error(&self, message: &str) {
        self.log(LogLevel::Error, message, None, None, None);
    }

    pub fn log_with_level(&self, level: LogLevel, message: &str) {
        self.log(level, message, None, None, None);
    }

    pub fn log_module(&self, level: LogLevel, message: &str, module: &str) {
        self.log(level, message, Some(module.to_string()), None, None);
    }

    pub fn log_packet(&self, level: LogLevel, message: &str, packet_info: &serde_json::Value) {
        self.log(level, message, Some("firewall".to_string()), None, Some(packet_info.clone()));
    }

    fn log(
        &self,
        level: LogLevel,
        message: &str,
        module: Option<String>,
        source: Option<String>,
        details: Option<serde_json::Value>,
    ) {
        let current_level = self.level.lock().unwrap();
        
        if !current_level.should_log(&level) {
            return;
        }

        let entry = LogEntry::new(level.clone(), message.to_string())
            .with_module(module.unwrap_or_default())
            .with_source(source.unwrap_or_default())
            .with_details(details.unwrap_or(serde_json::Value::Null));

        let formatted_message = self.format_log_entry(&entry);

        // Console output
        if self.console_output {
            println!("{}", formatted_message);
        }

        // File output
        if let Some(ref file_path) = self.file_path {
            if let Ok(mut file_handle) = self.file_handle.lock() {
                if let Some(ref mut file) = *file_handle {
                    let _ = writeln!(file, "{}", formatted_message);
                    let _ = file.flush();
                } else {
                    // Try to reopen file
                    if let Ok(reopened_file) = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(file_path)
                    {
                        let _ = writeln!(reopened_file, "{}", formatted_message);
                        let _ = reopened_file.flush();
                        *file_handle = Some(reopened_file);
                    }
                }
            }
        }
    }

    fn format_log_entry(&self, entry: &LogEntry) -> String {
        let timestamp = entry.timestamp.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
        let level = entry.level.as_str();
        
        let mut formatted = format!("[{}] [{}] {}", timestamp, level, entry.message);
        
        if let Some(ref module) = entry.module {
            formatted = format!("{} [{}]", formatted, module);
        }
        
        if let Some(ref source) = entry.source {
            formatted = format!("{} [{}]", formatted, source);
        }
        
        if let Some(ref details) = entry.details {
            if !details.is_null() {
                if let Ok(details_str) = serde_json::to_string(details) {
                    formatted = format!("{} {}", formatted, details_str);
                }
            }
        }
        
        formatted
    }

    pub async fn get_logs(&self, limit: Option<usize>, level_filter: Option<LogLevel>) -> crate::errors::Result<Vec<LogEntry>> {
        // In a real implementation, this would read from the log file or database
        // For now, return some sample logs
        let sample_logs = vec![
            LogEntry::new(LogLevel::Info, "Firewall started".to_string())
                .with_module("system".to_string()),
            LogEntry::new(LogLevel::Info, "Packet processed: 192.168.1.1 -> 192.168.1.2:80".to_string())
                .with_module("firewall".to_string())
                .with_details(serde_json::json!({
                    "source_ip": "192.168.1.1",
                    "dest_ip": "192.168.1.2",
                    "port": 80,
                    "action": "allow"
                })),
            LogEntry::new(LogLevel::Warn, "Suspicious activity detected".to_string())
                .with_module("security".to_string()),
        ];

        let filtered_logs: Vec<LogEntry> = sample_logs
            .into_iter()
            .filter(|log| {
                if let Some(ref filter_level) = level_filter {
                    filter_level.should_log(&log.level)
                } else {
                    true
                }
            })
            .take(limit.unwrap_or(100))
            .collect();

        Ok(filtered_logs)
    }

    pub async fn search_logs(&self, query: &str, limit: Option<usize>) -> crate::errors::Result<Vec<LogEntry>> {
        let all_logs = self.get_logs(None, None).await?;
        
        let search_results: Vec<LogEntry> = all_logs
            .into_iter()
            .filter(|log| {
                log.message.to_lowercase().contains(&query.to_lowercase()) ||
                log.module.as_ref().map_or(false, |m| m.to_lowercase().contains(&query.to_lowercase()))
            })
            .take(limit.unwrap_or(100))
            .collect();

        Ok(search_results)
    }

    pub fn get_log_stats(&self) -> LogStats {
        // In a real implementation, this would analyze the log file
        LogStats {
            total_entries: 1000,
            entries_by_level: {
                let mut map = std::collections::HashMap::new();
                map.insert(LogLevel::Info, 800);
                map.insert(LogLevel::Warn, 150);
                map.insert(LogLevel::Error, 50);
                map
            },
            file_size: 1024 * 1024, // 1MB
            last_updated: Utc::now(),
        }
    }

    pub fn rotate_logs(&self) -> crate::errors::Result<()> {
        if let Some(ref file_path) = self.file_path {
            let rotated_path = format!("{}.old", file_path);
            std::fs::rename(file_path, &rotated_path)?;
            
            // Create new log file
            if let Ok(mut file_handle) = self.file_handle.lock() {
                *file_handle = Some(OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(file_path)?);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogStats {
    pub total_entries: u64,
    pub entries_by_level: std::collections::HashMap<LogLevel, u64>,
    pub file_size: u64,
    pub last_updated: DateTime<Utc>,
}

impl Default for Logger {
    fn default() -> Self {
        Self::new(LogLevel::Info, None, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_level_conversion() {
        assert_eq!(LogLevel::from_str("INFO"), LogLevel::Info);
        assert_eq!(LogLevel::from_str("error"), LogLevel::Error);
        assert_eq!(LogLevel::from_str("invalid"), LogLevel::Info);
    }

    #[test]
    fn test_log_level_filtering() {
        let info_level = LogLevel::Info;
        
        assert!(info_level.should_log(&LogLevel::Error));
        assert!(info_level.should_log(&LogLevel::Warn));
        assert!(info_level.should_log(&LogLevel::Info));
        assert!(!info_level.should_log(&LogLevel::Debug));
        assert!(!info_level.should_log(&LogLevel::Trace));
    }

    #[test]
    fn test_log_entry_creation() {
        let entry = LogEntry::new(LogLevel::Info, "Test message".to_string())
            .with_module("test".to_string())
            .with_source("test_source".to_string());
        
        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.message, "Test message");
        assert_eq!(entry.module, Some("test".to_string()));
        assert_eq!(entry.source, Some("test_source".to_string()));
    }

    #[tokio::test]
    async fn test_log_search() {
        let logger = Logger::new(LogLevel::Info, None, false);
        let results = logger.search_logs("firewall", Some(10)).await.unwrap();
        
        assert!(!results.is_empty());
        assert!(results.iter().all(|log| log.message.to_lowercase().contains("firewall")));
    }
}
