mod cli;
mod ports;
mod scanner;

use std::net::{SocketAddr, ToSocketAddrs};
use std::process;
use std::time::Duration;

use clap::Parser;

use cli::Cli;
use scanner::ScanConfig;

fn resolve_host(host: &str) -> Result<SocketAddr, String> {
    (host, 0)
        .to_socket_addrs()
        .map_err(|e| format!("Hôte invalide {}: {}", host, e))?
        .next()
        .ok_or_else(|| format!("Aucune adresse trouvée pour {}", host))
}

fn run(cli: &Cli) -> Result<(), String> {
    let ports = ports::parse_ports(&cli.ports)?;
    let addr = resolve_host(&cli.host)?;
    let config = ScanConfig {
        threads: cli.threads as usize,
        timeout: Duration::from_millis(cli.timeout),
    };

    let open = scanner::scan(addr, &ports, &config);

    for port in &open {
        println!("{}:{} ouvert", cli.host, port);
    }

    println!("{} port(s) ouvert(s) sur {}", open.len(), ports.len());
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(&cli) {
        eprintln!("{}", e);
        process::exit(1);
    }
}
