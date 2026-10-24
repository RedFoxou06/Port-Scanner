use std::env;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(1);

fn scan_port(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, TIMEOUT).is_ok()
}

fn parse_ports(s: &str) -> Result<(u16, u16), String> {
    let parse = |p: &str| {
        p.trim()
            .parse::<u16>()
            .map_err(|_| format!("Port invalide: {}", p))
    };

    match s.split_once('-') {
        Some((start, end)) => {
            let (start, end) = (parse(start)?, parse(end)?);
            if start > end {
                return Err(format!("Plage invalide: {} > {}", start, end));
            }
            Ok((start, end))
        }
        None => {
            let port = parse(s)?;
            Ok((port, port))
        }
    }
}

fn resolve_host(host: &str) -> Result<SocketAddr, String> {
    (host, 0)
        .to_socket_addrs()
        .map_err(|e| format!("Hôte invalide {}: {}", host, e))?
        .next()
        .ok_or_else(|| format!("Aucune adresse trouvée pour {}", host))
}

fn run(args: &[String]) -> Result<(), String> {
    let host = &args[1];
    let (start, end) = parse_ports(&args[2])?;
    let mut addr = resolve_host(host)?;

    let mut open = 0u32;
    for port in start..=end {
        addr.set_port(port);
        if scan_port(addr) {
            println!("{}:{} ouvert", host, port);
            open += 1;
        }
    }

    let total = u32::from(end) - u32::from(start) + 1;
    println!("{} port(s) ouvert(s) sur {}", open, total);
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
