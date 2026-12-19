use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(1);
const THREADS: usize = 200;

fn scan_port(addr: SocketAddr) -> bool {
    TcpStream::connect_timeout(&addr, TIMEOUT).is_ok()
}

pub fn scan(addr: SocketAddr, start: u16, end: u16) -> Vec<u16> {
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
    open
}
