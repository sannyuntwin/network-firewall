use crate::core::packet::{Packet, ParsedPacket, PacketHeaders, EthernetHeader, IpHeader, IPv4Header, IPv6Header, TransportHeader, TcpHeader, UdpHeader, IcmpHeader, PacketFlags, Protocol};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub struct PacketParser {
    interface: String,
}

impl PacketParser {
    pub fn new(interface: String) -> Self {
        Self { interface }
    }

    pub fn parse_ethernet_frame(&self, data: &[u8]) -> Result<ParsedPacket, ParseError> {
        if data.len() < 14 {
            return Err(ParseError::InvalidPacket("Too short for Ethernet frame"));
        }

        let ethernet_header = self.parse_ethernet_header(&data[0..14])?;
        let remaining_data = &data[14..];

        let (ip_header, transport_data) = match ethernet_header.ethertype {
            0x0800 => self.parse_ipv4_header(remaining_data)?,
            0x86DD => self.parse_ipv6_header(remaining_data)?,
            _ => return Err(ParseError::UnsupportedProtocol("Unsupported EtherType")),
        };

        let transport_header = self.parse_transport_header(&ip_header, transport_data)?;
        let packet = self.build_packet(&ethernet_header, &ip_header, &transport_header, data.len());

        Ok(ParsedPacket {
            packet,
            raw_data: data.to_vec(),
            headers: PacketHeaders {
                ethernet: Some(ethernet_header),
                ip: Some(ip_header),
                transport: Some(transport_header),
            },
        })
    }

    fn parse_ethernet_header(&self, data: &[u8]) -> Result<EthernetHeader, ParseError> {
        if data.len() < 14 {
            return Err(ParseError::InvalidPacket("Ethernet header too short"));
        }

        let mut dest_mac = [0u8; 6];
        let mut source_mac = [0u8; 6];
        
        dest_mac.copy_from_slice(&data[0..6]);
        source_mac.copy_from_slice(&data[6..12]);
        
        let ethertype = u16::from_be_bytes([data[12], data[13]]);

        Ok(EthernetHeader {
            dest_mac,
            source_mac,
            ethertype,
        })
    }

    fn parse_ipv4_header(&self, data: &[u8]) -> Result<(IpHeader, &[u8]), ParseError> {
        if data.len() < 20 {
            return Err(ParseError::InvalidPacket("IPv4 header too short"));
        }

        let version_ihl = data[0];
        let version = (version_ihl >> 4) & 0x0F;
        let header_length = (version_ihl & 0x0F) * 4;

        if version != 4 || data.len() < header_length {
            return Err(ParseError::InvalidPacket("Invalid IPv4 header"));
        }

        let total_length = u16::from_be_bytes([data[2], data[3]]);
        let protocol = data[9];
        
        let source_ip = Ipv4Addr::new(data[12], data[13], data[14], data[15]);
        let dest_ip = Ipv4Addr::new(data[16], data[17], data[18], data[19]);

        let ipv4_header = IPv4Header {
            version,
            header_length,
            total_length,
            protocol,
            source_ip,
            dest_ip,
        };

        let transport_data = &data[header_length..];
        Ok((IpHeader::IPv4(ipv4_header), transport_data))
    }

    fn parse_ipv6_header(&self, data: &[u8]) -> Result<(IpHeader, &[u8]), ParseError> {
        if data.len() < 40 {
            return Err(ParseError::InvalidPacket("IPv6 header too short"));
        }

        let version_traffic_class = data[0];
        let version = (version_traffic_class >> 4) & 0x0F;
        
        if version != 6 {
            return Err(ParseError::InvalidPacket("Invalid IPv6 version"));
        }

        let next_header = data[6];
        let payload_length = u16::from_be_bytes([data[4], data[5]]);
        
        let mut source_ip = [0u8; 16];
        let mut dest_ip = [0u8; 16];
        
        source_ip.copy_from_slice(&data[8..24]);
        dest_ip.copy_from_slice(&data[24..40]);

        let ipv6_header = IPv6Header {
            version,
            next_header,
            payload_length,
            source_ip: Ipv6Addr::from(source_ip),
            dest_ip: Ipv6Addr::from(dest_ip),
        };

        let transport_data = &data[40..];
        Ok((IpHeader::IPv6(ipv6_header), transport_data))
    }

