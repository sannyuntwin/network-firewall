use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub action: RuleAction,
    pub enabled: bool,
    pub priority: u32,
    pub conditions: RuleCondition,
    pub description: Option<String>,
    pub created_at: String,
    pub hits: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuleAction {
    Allow,
    Deny,
    Log,
}

impl From<RuleAction> for crate::core::action::Action {
    fn from(rule_action: RuleAction) -> Self {
        match rule_action {
            RuleAction::Allow => crate::core::action::Action::Allow,
            RuleAction::Deny => crate::core::action::Action::Deny,
            RuleAction::Log => crate::core::action::Action::Log,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleCondition {
    pub source_ip: Option<ConditionValue<String>>,
    pub dest_ip: Option<ConditionValue<String>>,
    pub source_port: Option<ConditionValue<u16>>,
    pub dest_port: Option<ConditionValue<u16>>,
    pub protocol: Option<ConditionValue<String>>,
    pub state: Option<ConditionValue<String>>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConditionValue<T> {
    Single(T),
    Multiple(Vec<T>),
}

impl<T> ConditionValue<T> {
    pub fn matches(&self, value: &T) -> bool
    where
        T: PartialEq + Clone,
    {
        match self {
            ConditionValue::Single(expected) => expected == value,
            ConditionValue::Multiple(expected_values) => expected_values.contains(value),
        }
    }

    pub fn contains(&self, value: &T) -> bool
    where
        T: std::fmt::Display + PartialOrd + Clone,
    {
        match self {
            ConditionValue::Single(expected) => {
                // Handle IP range matching
                if let (Ok(ip_value), Ok(expected_ip)) = (
                    value.to_string().parse::<std::net::IpAddr>(),
                    expected.to_string().parse::<std::net::IpAddr>(),
                ) {
                    self.ip_in_range(&ip_value, &expected_ip)
                } else {
                    expected.to_string() == value.to_string()
                }
            }
            ConditionValue::Multiple(expected_values) => {
                expected_values.iter().any(|expected| {
                    if let (Ok(ip_value), Ok(expected_ip)) = (
                        value.to_string().parse::<std::net::IpAddr>(),
                        expected.to_string().parse::<std::net::IpAddr>(),
                    ) {
                        self.ip_in_range(&ip_value, &expected_ip)
                    } else {
                        expected.to_string() == value.to_string()
                    }
                })
            }
        }
    }

    fn ip_in_range(&self, ip: &IpAddr, expected: &IpAddr) -> bool {
        match (ip, expected) {
            (IpAddr::V4(ipv4), IpAddr::V4(expected_ipv4)) => {
                // Simple exact match for now, could be extended to CIDR ranges
                ipv4 == expected_ipv4
            }
            (IpAddr::V6(ipv6), IpAddr::V6(expected_ipv6)) => {
                // Simple exact match for now
                ipv6 == expected_ipv6
            }
            _ => false,
        }
    }
}

impl Rule {
    pub fn new(
        id: String,
        name: String,
        action: RuleAction,
        priority: u32,
    ) -> Self {
        Self {
            id,
            name,
            action,
            enabled: true,
            priority,
            conditions: RuleCondition::default(),
            description: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            hits: 0,
        }
    }

    pub fn with_condition(mut self, condition: RuleCondition) -> Self {
        self.conditions = condition;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_priority(mut self, priority: u32) -> Self {
        self.priority = priority;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn increment_hits(&mut self) {
        self.hits += 1;
    }

    pub fn matches_packet(&self, packet: &crate::core::packet::Packet) -> bool {
        if !self.enabled {
            return false;
        }

        // Check source IP
        if let Some(ref source_ip) = self.conditions.source_ip {
            if !source_ip.contains(&packet.source_ip.to_string()) {
                return false;
            }
        }

        // Check destination IP
        if let Some(ref dest_ip) = self.conditions.dest_ip {
            if !dest_ip.contains(&packet.dest_ip.to_string()) {
                return false;
            }
        }

        // Check source port
        if let Some(ref source_port) = self.conditions.source_port {
            if !source_port.matches(&packet.source_port) {
                return false;
            }
        }

        // Check destination port
        if let Some(ref dest_port) = self.conditions.dest_port {
            if !dest_port.matches(&packet.dest_port) {
                return false;
            }
        }

        // Check protocol
        if let Some(ref protocol) = self.conditions.protocol {
            let protocol_str = format!("{:?}", packet.protocol);
            if !protocol.matches(&protocol_str) {
                return false;
            }
        }

        // Check state
        if let Some(ref state) = self.conditions.state {
            let packet_state = if packet.is_new_connection() {
                "new".to_string()
            } else if packet.is_established() {
                "established".to_string()
            } else {
                "unknown".to_string()
            };
            
            if !state.matches(&packet_state) {
                return false;
            }
        }

        true
    }
}

impl Default for RuleCondition {
    fn default() -> Self {
        Self {
            source_ip: None,
            dest_ip: None,
            source_port: None,
            dest_port: None,
            protocol: None,
            state: None,
            description: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSet {
    pub rules: Vec<Rule>,
    pub metadata: RuleSetMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSetMetadata {
    pub version: String,
    pub last_modified: String,
    pub total_rules: usize,
}

impl RuleSet {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            metadata: RuleSetMetadata {
                version: "1.0".to_string(),
                last_modified: chrono::Utc::now().to_rfc3339(),
                total_rules: 0,
            },
        }
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.rules.push(rule);
        self.metadata.total_rules = self.rules.len();
        self.metadata.last_modified = chrono::Utc::now().to_rfc3339();
    }

    pub fn remove_rule(&mut self, rule_id: &str) -> Option<Rule> {
        if let Some(pos) = self.rules.iter().position(|r| r.id == rule_id) {
            let rule = self.rules.remove(pos);
            self.metadata.total_rules = self.rules.len();
            self.metadata.last_modified = chrono::Utc::now().to_rfc3339();
            Some(rule)
        } else {
            None
        }
    }

    pub fn get_rule(&self, rule_id: &str) -> Option<&Rule> {
        self.rules.iter().find(|r| r.id == rule_id)
    }

    pub fn get_rule_mut(&mut self, rule_id: &str) -> Option<&mut Rule> {
        self.rules.iter_mut().find(|r| r.id == rule_id)
    }

    pub fn sort_by_priority(&mut self) {
        self.rules.sort_by_key(|r| r.priority);
    }
}
