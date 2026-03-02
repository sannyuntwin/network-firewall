use network_firewall::{Firewall, Rule, RuleAction};
use network_firewall::packet::PacketInfo;
use std::net::{IpAddr, Ipv4Addr};

#[tokio::test]
async fn test_firewall_initialization() {
    let firewall = Firewall::new("firewall.json");
    assert!(firewall.is_ok());
}

#[tokio::test]
async fn test_rule_engine() {
    let rules = vec![
        Rule {
            name: "Block specific IP".to_string(),
            action: RuleAction::Block,
            enabled: true,
            priority: 10,
            source_ip: Some("192.168.1.100".to_string()),
            dest_ip: None,
            source_port: None,
            dest_port: None,
            protocol: None,
            description: None,
        },
        Rule {
            name: "Allow SSH".to_string(),
            action: RuleAction::Allow,
            enabled: true,
            priority: 20,
            source_ip: None,
            dest_ip: None,
            source_port: None,
            dest_port: Some(22),
            protocol: Some("TCP".to_string()),
            description: None,
        },
    ];

    let rule_engine = network_firewall::RuleEngine::new(rules);
    
    let blocked_packet = PacketInfo {
        source_ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 100)),
        dest_ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)),
        source_port: Some(12345),
        dest_port: Some(80),
        protocol: "TCP".to_string(),
        packet_size: 1024,
    };

    let allowed_packet = PacketInfo {
        source_ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)),
        dest_ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)),
        source_port: Some(54321),
        dest_port: Some(22),
        protocol: "TCP".to_string(),
        packet_size: 1024,
    };

    assert!(matches!(rule_engine.evaluate_packet(&blocked_packet), RuleAction::Block));
    assert!(matches!(rule_engine.evaluate_packet(&allowed_packet), RuleAction::Allow));
}

#[test]
fn test_config_loading() {
    let config = network_firewall::Config::load("firewall.json");
    assert!(config.is_ok());
    
    if let Ok(cfg) = config {
        assert!(!cfg.rules.is_empty());
        assert_eq!(cfg.version, "1.0");
    }
}

#[test]
fn test_packet_parsing() {
    let mut parser = network_firewall::PacketParser::new();
    
    // Test with dummy packet data (this would need real packet data in practice)
    let dummy_packet = vec![0u8; 100]; // Ethernet header + IP header
    
    // This test would need actual packet data to be meaningful
    // For now, just test that the parser can be created
    assert_eq!(parser.get_packet_count(), 0);
}
