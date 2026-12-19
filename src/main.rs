mod banner;
mod cli;
mod output;
mod ports;
mod scanner;
mod services;

use std::net::{SocketAddr, ToSocketAddrs};
use std::process;
use std::time::{Duration, Instant};

use clap::Parser;

use cli::Cli;
use output::Report;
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
        banner: cli.banner,
    };

    let started = Instant::now();
    let open = scanner::scan(addr, &ports, &config);

    let report = Report {
        host: &cli.host,
        address: addr.ip().to_string(),
        scanned: ports.len(),
        duration_ms: started.elapsed().as_millis(),
        open: &open,
    };

    if cli.json {
        output::print_json(&report)
    } else {
        output::print_text(&report);
        Ok(())
    }
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(&cli) {
        eprintln!("{}", e);
        process::exit(1);
    }
}
