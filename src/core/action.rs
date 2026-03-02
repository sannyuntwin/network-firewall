use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Allow,
    Deny,
    Log,
    Drop,
}

impl Action {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Action::Allow)
    }

    pub fn is_denied(&self) -> bool {
        matches!(self, Action::Deny | Action::Drop)
    }

    pub fn requires_logging(&self) -> bool {
        matches!(self, Action::Log | Action::Deny | Action::Drop)
    }
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub action: Action,
    pub reason: String,
    pub rule_id: Option<String>,
    pub timestamp: u64,
}

impl ActionResult {
    pub fn new(action: Action, reason: String) -> Self {
        Self {
            action,
            reason,
            rule_id: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn with_rule(mut self, rule_id: String) -> Self {
        self.rule_id = Some(rule_id);
        self
    }

    pub fn allow(reason: &str) -> Self {
        Self::new(Action::Allow, reason.to_string())
    }

    pub fn deny(reason: &str) -> Self {
        Self::new(Action::Deny, reason.to_string())
    }

    pub fn log(reason: &str) -> Self {
        Self::new(Action::Log, reason.to_string())
    }

    pub fn drop(reason: &str) -> Self {
        Self::new(Action::Drop, reason.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionLog {
    pub id: String,
    pub action: Action,
    pub reason: String,
    pub rule_id: Option<String>,
    pub timestamp: u64,
    pub packet_info: PacketInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketInfo {
    pub source_ip: String,
    pub dest_ip: String,
    pub source_port: u16,
    pub dest_port: u16,
    pub protocol: String,
    pub interface: String,
}

impl From<&crate::core::packet::Packet> for PacketInfo {
    fn from(packet: &crate::core::packet::Packet) -> Self {
        Self {
            source_ip: packet.source_ip.to_string(),
            dest_ip: packet.dest_ip.to_string(),
            source_port: packet.source_port,
            dest_port: packet.dest_port,
            protocol: format!("{:?}", packet.protocol),
            interface: packet.interface.clone(),
        }
    }
}
