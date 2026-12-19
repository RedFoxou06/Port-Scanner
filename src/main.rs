mod ports;
mod scanner;

use std::env;
use std::net::{SocketAddr, ToSocketAddrs};
use std::process;

fn resolve_host(host: &str) -> Result<SocketAddr, String> {
    (host, 0)
        .to_socket_addrs()
        .map_err(|e| format!("Hôte invalide {}: {}", host, e))?
        .next()
        .ok_or_else(|| format!("Aucune adresse trouvée pour {}", host))
}

fn run(args: &[String]) -> Result<(), String> {
    let host = &args[1];
    let (start, end) = ports::parse_ports(&args[2])?;
    let addr = resolve_host(host)?;

    let total = u32::from(end) - u32::from(start) + 1;
    let open = scanner::scan(addr, start, end);

    for port in &open {
        println!("{}:{} ouvert", host, port);
    }

    println!("{} port(s) ouvert(s) sur {}", open.len(), total);
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <ip|hote> <port|debut-fin>", args[0]);
        process::exit(1);
    }

    if let Err(e) = run(&args) {
        eprintln!("{}", e);
        process::exit(1);
    }
}
