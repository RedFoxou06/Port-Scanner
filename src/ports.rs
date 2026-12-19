fn parse_port(s: &str) -> Result<u16, String> {
    s.trim()
        .parse::<u16>()
        .map_err(|_| format!("Port invalide: {}", s.trim()))
}

pub fn parse_ports(s: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();

    for part in s.split(',') {
        match part.split_once('-') {
            Some((start, end)) => {
                let (start, end) = (parse_port(start)?, parse_port(end)?);
                if start > end {
                    return Err(format!("Plage invalide: {} > {}", start, end));
                }
                ports.extend(start..=end);
            }
            None => ports.push(parse_port(part)?),
        }
    }

    ports.sort_unstable();
    ports.dedup();
    Ok(ports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_port() {
        assert_eq!(parse_ports("80"), Ok(vec![80]));
    }

    #[test]
    fn range() {
        assert_eq!(parse_ports("1-3"), Ok(vec![1, 2, 3]));
    }

    #[test]
    fn list_and_range_are_sorted_and_deduplicated() {
        assert_eq!(parse_ports("443, 80,1-3,2"), Ok(vec![1, 2, 3, 80, 443]));
    }

    #[test]
    fn full_range() {
        assert_eq!(parse_ports("0-65535").map(|p| p.len()), Ok(65536));
    }

    #[test]
    fn reversed_range_is_rejected() {
        assert!(parse_ports("10-5").is_err());
    }

    #[test]
    fn invalid_values_are_rejected() {
        assert!(parse_ports("abc").is_err());
        assert!(parse_ports("65536").is_err());
        assert!(parse_ports("80,").is_err());
        assert!(parse_ports("").is_err());
    }
}
