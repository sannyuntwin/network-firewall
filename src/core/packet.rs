use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub timestamp: u64,
    pub source_ip: IpAddr,
    pub dest_ip: IpAddr,
    pub source_port: u16,
    pub dest_port: u16,
    pub protocol: Protocol,
    pub payload_size: usize,
    pub flags: PacketFlags,
    pub interface: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Protocol {
    TCP,
    UDP,
    ICMP,
    Unknown(u8),
}

impl From<u8> for Protocol {
    fn from(value: u8) -> Self {
        match value {
            6 => Protocol::TCP,
            17 => Protocol::UDP,
            1 => Protocol::ICMP,
            other => Protocol::Unknown(other),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketFlags {
    pub syn: bool,
    pub ack: bool,
    pub fin: bool,
    pub rst: bool,
    pub psh: bool,
    pub urg: bool,
}

impl Packet {
    pub fn new(
        source_ip: IpAddr,
        dest_ip: IpAddr,
        source_port: u16,
        dest_port: u16,
        protocol: Protocol,
    ) -> Self {
        Self {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            source_ip,
            dest_ip,
            source_port,
            dest_port,
            protocol,
            payload_size: 0,
            flags: PacketFlags::default(),
            interface: String::new(),
        }
    }

    pub fn is_tcp(&self) -> bool {
        matches!(self.protocol, Protocol::TCP)
    }

    pub fn is_udp(&self) -> bool {
        matches!(self.protocol, Protocol::UDP)
    }

    pub fn is_icmp(&self) -> bool {
        matches!(self.protocol, Protocol::ICMP)
    }

    pub fn get_connection_key(&self) -> String {
        match self.protocol {
            Protocol::TCP | Protocol::UDP => {
                format!("{}:{}->{}:{}", 
                    self.source_ip, self.source_port,
                    self.dest_ip, self.dest_port
                )
            }
            _ => {
                format!("{}->{}", self.source_ip, self.dest_ip)
            }
        }
    }

    pub fn is_established(&self) -> bool {
        self.is_tcp() && self.flags.ack && !self.flags.syn
    }

    pub fn is_new_connection(&self) -> bool {
        self.is_tcp() && self.flags.syn && !self.flags.ack
    }
}

impl Default for PacketFlags {
    fn default() -> Self {
        Self {
            syn: false,
            ack: false,
            fin: false,
            rst: false,
            psh: false,
            urg: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedPacket {
    pub packet: Packet,
    pub raw_data: Vec<u8>,
    pub headers: PacketHeaders,
}

#[derive(Debug, Clone)]
pub struct PacketHeaders {
    pub ethernet: Option<EthernetHeader>,
    pub ip: Option<IpHeader>,
    pub transport: Option<TransportHeader>,
}

#[derive(Debug, Clone)]
pub struct EthernetHeader {
    pub source_mac: [u8; 6],
    pub dest_mac: [u8; 6],
    pub ethertype: u16,
}

#[derive(Debug, Clone)]
pub enum IpHeader {
    IPv4(IPv4Header),
    IPv6(IPv6Header),
}

#[derive(Debug, Clone)]
pub struct IPv4Header {
    pub version: u8,
    pub header_length: u8,
    pub total_length: u16,
    pub protocol: u8,
    pub source_ip: Ipv4Addr,
    pub dest_ip: Ipv4Addr,
}

#[derive(Debug, Clone)]
pub struct IPv6Header {
    pub version: u8,
    pub next_header: u8,
    pub payload_length: u16,
    pub source_ip: Ipv6Addr,
    pub dest_ip: Ipv6Addr,
}

#[derive(Debug, Clone)]
pub enum TransportHeader {
    TCP(TcpHeader),
    UDP(UdpHeader),
    ICMP(IcmpHeader),
}

#[derive(Debug, Clone)]
pub struct TcpHeader {
    pub source_port: u16,
    pub dest_port: u16,
    pub sequence: u32,
    pub acknowledgment: u32,
    pub flags: PacketFlags,
    pub window_size: u16,
}

#[derive(Debug, Clone)]
pub struct UdpHeader {
    pub source_port: u16,
    pub dest_port: u16,
    pub length: u16,
    pub checksum: u16,
}

#[derive(Debug, Clone)]
pub struct IcmpHeader {
    pub type_: u8,
    pub code: u8,
    pub checksum: u16,
}
