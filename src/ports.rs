pub fn parse_ports(s: &str) -> Result<(u16, u16), String> {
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
