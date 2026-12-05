//! Browser navigation policy shared by desktop adapters.

use url::Url;

pub const MAX_ADDRESS_BYTES: usize = 4096;

/// Accept absolute HTTP(S) destinations with a host and without credentials.
/// Web pages cannot navigate to local files or application protocols.
pub fn web_destination(address: &str) -> Option<Url> {
    if address.len() > MAX_ADDRESS_BYTES
        || address.chars().any(char::is_control)
        || address.contains('\\')
    {
        return None;
    }

    let url = Url::parse(address).ok()?;
    let allowed = matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str() != Some("aviritishell.localhost");

    allowed.then_some(url)
}

/// Interpret a bare hostname as HTTPS. HTTP remains available when explicit.
pub fn address_destination(input: &str) -> Option<Url> {
    let address = input.trim();
    if address.is_empty() || address.len() > MAX_ADDRESS_BYTES {
        return None;
    }

    if address.contains("://") {
        return web_destination(address);
    }

    let authority = address.split(['/', '?', '#']).next()?;
    let (host, port) = authority
        .rsplit_once(':')
        .map_or((authority, None), |(host, port)| (host, Some(port)));
    if (host != "localhost" && !host.contains('.'))
        || port.is_some_and(|port| port.parse::<u16>().is_err())
    {
        return None;
    }

    web_destination(&format!("https://{address}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_use_https_by_default() {
        let url = address_destination(" example.org/path ").unwrap();
        assert_eq!(url.as_str(), "https://example.org/path");
        assert!(address_destination("localhost:3000").is_some());
        assert!(address_destination("http://localhost:3000").is_some());
    }

    #[test]
    fn unsafe_and_ambiguous_addresses_are_rejected() {
        for input in [
            "",
            "hello world",
            "file:///C:/Windows",
            "javascript:alert(1)",
            "data:text/html,hi",
            "ftp://example.org",
            "https://name:pass@example.org",
            "http://aviritishell.localhost/",
            "https://ex\nample.org",
            "example.org:abc",
            "https://example.org\\local",
        ] {
            assert!(address_destination(input).is_none(), "{input}");
        }
        assert!(address_destination(&"a".repeat(MAX_ADDRESS_BYTES + 1)).is_none());
    }

    #[test]
    fn renderer_navigation_requires_an_absolute_web_url() {
        assert!(web_destination("https://example.org").is_some());
        assert!(web_destination("example.org").is_none());
        assert!(web_destination("aviritishell://localhost").is_none());
    }
}
