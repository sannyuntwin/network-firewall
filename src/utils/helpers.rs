use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use serde_json::Value;
use chrono::{DateTime, Utc};

pub struct NetworkUtils;

impl NetworkUtils {
    pub fn parse_ip_address(ip_str: &str) -> Result<IpAddr, String> {
        match ip_str.parse::<IpAddr>() {
            Ok(ip) => Ok(ip),
            Err(_) => Err(format!("Invalid IP address: {}", ip_str)),
        }
    }

    pub fn is_private_ip(ip: &IpAddr) -> bool {
        match ip {
            IpAddr::V4(ipv4) => Self::is_private_ipv4(ipv4),
            IpAddr::V6(ipv6) => Self::is_private_ipv6(ipv6),
        }
    }

    fn is_private_ipv4(ip: &Ipv4Addr) -> bool {
        let octets = ip.octets();
        
        // 10.0.0.0/8
        if octets[0] == 10 {
            return true;
        }
        
        // 172.16.0.0/12
        if octets[0] == 172 && (octets[1] >= 16 && octets[1] <= 31) {
            return true;
        }
        
        // 192.168.0.0/16
        if octets[0] == 192 && octets[1] == 168 {
            return true;
        }
        
        // 127.0.0.0/8 (loopback)
        if octets[0] == 127 {
            return true;
        }
        
        false
    }

    fn is_private_ipv6(ip: &Ipv6Addr) -> bool {
        // ::1 (loopback)
        if ip.is_loopback() {
            return true;
        }
        
        // fc00::/7 (unique local)
        if ip.segments()[0] >= 0xfc00 {
            return true;
        }
        
        // fe80::/10 (link-local)
        if ip.segments()[0] >= 0xfe80 && ip.segments()[0] <= 0xfebf {
            return true;
        }
        
        false
    }

    pub fn ip_to_string(ip: &IpAddr) -> String {
        ip.to_string()
    }

    pub fn get_network_class(ip: &Ipv4Addr) -> &'static str {
        let octets = ip.octets();
        
        match octets[0] {
            0..=126 => {
                match octets[0] {
                    10 => "Class A Private",
                    127 => "Loopback",
                    _ => "Class A",
                }
            }
            128..=191 => "Class B",
            192..=223 => {
                if octets[0] == 192 && octets[1] == 168 {
                    "Class C Private"
                } else {
                    "Class C"
                }
            }
            224..=239 => "Class D (Multicast)",
            240..=255 => "Class E (Reserved)",
            _ => "Unknown",
        }
    }

    pub fn calculate_subnet_mask(prefix_length: u8) -> Ipv4Addr {
        let mask: u32 = if prefix_length == 0 {
            0
        } else {
            !((1 << (32 - prefix_length)) - 1)
        };
        
        Ipv4Addr::from(mask)
    }

    pub fn ip_in_network(ip: &Ipv4Addr, network: &Ipv4Addr, prefix_length: u8) -> bool {
        let ip_u32 = u32::from_be_bytes(ip.octets());
        let network_u32 = u32::from_be_bytes(network.octets());
        let mask = Self::calculate_subnet_mask(prefix_length);
        let mask_u32 = u32::from_be_bytes(mask.octets());
        
        (ip_u32 & mask_u32) == (network_u32 & mask_u32)
    }

    pub fn get_port_range_name(port: u16) -> &'static str {
        match port {
            20..=21 => "FTP",
            22 => "SSH",
            23 => "Telnet",
            25 => "SMTP",
            53 => "DNS",
            67..=68 => "DHCP",
            80 => "HTTP",
            110 => "POP3",
            143 => "IMAP",
            443 => "HTTPS",
            993 => "IMAPS",
            995 => "POP3S",
            3389 => "RDP",
            5432 => "PostgreSQL",
            3306 => "MySQL",
            6379 => "Redis",
            27017 => "MongoDB",
            _ => "Unknown",
        }
    }

    pub fn is_common_port(port: u16) -> bool {
        matches!(port, 
            20 | 21 | 22 | 23 | 25 | 53 | 67 | 68 | 80 | 110 | 143 | 443 | 993 | 995 | 3389
        )
    }

    pub fn is_suspicious_port(port: u16) -> bool {
        matches!(port,
            1337 | 31337 | 12345 | 54321 | 4444 | 5555 | 6666 | 7777 | 9999
        )
    }
}

