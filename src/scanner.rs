use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(1);
const THREADS: usize = 200;

fn scan_port(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, TIMEOUT).is_ok()
}

pub fn scan(addr: SocketAddr, ports: &[u16]) -> Vec<u16> {
    let workers = THREADS.min(ports.len());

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
    open
}
