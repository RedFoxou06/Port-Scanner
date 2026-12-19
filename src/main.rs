use std::env;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(1);
const THREADS: usize = 200;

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
    let addr = resolve_host(host)?;

    let total = u32::from(end) - u32::from(start) + 1;
    let workers = THREADS.min(total as usize);

    let next = AtomicU32::new(u32::from(start));
    let (tx, rx) = mpsc::channel();

    thread::scope(|s| {
        for _ in 0..workers {
            let tx = tx.clone();
            let next = &next;
            s.spawn(move || {
                loop {
                    let port = next.fetch_add(1, Ordering::Relaxed);
                    if port > u32::from(end) {
                        break;
                    }
                    let port = port as u16;
                    let mut addr = addr;
                    addr.set_port(port);
                    if scan_port(addr) {
                        let _ = tx.send(port);
                    }
                }
            });
        }
    });
    drop(tx);

    let mut open: Vec<u16> = rx.iter().collect();
    open.sort_unstable();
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
