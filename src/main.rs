use clap::{Arg, Command};
use log::{error, info, warn};
use tokio::signal;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let matches = Command::new("network-firewall")
        .version("1.0.0")
        .about("A high-performance network firewall in Rust")
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("Configuration file path")
                .default_value("configs/firewall.toml"),
        )
        .arg(
            Arg::new("interface")
                .short('i')
                .long("interface")
                .value_name("INTERFACE")
                .help("Network interface to monitor")
                .default_value("eth0"),
        )
        .arg(
            Arg::new("log-level")
                .short('l')
                .long("log-level")
                .value_name("LEVEL")
                .help("Log level (trace, debug, info, warn, error)")
                .default_value("info"),
        )
        .arg(
            Arg::new("daemon")
                .short('d')
                .long("daemon")
                .help("Run in daemon mode")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("framework")
                .short('f')
                .long("framework")
                .value_name("FRAMEWORK")
                .help("Web framework to use (axum, actix, rocket)")
                .default_value("axum"),
        )
        .get_matches();

    let config_path = matches.get_one::<String>("config").unwrap();
    let interface = matches.get_one::<String>("interface").unwrap();
    let log_level = matches.get_one::<String>("log-level").unwrap();
    let daemon_mode = matches.get_flag("daemon");
    let framework = matches.get_one::<String>("framework").unwrap();

    // Initialize logging
    env_logger::Builder::from_default_env()
        .filter_level(log_level.parse().unwrap_or(log::LevelFilter::Info))
        .init();

    info!("🔥 Network Firewall v{}", env!("CARGO_PKG_VERSION"));
    info!("📁 Config: {}", config_path);
    info!("🌐 Interface: {}", interface);
    info!("📊 Log Level: {}", log_level);
    info!("🌐 Framework: {}", framework);
    
    if daemon_mode {
        info!("🔄 Running in daemon mode");
    }

    // Start firewall based on framework choice
    match framework.as_str() {
        "axum" => {
            info!("🚀 Starting with Axum framework");
            run_axum_firewall(config_path, interface).await?;
        }
        "actix" => {
            info!("🚀 Starting with Actix Web framework");
            run_actix_firewall(config_path, interface).await?;
        }
        "rocket" => {
            info!("🚀 Starting with Rocket framework");
            run_rocket_firewall(config_path, interface).await?;
        }
        _ => {
            error!("❌ Unknown framework: {}", framework);
            return Err(anyhow::anyhow!("Unknown framework"));
        }
    }

    Ok(())
}

#[cfg(feature = "axum")]
async fn run_axum_firewall(config_path: &str, interface: &str) -> anyhow::Result<()> {
    info!("🔥 Axum Firewall starting with config: {}", config_path);
    info!("🌐 Monitoring interface: {}", interface);
    
    // Signal handling
    tokio::select! {
        _ = signal::ctrl_c() => {
            info!("🛑 Received shutdown signal");
        }
    }
    
    Ok(())
}

#[cfg(feature = "actix")]
async fn run_actix_firewall(config_path: &str, interface: &str) -> anyhow::Result<()> {
    info!("🔥 Actix Web Firewall starting with config: {}", config_path);
    info!("🌐 Monitoring interface: {}", interface);
    
    // Signal handling
    tokio::select! {
        _ = signal::ctrl_c() => {
            info!("🛑 Received shutdown signal");
        }
    }
    
    Ok(())
}

#[cfg(feature = "rocket")]
async fn run_rocket_firewall(config_path: &str, interface: &str) -> anyhow::Result<()> {
    info!("🔥 Rocket Firewall starting with config: {}", config_path);
    info!("🌐 Monitoring interface: {}", interface);
    
    // Signal handling
    tokio::select! {
        _ = signal::ctrl_c() => {
            info!("🛑 Received shutdown signal");
        }
    }
    
    Ok(())
}

// Fallback for when no framework is selected
#[cfg(not(any(feature = "axum", feature = "actix", feature = "rocket")))]
async fn run_axum_firewall(config_path: &str, interface: &str) -> anyhow::Result<()> {
    info!("🔥 Default Firewall starting with config: {}", config_path);
    info!("🌐 Monitoring interface: {}", interface);
    
    // Signal handling
    tokio::select! {
        _ = signal::ctrl_c() => {
            info!("🛑 Received shutdown signal");
        }
    }
    
    Ok(())
}

#[cfg(not(any(feature = "axum", feature = "actix", feature = "rocket")))]
async fn run_actix_firewall(_config_path: &str, _interface: &str) -> anyhow::Result<()> {
    Err(anyhow::anyhow!("Actix Web not enabled. Build with --features actix"))
}

#[cfg(not(any(feature = "axum", feature = "actix", feature = "rocket")))]
async fn run_rocket_firewall(_config_path: &str, _interface: &str) -> anyhow::Result<()> {
    Err(anyhow::anyhow!("Rocket not enabled. Build with --features rocket"))
}
