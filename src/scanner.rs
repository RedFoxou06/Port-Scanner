use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::services;

pub struct ScanConfig {
    pub threads: usize,
    pub timeout: Duration,
}

pub struct PortResult {
    pub port: u16,
    pub service: Option<&'static str>,
}

fn scan_port(addr: SocketAddr, timeout: Duration) -> bool {
    TcpStream::connect_timeout(&addr, timeout).is_ok()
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
                    if scan_port(addr, config.timeout) {
                        let _ = tx.send(PortResult {
                            port,
                            service: services::service_name(port),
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