pub struct TimeUtils;

impl TimeUtils {
    pub fn format_duration(seconds: u64) -> String {
        if seconds < 60 {
            format!("{}s", seconds)
        } else if seconds < 3600 {
            let minutes = seconds / 60;
            let remaining_seconds = seconds % 60;
            format!("{}m {}s", minutes, remaining_seconds)
        } else if seconds < 86400 {
            let hours = seconds / 3600;
            let remaining_minutes = (seconds % 3600) / 60;
            format!("{}h {}m", hours, remaining_minutes)
        } else {
            let days = seconds / 86400;
            let remaining_hours = (seconds % 86400) / 3600;
            format!("{}d {}h", days, remaining_hours)
        }
    }

    pub fn format_bytes(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;
        
        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }
        
        if unit_index == 0 {
            format!("{} {}", bytes, UNITS[unit_index])
        } else {
            format!("{:.2} {}", size, UNITS[unit_index])
        }
    }

    pub fn format_bandwidth(bps: f64) -> String {
        const UNITS: &[&str] = &["bps", "Kbps", "Mbps", "Gbps"];
        let mut speed = bps;
        let mut unit_index = 0;
        
        while speed >= 1000.0 && unit_index < UNITS.len() - 1 {
            speed /= 1000.0;
            unit_index += 1;
        }
        
        if unit_index == 0 {
            format!("{:.0} {}", speed, UNITS[unit_index])
        } else {
            format!("{:.2} {}", speed, UNITS[unit_index])
        }
    }

    pub fn parse_duration(duration_str: &str) -> Result<u64, String> {
        let duration_str = duration_str.trim().to_lowercase();
        
        if duration_str.ends_with('s') {
            let seconds = duration_str.trim_end_matches('s')
                .parse::<u64>()
                .map_err(|_| "Invalid seconds format".to_string())?;
            Ok(seconds)
        } else if duration_str.ends_with('m') {
            let minutes = duration_str.trim_end_matches('m')
                .parse::<u64>()
                .map_err(|_| "Invalid minutes format".to_string())?;
            Ok(minutes * 60)
        } else if duration_str.ends_with('h') {
            let hours = duration_str.trim_end_matches('h')
                .parse::<u64>()
                .map_err(|_| "Invalid hours format".to_string())?;
            Ok(hours * 3600)
        } else {
            Err("Invalid duration format. Use s, m, or h suffix".to_string())
        }
    }

    pub fn now_timestamp() -> u64 {
        Utc::now().timestamp() as u64
    }

    pub fn timestamp_to_datetime(timestamp: u64) -> DateTime<Utc> {
        DateTime::from_timestamp(timestamp as i64, 0)
            .unwrap_or_else(|| Utc::now())
    }
}

pub struct JsonUtils;

impl JsonUtils {
    pub fn safe_get_string(value: &Value, key: &str) -> Option<String> {
        value.get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }

    pub fn safe_get_number(value: &Value, key: &str) -> Option<f64> {
        value.get(key)
            .and_then(|v| v.as_f64())
    }

    pub fn safe_get_bool(value: &Value, key: &str) -> Option<bool> {
        value.get(key)
            .and_then(|v| v.as_bool())
    }

    pub fn safe_get_array(value: &Value, key: &str) -> Option<&Vec<Value>> {
        value.get(key)
            .and_then(|v| v.as_array())
    }

    pub fn safe_get_object(value: &Value, key: &str) -> Option<&serde_json::Map<String, Value>> {
        value.get(key)
            .and_then(|v| v.as_object())
    }

    pub fn merge_objects(obj1: &Value, obj2: &Value) -> Value {
        if let (Some(map1), Some(map2)) = (obj1.as_object(), obj2.as_object()) {
            let mut merged = map1.clone();
            for (key, value) in map2 {
                merged.insert(key.clone(), value.clone());
            }
            Value::Object(merged)
        } else {
            obj1.clone()
        }
    }
}

