use network_firewall::{Firewall, Rule, RuleAction};
use std::sync::Arc;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    // Create a simple firewall with basic rules
    let firewall = Arc::new(Firewall::new("firewall.json")?);

    println!("Starting basic firewall example...");
    
    // Get initial stats
    let stats = firewall.get_stats().await;
    println!("Firewall started with {} rules", stats.rules_count);

    // Simulate running for a bit
    sleep(Duration::from_secs(5)).await;

    // Get final stats
    let final_stats = firewall.get_stats().await;
    println!("Firewall stats: {} rules active", final_stats.rules_count);

    Ok(())
}
