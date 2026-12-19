use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

const HTTP_PORTS: [u16; 4] = [80, 8000, 8080, 8888];
const MAX_BANNER_LEN: usize = 120;

pub fn grab(stream: &mut TcpStream, port: u16, timeout: Duration) -> Option<String> {
    stream.set_read_timeout(Some(timeout)).ok()?;
    stream.set_write_timeout(Some(timeout)).ok()?;

    if HTTP_PORTS.contains(&port) {
        stream.write_all(b"HEAD / HTTP/1.0\r\n\r\n").ok()?;
    }

    let mut buf = [0u8; 512];
    let read = stream.read(&mut buf).ok()?;
    if read == 0 {
        return None;
    }

    clean(&String::from_utf8_lossy(&buf[..read]))
}

fn clean(raw: &str) -> Option<String> {
    let line = raw
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("server:"))
        .or_else(|| raw.lines().next())?;

    let cleaned: String = line
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_BANNER_LEN)
        .collect();
    let cleaned = cleaned.trim().to_string();

    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_line_is_used() {
        assert_eq!(
            clean("SSH-2.0-OpenSSH_9.6\r\nautre"),
            Some("SSH-2.0-OpenSSH_9.6".to_string())
        );
    }

    #[test]
    fn server_header_is_preferred() {
        assert_eq!(
            clean("HTTP/1.0 200 OK\r\nServer: nginx/1.25\r\n\r\n"),
            Some("Server: nginx/1.25".to_string())
        );
    }

    #[test]
    fn control_characters_are_removed() {
        assert_eq!(clean("a\u{1}b\u{7}c"), Some("abc".to_string()));
    }

    #[test]
    fn empty_banner_is_none() {
        assert_eq!(clean("\r\n"), None);
        assert_eq!(clean(""), None);
    }
}
