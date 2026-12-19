use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde::Serialize;

use crate::{banner, host, services};

pub struct ScanConfig {
    pub threads: usize,
    pub timeout: Duration,
    pub banner: bool,
}

#[derive(Serialize)]
pub struct PortResult {
    pub port: u16,
    pub service: Option<&'static str>,
    pub banner: Option<String>,
}

pub fn resolve_host(input: &str) -> Result<SocketAddr, String> {
    let host = host::normalize_host(input)?;
    let addrs: Vec<SocketAddr> = (host.as_str(), 0)
        .to_socket_addrs()
        .map_err(|_| format!("Impossible de résoudre {}", host))?
        .collect();

    addrs
        .iter()
        .find(|addr| addr.is_ipv4())
        .or_else(|| addrs.first())
        .copied()
        .ok_or_else(|| format!("Aucune adresse trouvée pour {}", host))
}

fn scan_port(addr: SocketAddr, timeout: Duration) -> Option<TcpStream> {
    TcpStream::connect_timeout(&addr, timeout).ok()
}

pub fn scan(addr: SocketAddr, ports: &[u16], config: &ScanConfig) -> Vec<PortResult> {
    let workers = config.threads.min(ports.len());

    let next = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel();

    thread::scope(|s| {
        for _ in 0..workers {
            let tx = tx.clone();
            let next = &next;
            s.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&port) = ports.get(index) else {
                        break;
                    };
                    let mut addr = addr;
                    addr.set_port(port);
                    if let Some(mut stream) = scan_port(addr, config.timeout) {
                        let banner = if config.banner {
                            banner::grab(&mut stream, port, config.timeout)
                        } else {
                            None
                        };
                        let _ = tx.send(PortResult {
                            port,
                            service: services::service_name(port),
                            banner,
                        });
                    }
                }
            });
        }
    });
    drop(tx);

    let mut open: Vec<PortResult> = rx.iter().collect();
    open.sort_unstable_by_key(|r| r.port);
    open
}