pub struct ValidationUtils;

impl ValidationUtils {
    pub fn is_valid_port(port: u16) -> bool {
        port > 0 && port <= 65535
    }

    pub fn is_valid_ip(ip_str: &str) -> bool {
        ip_str.parse::<IpAddr>().is_ok()
    }

    pub fn is_valid_hostname(hostname: &str) -> bool {
        if hostname.is_empty() || hostname.len() > 253 {
            return false;
        }
        
        // Basic hostname validation
        !hostname.chars().any(|c| {
            c.is_whitespace() || c == '/' || c == '\\'
        })
    }

    pub fn sanitize_string(input: &str) -> String {
        input
            .chars()
            .filter(|c| c.is_ascii() && !c.is_control())
            .collect()
    }

    pub fn validate_rule_name(name: &str) -> Result<(), String> {
        if name.is_empty() {
            return Err("Rule name cannot be empty".to_string());
        }
        
        if name.len() > 100 {
            return Err("Rule name too long (max 100 characters)".to_string());
        }
        
        if name.chars().any(|c| c.is_control()) {
            return Err("Rule name contains invalid characters".to_string());
        }
        
        Ok(())
    }

    pub fn validate_rule_priority(priority: u32) -> Result<(), String> {
        if priority == 0 {
            return Err("Priority cannot be 0".to_string());
        }
        
        if priority > 10000 {
            return Err("Priority too high (max 10000)".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_parsing() {
        assert!(NetworkUtils::parse_ip_address("192.168.1.1").is_ok());
        assert!(NetworkUtils::parse_ip_address("invalid.ip").is_err());
    }

    #[test]
    fn test_private_ip_detection() {
        let private_ip = "192.168.1.1".parse().unwrap();
        let public_ip = "8.8.8.8".parse().unwrap();
        
        assert!(NetworkUtils::is_private_ip(&private_ip));
        assert!(!NetworkUtils::is_private_ip(&public_ip));
    }

    #[test]
    fn test_port_classification() {
        assert_eq!(NetworkUtils::get_port_range_name(80), "HTTP");
        assert_eq!(NetworkUtils::get_port_range_name(22), "SSH");
        assert_eq!(NetworkUtils::get_port_range_name(9999), "Unknown");
    }

    #[test]
    fn test_duration_formatting() {
        assert_eq!(TimeUtils::format_duration(45), "45s");
        assert_eq!(TimeUtils::format_duration(125), "2m 5s");
        assert_eq!(TimeUtils::format_duration(3661), "1h 1m");
    }

    #[test]
    fn test_byte_formatting() {
        assert_eq!(TimeUtils::format_bytes(1024), "1 KB");
        assert_eq!(TimeUtils::format_bytes(1536), "1.5 KB");
        assert_eq!(TimeUtils::format_bytes(1024 * 1024), "1 MB");
    }

    #[test]
    fn test_json_utils() {
        let json = serde_json::json!({
            "name": "test",
            "value": 42,
            "enabled": true
        });
        
        assert_eq!(JsonUtils::safe_get_string(&json, "name"), Some("test".to_string()));
        assert_eq!(JsonUtils::safe_get_number(&json, "value"), Some(42.0));
        assert_eq!(JsonUtils::safe_get_bool(&json, "enabled"), Some(true));
        assert_eq!(JsonUtils::safe_get_string(&json, "missing"), None);
    }

    #[test]
    fn test_validation_utils() {
        assert!(ValidationUtils::is_valid_port(80));
        assert!(!ValidationUtils::is_valid_port(0));
        assert!(!ValidationUtils::is_valid_port(65536));
        
        assert!(ValidationUtils::is_valid_ip("192.168.1.1"));
        assert!(!ValidationUtils::is_valid_ip("256.256.256.256"));
        
        assert!(ValidationUtils::validate_rule_name("Test Rule").is_ok());
        assert!(ValidationUtils::validate_rule_name("").is_err());
    }
}
