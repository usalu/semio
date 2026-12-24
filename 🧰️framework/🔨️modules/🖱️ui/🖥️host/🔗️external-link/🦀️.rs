//! 🔗️ The one rule for which addresses a shell opens outside itself, and the native half of the opener.
//!
//! Twin of `./🟦️.ts`; both are pinned by `../🧪️tests/🧫️fixtures/🔗️external-link/🔣️.json`.

/// 📏️ Longest accepted address in UTF-8 bytes.
pub const EXTERNAL_LINK_MAX_BYTES: usize = 2048;

/// 💬️ The `(en, de)` text told to a person when an address is refused.
pub const EXTERNAL_LINK_REFUSED_NOTICE: (&str, &str) = ("This link was not opened: only http and https addresses without a user name or password are allowed.", "Dieser Link wurde nicht geöffnet: Erlaubt sind nur http- und https-Adressen ohne Benutzername oder Passwort.");

/// 💬️ The `(en, de)` text told to a person when the system could not open an accepted address.
pub const EXTERNAL_LINK_FAILED_NOTICE: (&str, &str) = ("The link could not be opened.", "Der Link konnte nicht geöffnet werden.");

fn is_host_name(host: &str) -> bool {
    if !host.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')) || !host.bytes().any(|byte| byte.is_ascii_alphanumeric()) {
        return false;
    }
    let labels: Vec<&str> = host.strip_suffix('.').unwrap_or(host).split('.').collect();
    let last = labels.last().copied().unwrap_or_default();
    let numeric = (!last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit())) || last.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case("0x") && last[2..].bytes().all(|byte| byte.is_ascii_hexdigit()));
    !numeric || (labels.len() == 4 && labels.iter().all(|label| label.parse::<u8>().is_ok_and(|octet| octet.to_string() == *label)))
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

/// 🚪️ The operating system's opener for an accepted address, which is its last and only address argument; no shell reads it.
#[cfg(not(target_arch = "wasm32"))]
pub fn external_link_command(address: &str) -> Option<std::process::Command> {
    if !is_external_link(address) {
        return None;
    }
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("/usr/bin/open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let mut command = std::process::Command::new(std::path::Path::new(&root).join("System32").join("rundll32.exe"));
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(address);
    Some(command)
}

/// 🌐️ Hands an accepted address to the operating system without waiting for the browser.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_external_link(address: &str) -> std::io::Result<()> {
    use std::process::Stdio;
    let mut command = external_link_command(address).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
#[path = "../🧪️tests/🔗️external-link/🦀️.rs"]
mod tests;
