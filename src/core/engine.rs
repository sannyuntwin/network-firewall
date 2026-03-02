use crate::rules::{RuleEngine, RuleMatch};
use crate::state::StateTable;
use crate::packet::Packet;
use crate::action::{Action, ActionResult};
use crate::logging::logger::Logger;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct FirewallEngine {
    rule_engine: Arc<RuleEngine>,
    state_table: Arc<RwLock<StateTable>>,
    logger: Arc<Logger>,
    default_action: Action,
}

impl FirewallEngine {
    pub fn new(
        rule_engine: Arc<RuleEngine>,
        state_table: Arc<RwLock<StateTable>>,
        logger: Arc<Logger>,
        default_action: Action,
    ) -> Self {
        Self {
            rule_engine,
            state_table,
            logger,
            default_action,
        }
    }

    pub async fn process_packet(&self, packet: &Packet) -> ActionResult {
        // Log packet arrival
        self.logger.log_debug(&format!("Processing packet: {:?}", packet));

        // Check stateful inspection first
        if let Some(state_result) = self.check_stateful_rules(packet).await {
            return state_result;
        }

        // Evaluate firewall rules
        match self.rule_engine.evaluate(packet).await {
            RuleMatch::Match(action) => {
                self.logger.log_info(&format!("Rule matched: {:?}", action));
                ActionResult::new(action, "Rule matched".to_string())
            }
            RuleMatch::NoMatch(reason) => {
                self.logger.log_info(&format!("No rule matched: {}", reason));
                ActionResult::new(self.default_action.clone(), "Default action".to_string())
            }
        }
    }

    async fn check_stateful_rules(&self, packet: &Packet) -> Option<ActionResult> {
        let mut state_table = self.state_table.write().await;
        
        match state_table.check_connection(packet) {
            Some(allowed) => {
                if allowed {
                    Some(ActionResult::new(Action::Allow, "Established connection".to_string()))
                } else {
                    Some(ActionResult::new(Action::Deny, "Invalid state".to_string()))
                }
            }
            None => None,
        }
    }

    pub async fn start(&self) -> crate::errors::Result<()> {
        self.logger.log_info("Firewall engine starting...");
        
        // Initialize state table
        {
            let mut state_table = self.state_table.write().await;
            state_table.initialize().await?;
        }

        self.logger.log_info("Firewall engine started successfully");
        Ok(())
    }

    pub async fn stop(&self) -> crate::errors::Result<()> {
        self.logger.log_info("Firewall engine stopping...");
        
        // Cleanup state table
        {
            let mut state_table = self.state_table.write().await;
            state_table.cleanup().await?;
        }

        self.logger.log_info("Firewall engine stopped");
        Ok(())
    }

    pub async fn get_stats(&self) -> FirewallStats {
        let state_table = self.state_table.read().await;
        FirewallStats {
            active_connections: state_table.connection_count(),
            total_packets_processed: self.rule_engine.get_packets_processed(),
            packets_allowed: self.rule_engine.get_packets_allowed(),
            packets_denied: self.rule_engine.get_packets_denied(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FirewallStats {
    pub active_connections: usize,
    pub total_packets_processed: u64,
    pub packets_allowed: u64,
    pub packets_denied: u64,
}
