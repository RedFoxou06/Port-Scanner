use std::env;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(1);

fn scan_port(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, TIMEOUT).is_ok()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <ip|hote> <port>", args[0]);
        process::exit(1);
    }

    let host = &args[1];
    let port: u16 = match args[2].parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Port invalide: {}", args[2]);
            process::exit(1);
        }
    };

    let addr = match (host.as_str(), port).to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => a,
            None => {
                eprintln!("Aucune adresse trouvée pour {}", host);
                process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("Hôte invalide {}: {}", host, e);
            process::exit(1);
        }
    };

    if scan_port(addr) {
        println!("{}:{} ouvert", host, port);
    } else {
        println!("{}:{} fermé/filtré", host, port);
    }
}
