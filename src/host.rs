pub fn normalize_host(input: &str) -> Result<String, String> {
    let mut host = input.trim();

    if let Some((_, rest)) = host.split_once("://") {
        host = rest;
    }

    host = host.split(['/', '?', '#']).next().unwrap_or("");

    if let Some((_, rest)) = host.rsplit_once('@') {
        host = rest;
    }

    if let Some(rest) = host.strip_prefix('[') {
        host = rest.split(']').next().unwrap_or("");
    } else if host.matches(':').count() == 1 {
        host = host.split(':').next().unwrap_or("");
    }

    let host = host.trim_end_matches('.');

    if host.is_empty() {
        Err("Hôte manquant".to_string())
    } else {
        Ok(host.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(input: &str) -> String {
        normalize_host(input).unwrap()
    }

    #[test]
    fn plain_values_are_kept() {
        assert_eq!(ok("redfoxou.dev"), "redfoxou.dev");
        assert_eq!(ok("127.0.0.1"), "127.0.0.1");
        assert_eq!(ok("  localhost  "), "localhost");
    }

    #[test]
    fn scheme_is_removed() {
        assert_eq!(ok("https://redfoxou.dev"), "redfoxou.dev");
        assert_eq!(ok("http://redfoxou.dev"), "redfoxou.dev");
    }

    #[test]
    fn path_query_and_fragment_are_removed() {
        assert_eq!(ok("https://redfoxou.dev/a/b"), "redfoxou.dev");
        assert_eq!(ok("redfoxou.dev?x=1"), "redfoxou.dev");
        assert_eq!(ok("redfoxou.dev#top"), "redfoxou.dev");
    }

    #[test]
    fn port_and_credentials_are_removed() {
        assert_eq!(ok("redfoxou.dev:8080"), "redfoxou.dev");
        assert_eq!(ok("https://user:pass@redfoxou.dev:8443/x"), "redfoxou.dev");
    }

    #[test]
    fn trailing_dot_is_removed() {
        assert_eq!(ok("redfoxou.dev."), "redfoxou.dev");
    }

    #[test]
    fn ipv6_is_supported() {
        assert_eq!(ok("::1"), "::1");
        assert_eq!(ok("[::1]"), "::1");
        assert_eq!(ok("http://[::1]:8080/x"), "::1");
    }

    #[test]
    fn empty_values_are_rejected() {
        assert!(normalize_host("").is_err());
        assert!(normalize_host("   ").is_err());
        assert!(normalize_host("https://").is_err());
        assert!(normalize_host("https:///chemin").is_err());
    }
}
