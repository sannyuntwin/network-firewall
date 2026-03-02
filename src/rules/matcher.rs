use crate::rules::rule::{Rule, RuleAction};
use crate::core::packet::Packet;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone)]
pub enum RuleMatch {
    Match(RuleAction),
    NoMatch(String),
}

pub struct RuleMatcher {
    rules: Vec<Rule>,
    packets_processed: AtomicU64,
    packets_allowed: AtomicU64,
    packets_denied: AtomicU64,
}

impl RuleMatcher {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            packets_processed: AtomicU64::new(0),
            packets_allowed: AtomicU64::new(0),
            packets_denied: AtomicU64::new(0),
        }
    }

    pub fn with_rules(mut self, rules: Vec<Rule>) -> Self {
        // Sort rules by priority (lower number = higher priority)
        let mut sorted_rules = rules;
        sorted_rules.sort_by_key(|r| r.priority);
        self.rules = sorted_rules;
        self
    }

    pub async fn evaluate(&self, packet: &Packet) -> RuleMatch {
        self.packets_processed.fetch_add(1, Ordering::Relaxed);

        for rule in &self.rules {
            if rule.matches_packet(packet) {
                // Increment rule hits (would need mutable reference in real implementation)
                // For now, we'll just track the action
                
                let action = match rule.action {
                    RuleAction::Allow => {
                        self.packets_allowed.fetch_add(1, Ordering::Relaxed);
                        RuleMatch::Match(RuleAction::Allow)
                    }
                    RuleAction::Deny => {
                        self.packets_denied.fetch_add(1, Ordering::Relaxed);
                        RuleMatch::Match(RuleAction::Deny)
                    }
                    RuleAction::Log => {
                        RuleMatch::Match(RuleAction::Log)
                    }
                };

                return action;
            }
        }

        RuleMatch::NoMatch("No matching rule found".to_string())
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.rules.push(rule);
        self.rules.sort_by_key(|r| r.priority);
    }

    pub fn remove_rule(&mut self, rule_id: &str) -> Option<Rule> {
        if let Some(pos) = self.rules.iter().position(|r| r.id == rule_id) {
            Some(self.rules.remove(pos))
        } else {
            None
        }
    }

    pub fn update_rule(&mut self, rule_id: &str, updated_rule: Rule) -> bool {
        if let Some(pos) = self.rules.iter().position(|r| r.id == rule_id) {
            self.rules[pos] = updated_rule;
            self.rules.sort_by_key(|r| r.priority);
            true
        } else {
            false
        }
    }

    pub fn get_rules(&self) -> &Vec<Rule> {
        &self.rules
    }

    pub fn get_rule(&self, rule_id: &str) -> Option<&Rule> {
        self.rules.iter().find(|r| r.id == rule_id)
    }

    pub fn get_rules_count(&self) -> usize {
        self.rules.len()
    }

    pub fn get_enabled_rules_count(&self) -> usize {
        self.rules.iter().filter(|r| r.enabled).count()
    }

    pub fn get_packets_processed(&self) -> u64 {
        self.packets_processed.load(Ordering::Relaxed)
    }

    pub fn get_packets_allowed(&self) -> u64 {
        self.packets_allowed.load(Ordering::Relaxed)
    }

    pub fn get_packets_denied(&self) -> u64 {
        self.packets_denied.load(Ordering::Relaxed)
    }

    pub fn reset_stats(&self) {
        self.packets_processed.store(0, Ordering::Relaxed);
        self.packets_allowed.store(0, Ordering::Relaxed);
        self.packets_denied.store(0, Ordering::Relaxed);
    }

    pub fn validate_rules(&self) -> Vec<String> {
        let mut errors = Vec::new();
        let mut rule_ids = std::collections::HashSet::new();

        for (index, rule) in self.rules.iter().enumerate() {
            // Check for duplicate rule IDs
            if rule_ids.contains(&rule.id) {
                errors.push(format!("Duplicate rule ID '{}' at index {}", rule.id, index));
            }
            rule_ids.insert(&rule.id);

            // Validate rule ID format
            if rule.id.is_empty() {
                errors.push(format!("Empty rule ID at index {}", index));
            }

            // Validate rule name
            if rule.name.is_empty() {
                errors.push(format!("Empty rule name for rule '{}' at index {}", rule.id, index));
            }

            // Validate priority
            if rule.priority == 0 {
                errors.push(format!("Invalid priority (0) for rule '{}' at index {}", rule.id, index));
            }

            // Validate conditions
            self.validate_rule_conditions(rule, index, &mut errors);
        }

        errors
    }

    fn validate_rule_conditions(&self, rule: &Rule, index: usize, errors: &mut Vec<String>) {
        let conditions = &rule.conditions;

        // Validate IP addresses
        if let Some(ref source_ips) = conditions.source_ip {
            self.validate_ip_conditions(source_ips, "source_ip", &rule.id, index, errors);
        }

        if let Some(ref dest_ips) = conditions.dest_ip {
            self.validate_ip_conditions(dest_ips, "dest_ip", &rule.id, index, errors);
        }

        // Validate ports
        if let Some(ref source_ports) = conditions.source_port {
            self.validate_port_conditions(source_ports, "source_port", &rule.id, index, errors);
        }

        if let Some(ref dest_ports) = conditions.dest_port {
            self.validate_port_conditions(dest_ports, "dest_port", &rule.id, index, errors);
        }

        // Validate protocol
        if let Some(ref protocols) = conditions.protocol {
            self.validate_protocol_conditions(protocols, &rule.id, index, errors);
        }

        // Validate state
        if let Some(ref states) = conditions.state {
            self.validate_state_conditions(states, &rule.id, index, errors);
        }
    }

    fn validate_ip_conditions(
        &self,
        _condition: &crate::rules::rule::ConditionValue<String>,
        field_name: &str,
        rule_id: &str,
        index: usize,
        errors: &mut Vec<String>,
    ) {
        // In a real implementation, you would validate IP address format
        // For now, we'll just check if the field exists
    }

    fn validate_port_conditions(
        &self,
        _condition: &crate::rules::rule::ConditionValue<u16>,
        field_name: &str,
        rule_id: &str,
        index: usize,
        errors: &mut Vec<String>,
    ) {
        // In a real implementation, you would validate port ranges
        // For now, we'll just check if the field exists
    }

    fn validate_protocol_conditions(
        &self,
        _condition: &crate::rules::rule::ConditionValue<String>,
        rule_id: &str,
        index: usize,
        errors: &mut Vec<String>,
    ) {
        // In a real implementation, you would validate protocol names
        // For now, we'll just check if the field exists
    }

    fn validate_state_conditions(
        &self,
        _condition: &crate::rules::rule::ConditionValue<String>,
        rule_id: &str,
        index: usize,
        errors: &mut Vec<String>,
    ) {
        // In a real implementation, you would validate state values
        // For now, we'll just check if the field exists
    }
}

impl Default for RuleMatcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::rule::{Rule, RuleCondition, RuleAction};
    use crate::core::packet::Packet;
    use std::net::IpAddr;

    #[tokio::test]
    async fn test_rule_evaluation() {
        let mut matcher = RuleMatcher::new();
        
        let rule = Rule::new(
            "test_rule".to_string(),
            "Test Rule".to_string(),
            RuleAction::Allow,
            10,
        );
        
        matcher.add_rule(rule);
        
        let packet = Packet::new(
            IpAddr::V4("192.168.1.1".parse().unwrap()),
            IpAddr::V4("192.168.1.2".parse().unwrap()),
            80,
            8080,
            crate::core::packet::Protocol::TCP,
        );
        
        let result = matcher.evaluate(&packet).await;
        
        match result {
            RuleMatch::Match(action) => assert_eq!(action, RuleAction::Allow),
            RuleMatch::NoMatch(_) => panic!("Expected rule to match"),
        }
    }
}
