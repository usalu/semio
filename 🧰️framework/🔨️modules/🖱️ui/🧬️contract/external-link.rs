//! 🔗️ Platform-neutral policy for external HTTP(S) links.

/// 📏️ Longest accepted address in UTF-8 bytes.
pub const EXTERNAL_LINK_MAX_BYTES: usize = 2048;

fn is_host_name(host: &str) -> bool {
    if !host.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')) || !host.bytes().any(|byte| byte.is_ascii_alphanumeric()) {
        return false;
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    let last = host.rsplit('.').next().unwrap_or_default();
    let numeric = (!last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit())) || last.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case("0x") && last[2..].bytes().all(|byte| byte.is_ascii_hexdigit()));
    !numeric || (host.split('.').count() == 4 && host.split('.').all(|label| {
        label.parse::<u8>().is_ok() && label.bytes().all(|byte| byte.is_ascii_digit()) && (label.len() == 1 || !label.starts_with('0'))
    }))
}

fn is_port(port: &str) -> bool {
    (1..=5).contains(&port.len()) && port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

/// 🛂️ Whether `address` is an absolute `http`/`https` address without credentials within the length limit.
pub fn is_external_link(address: &str) -> bool {
    if address.len() > EXTERNAL_LINK_MAX_BYTES || address.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '<' | '>' | '\\')) {
        return false;
    }
    let Some((scheme, rest)) = address.split_once("://") else { return false };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let (host_is_valid, port) = match authority.strip_prefix('[') {
        Some(bracketed) => match bracketed.split_once(']') {
            Some((host, tail)) => (host.parse::<std::net::Ipv6Addr>().is_ok(), if tail.is_empty() { None } else { Some(tail.strip_prefix(':').unwrap_or_default()) }),
            None => (false, None),
        },
        None => match authority.split_once(':') {
            Some((host, port)) => (is_host_name(host), Some(port)),
            None => (is_host_name(authority), None),
        },
    };
    host_is_valid && port.is_none_or(is_port)
}

