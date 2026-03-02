use thiserror::Error;

#[derive(Debug, Error)]
pub enum FirewallError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Rule error: {0}")]
    Rule(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("State error: {0}")]
    State(String),

    #[error("API error: {0}")]
    Api(String),

    #[error("Logging error: {0}")]
    Logging(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("TOML parsing error: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("Invalid packet: {0}")]
    InvalidPacket(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Resource busy: {0}")]
    ResourceBusy(String),

    #[error("Timeout: {0}")]
    Timeout(String),

    #[error("System error: {0}")]
    System(String),
}

impl FirewallError {
    pub fn is_recoverable(&self) -> bool {
        match self {
            FirewallError::Config(_) => false,
            FirewallError::Rule(_) => true,
            FirewallError::Network(_) => true,
            FirewallError::State(_) => true,
            FirewallError::Api(_) => true,
            FirewallError::Logging(_) => true,
            FirewallError::Io(_) => true,
            FirewallError::Serialization(_) => false,
            FirewallError::TomlParse(_) => false,
            FirewallError::InvalidPacket(_) => true,
            FirewallError::PermissionDenied(_) => false,
            FirewallError::NotFound(_) => true,
            FirewallError::ResourceBusy(_) => true,
            FirewallError::Timeout(_) => true,
            FirewallError::System(_) => false,
        }
    }

    pub fn error_code(&self) -> u32 {
        match self {
            FirewallError::Config(_) => 1000,
            FirewallError::Rule(_) => 2000,
            FirewallError::Network(_) => 3000,
            FirewallError::State(_) => 4000,
            FirewallError::Api(_) => 5000,
            FirewallError::Logging(_) => 6000,
            FirewallError::Io(_) => 7000,
            FirewallError::Serialization(_) => 8000,
            FirewallError::TomlParse(_) => 8001,
            FirewallError::InvalidPacket(_) => 9000,
            FirewallError::PermissionDenied(_) => 1001,
            FirewallError::NotFound(_) => 1002,
            FirewallError::ResourceBusy(_) => 1003,
            FirewallError::Timeout(_) => 1004,
            FirewallError::System(_) => 9999,
        }
    }
}

pub type Result<T> = std::result::Result<T, FirewallError>;
