mod cli;
mod output;

use std::process;
use std::time::{Duration, Instant};

use clap::Parser;

use cli::Cli;
use output::Report;
use portscanner::ports;
use portscanner::scanner::{self, ScanConfig};

fn run(cli: &Cli) -> Result<(), String> {
    let ports = ports::parse_ports(&cli.ports)?;
    let addr = scanner::resolve_host(&cli.host)?;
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
