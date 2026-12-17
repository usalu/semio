//! 🏷️ The fleet identity of this machine: the origin whose stream it appends to.
//!
//! @see 🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs

use serde_json::Value;
use std::fs;
use std::path::Path;

const MAXIMUM: usize = 64;

/// ✅️ Whether a text is an origin: `^[a-z][a-z0-9-]{0,63}$`.
pub fn valid_origin(text: &str) -> bool {
    text.len() <= MAXIMUM && text.as_bytes().first().is_some_and(u8::is_ascii_lowercase) && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// 🪪️ Whether a text is a blocker id: `^[a-z][a-z0-9-]{0,63}-[1-9][0-9]*$`, an origin and the sequence of its report event.
pub fn valid_id(text: &str) -> bool {
    text.rsplit_once('-').is_some_and(|(origin, sequence)| valid_origin(origin) && !sequence.starts_with('0') && !sequence.is_empty() && sequence.bytes().all(|byte| byte.is_ascii_digit()))
}

/// 🧼️ A host name as an origin: lowercase, anything but `[a-z0-9]` becomes `-`, a leading non-letter gets an `h-` prefix.
pub fn normalize_host(host: &str) -> String {
    let mapped: String = host.trim().to_lowercase().chars().map(|character| if character.is_ascii_lowercase() || character.is_ascii_digit() { character } else { '-' }).collect();
    let trimmed = mapped.trim_matches('-');
    let prefixed = if trimmed.as_bytes().first().is_some_and(u8::is_ascii_lowercase) { trimmed.to_owned() } else { format!("h-{trimmed}") };
    let cut: String = prefixed.chars().take(MAXIMUM).collect();
    let cut = cut.trim_end_matches('-');
    if cut.is_empty() || cut == "h" { "unknown".to_owned() } else { cut.to_owned() }
}

fn host(env: &dyn Fn(&str) -> Option<String>) -> String {
    let named = ["HOSTNAME", "COMPUTERNAME", "HOST"].iter().find_map(|key| env(key).filter(|value| !value.trim().is_empty()));
    let read = || fs::read_to_string("/etc/hostname").ok().filter(|value| !value.trim().is_empty());
    let asked = || std::process::Command::new("hostname").output().ok().and_then(|output| String::from_utf8(output.stdout).ok()).filter(|value| !value.trim().is_empty());
    normalize_host(&named.or_else(read).or_else(asked).unwrap_or_default())
}

/// 🧭️ `SEMIO_FLEET_ORIGIN`, else `originId` of the machine file `.cache/f/machine.json`, else the normalized host name.
pub fn origin(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> String {
    let configuration: Value = fs::read(machine_state::path(root, [".cache", "f", "machine.json"], env)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    let declared = env("SEMIO_FLEET_ORIGIN").filter(|value| valid_origin(value));
    let configured = || configuration["originId"].as_str().filter(|value| valid_origin(value)).map(str::to_owned);
    declared.or_else(configured).unwrap_or_else(|| host(env))
}