    fn parse_transport_header(&self, ip_header: &IpHeader, data: &[u8]) -> Result<TransportHeader, ParseError> {
        let protocol = match ip_header {
            IpHeader::IPv4(header) => header.protocol,
            IpHeader::IPv6(header) => header.next_header,
        };

        match protocol {
            6 => self.parse_tcp_header(data).map(TransportHeader::TCP),
            17 => self.parse_udp_header(data).map(TransportHeader::UDP),
            1 => self.parse_icmp_header(data).map(TransportHeader::ICMP),
            _ => Err(ParseError::UnsupportedProtocol("Unsupported transport protocol")),
        }
    }

    fn parse_tcp_header(&self, data: &[u8]) -> Result<TcpHeader, ParseError> {
        if data.len() < 20 {
            return Err(ParseError::InvalidPacket("TCP header too short"));
        }

        let source_port = u16::from_be_bytes([data[0], data[1]]);
        let dest_port = u16::from_be_bytes([data[2], data[3]]);
        let sequence = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        let acknowledgment = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
        
        let flags_byte = data[13];
        let flags = PacketFlags {
            fin: (flags_byte & 0x01) != 0,
            syn: (flags_byte & 0x02) != 0,
            rst: (flags_byte & 0x04) != 0,
            psh: (flags_byte & 0x08) != 0,
            ack: (flags_byte & 0x10) != 0,
            urg: (flags_byte & 0x20) != 0,
        };

        let window_size = u16::from_be_bytes([data[14], data[15]]);

        Ok(TcpHeader {
            source_port,
            dest_port,
            sequence,
            acknowledgment,
            flags,
            window_size,
        })
    }

    fn parse_udp_header(&self, data: &[u8]) -> Result<UdpHeader, ParseError> {
        if data.len() < 8 {
            return Err(ParseError::InvalidPacket("UDP header too short"));
        }

        let source_port = u16::from_be_bytes([data[0], data[1]]);
        let dest_port = u16::from_be_bytes([data[2], data[3]]);
        let length = u16::from_be_bytes([data[4], data[5]]);
        let checksum = u16::from_be_bytes([data[6], data[7]]);

        Ok(UdpHeader {
            source_port,
            dest_port,
            length,
            checksum,
        })
    }

    fn parse_icmp_header(&self, data: &[u8]) -> Result<IcmpHeader, ParseError> {
        if data.len() < 4 {
            return Err(ParseError::InvalidPacket("ICMP header too short"));
        }

        let type_ = data[0];
        let code = data[1];
        let checksum = u16::from_be_bytes([data[2], data[3]]);

        Ok(IcmpHeader {
            type_,
            code,
            checksum,
        })
    }

    fn build_packet(
        &self,
        ethernet: &EthernetHeader,
        ip: &IpHeader,
        transport: &TransportHeader,
        total_size: usize,
    ) -> Packet {
        let (source_ip, dest_ip, protocol, source_port, dest_port) = match (ip, transport) {
            (IpHeader::IPv4(ipv4), TransportHeader::TCP(tcp)) => (
                IpAddr::V4(ipv4.source_ip),
                IpAddr::V4(ipv4.dest_ip),
                Protocol::TCP,
                tcp.source_port,
                tcp.dest_port,
            ),
            (IpHeader::IPv4(ipv4), TransportHeader::UDP(udp)) => (
                IpAddr::V4(ipv4.source_ip),
                IpAddr::V4(ipv4.dest_ip),
                Protocol::UDP,
                udp.source_port,
                udp.dest_port,
            ),
            (IpHeader::IPv4(ipv4), TransportHeader::ICMP(_)) => (
                IpAddr::V4(ipv4.source_ip),
                IpAddr::V4(ipv4.dest_ip),
                Protocol::ICMP,
                0,
                0,
            ),
            _ => unimplemented!("IPv6 not yet implemented"),
        };

        let flags = match transport {
            TransportHeader::TCP(tcp) => tcp.flags.clone(),
            _ => PacketFlags::default(),
        };

        Packet {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            source_ip,
            dest_ip,
            source_port,
            dest_port,
            protocol,
            payload_size: total_size,
            flags,
            interface: self.interface.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ParseError {
    InvalidPacket(&'static str),
    UnsupportedProtocol(&'static str),
    MalformedHeader(&'static str),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidPacket(msg) => write!(f, "Invalid packet: {}", msg),
            ParseError::UnsupportedProtocol(msg) => write!(f, "Unsupported protocol: {}", msg),
            ParseError::MalformedHeader(msg) => write!(f, "Malformed header: {}", msg),
        }
    }
}

impl std::error::Error for ParseError {}
