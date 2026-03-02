use std::net::IpAddr;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub index: u32,
    pub description: String,
    pub is_up: bool,
    pub is_loopback: bool,
    pub mtu: u32,
    pub mac_address: Option<String>,
    pub ipv4_addresses: Vec<String>,
    pub ipv6_addresses: Vec<String>,
    pub speed: Option<u64>,
    pub duplex: Option<String>,
}

impl NetworkInterface {
    pub fn new(name: String) -> Self {
        Self {
            name,
            index: 0,
            description: String::new(),
            is_up: false,
            is_loopback: false,
            mtu: 1500,
            mac_address: None,
            ipv4_addresses: Vec::new(),
            ipv6_addresses: Vec::new(),
            speed: None,
            duplex: None,
        }
    }

    pub fn has_ipv4(&self) -> bool {
        !self.ipv4_addresses.is_empty()
    }

    pub fn has_ipv6(&self) -> bool {
        !self.ipv6_addresses.is_empty()
    }

    pub fn get_primary_ipv4(&self) -> Option<String> {
        self.ipv4_addresses.first().cloned()
    }

    pub fn get_primary_ipv6(&self) -> Option<String> {
        self.ipv6_addresses.first().cloned()
    }

    pub fn is_physical(&self) -> bool {
        !self.is_loopback
    }

    pub fn supports_packet_capture(&self) -> bool {
        self.is_up && !self.is_loopback
    }

    pub fn get_bandwidth_info(&self) -> Option<BandwidthInfo> {
        self.speed.map(|speed| BandwidthInfo {
            speed_bps: speed,
            speed_mbps: speed / 1_000_000,
            duplex: self.duplex.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthInfo {
    pub speed_bps: u64,
    pub speed_mbps: u64,
    pub duplex: Option<String>,
}

pub struct InterfaceManager {
    interfaces: Vec<NetworkInterface>,
}

impl InterfaceManager {
    pub fn new() -> Self {
        Self {
            interfaces: Vec::new(),
        }
    }

    pub async fn discover_interfaces(&mut self) -> crate::errors::Result<()> {
        // In a real implementation, this would use system calls to discover interfaces
        // For now, we'll create some mock interfaces
        self.interfaces = vec![
            NetworkInterface {
                name: "eth0".to_string(),
                index: 1,
                description: "Primary Ethernet Interface".to_string(),
                is_up: true,
                is_loopback: false,
                mtu: 1500,
                mac_address: Some("00:11:22:33:44:55".to_string()),
                ipv4_addresses: vec!["192.168.1.100".to_string()],
                ipv6_addresses: vec![],
                speed: Some(1_000_000_000), // 1 Gbps
                duplex: Some("full".to_string()),
            },
            NetworkInterface {
                name: "lo".to_string(),
                index: 2,
                description: "Loopback Interface".to_string(),
                is_up: true,
                is_loopback: true,
                mtu: 65536,
                mac_address: None,
                ipv4_addresses: vec!["127.0.0.1".to_string()],
                ipv6_addresses: vec!["::1".to_string()],
                speed: None,
                duplex: None,
            },
        ];

        Ok(())
    }

    pub fn get_interfaces(&self) -> &Vec<NetworkInterface> {
        &self.interfaces
    }

    pub fn get_interface_by_name(&self, name: &str) -> Option<&NetworkInterface> {
        self.interfaces.iter().find(|iface| iface.name == name)
    }

    pub fn get_interface_by_index(&self, index: u32) -> Option<&NetworkInterface> {
        self.interfaces.iter().find(|iface| iface.index == index)
    }

    pub fn get_physical_interfaces(&self) -> Vec<&NetworkInterface> {
        self.interfaces
            .iter()
            .filter(|iface| iface.is_physical())
            .collect()
    }

    pub fn get_active_interfaces(&self) -> Vec<&NetworkInterface> {
        self.interfaces
            .iter()
            .filter(|iface| iface.is_up)
            .collect()
    }

    pub fn get_capture_capable_interfaces(&self) -> Vec<&NetworkInterface> {
        self.interfaces
            .iter()
            .filter(|iface| iface.supports_packet_capture())
            .collect()
    }

    pub fn get_default_interface(&self) -> Option<&NetworkInterface> {
        // Return first non-loopback interface that's up
        self.interfaces
            .iter()
            .find(|iface| iface.is_up && !iface.is_loopback)
    }

    pub fn find_interface_by_ip(&self, ip: &str) -> Option<&NetworkInterface> {
        let ip_addr = ip.parse::<IpAddr>().ok()?;
        
        self.interfaces.iter().find(|iface| {
            iface.ipv4_addresses.iter().any(|iface_ip| {
                iface_ip.parse::<IpAddr>().ok().map_or(false, |addr| addr == ip_addr)
            }) ||
            iface.ipv6_addresses.iter().any(|iface_ip| {
                iface_ip.parse::<IpAddr>().ok().map_or(false, |addr| addr == ip_addr)
            })
        })
    }

    pub fn get_interface_stats(&self, name: &str) -> Option<InterfaceStats> {
        if let Some(interface) = self.get_interface_by_name(name) {
            Some(InterfaceStats {
                name: interface.name.clone(),
                is_up: interface.is_up,
                mtu: interface.mtu,
                ipv4_count: interface.ipv4_addresses.len(),
                ipv6_count: interface.ipv6_addresses.len(),
                supports_capture: interface.supports_packet_capture(),
                bandwidth: interface.get_bandwidth_info(),
            })
        } else {
            None
        }
    }

    pub async fn refresh_interfaces(&mut self) -> crate::errors::Result<()> {
        self.interfaces.clear();
        self.discover_interfaces().await
    }

    pub fn export_interfaces(&self) -> crate::errors::Result<String> {
        Ok(serde_json::to_string_pretty(&self.interfaces)?)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceStats {
    pub name: String,
    pub is_up: bool,
    pub mtu: u32,
    pub ipv4_count: usize,
    pub ipv6_count: usize,
    pub supports_capture: bool,
    pub bandwidth: Option<BandwidthInfo>,
}

impl Default for InterfaceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_interface_discovery() {
        let mut manager = InterfaceManager::new();
        
        assert!(manager.discover_interfaces().await.is_ok());
        assert!(!manager.get_interfaces().is_empty());
        
        let eth0 = manager.get_interface_by_name("eth0");
        assert!(eth0.is_some());
        assert!(eth0.unwrap().is_up);
    }

    #[test]
    fn test_interface_properties() {
        let interface = NetworkInterface {
            name: "eth0".to_string(),
            index: 1,
            description: "Test Interface".to_string(),
            is_up: true,
            is_loopback: false,
            mtu: 1500,
            mac_address: Some("00:11:22:33:44:55".to_string()),
            ipv4_addresses: vec!["192.168.1.100".to_string()],
            ipv6_addresses: vec![],
            speed: Some(1_000_000_000),
            duplex: Some("full".to_string()),
        };

        assert!(interface.has_ipv4());
        assert!(!interface.has_ipv6());
        assert!(interface.is_physical());
        assert!(interface.supports_packet_capture());
        
        let bandwidth = interface.get_bandwidth_info();
        assert!(bandwidth.is_some());
        assert_eq!(bandwidth.unwrap().speed_mbps, 1000);
    }
}
