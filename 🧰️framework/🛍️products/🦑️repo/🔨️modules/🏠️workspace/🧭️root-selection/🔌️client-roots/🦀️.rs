//! 🔌️ Validates MCP client file roots within their disclosed directory boundaries.
#[cfg(unix)]
#[path = "../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod posix_open;

use super::{fs, select_repo_root, Path, PathBuf};
use std::io::Read;

const UNKNOWN: &str = "No accessible repository among MCP roots. Open a repository in the client or pass --repo. / Kein zugängliches Repository in den MCP-Wurzeln. Öffne ein Repository im Client oder verwende --repo.";
const AMBIGUOUS: &str = "Multiple repositories among MCP roots. Select one workspace or pass --repo. / Mehrere Repositorys in den MCP-Wurzeln. Wähle einen Arbeitsbereich oder verwende --repo.";

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn component(encoded: &str) -> Option<String> {
    let mut input = encoded.bytes();
    let mut bytes = Vec::new();
    while let Some(byte) = input.next() {
        bytes.push(match byte {
            b'%' => (hex(input.next()?)? << 4) | hex(input.next()?)?,
            b'!'..=b'~' if !matches!(byte, b'?' | b'#' | b'\\') => byte,
            _ => return None,
        });
    }
    let value = String::from_utf8(bytes).ok()?;
    (!matches!(value.as_str(), "" | "." | "..")
        && !value.chars().any(|character| character.is_control() || matches!(character, '/' | '\\'))).then_some(value)
}

fn local_file_path(uri: &str, windows: bool) -> Option<String> {
    let (scheme, address) = uri.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("file") || address.len() > 4096 { return None; }
    let (authority, path) = address.split_once('/')?;
    if path.starts_with('/') || !authority.is_empty() && !authority.eq_ignore_ascii_case("localhost") { return None; }
    let path = path.strip_suffix('/').unwrap_or(path);
    if path.is_empty() { return (!windows).then(|| "/".into()); }
    let parts: Vec<_> = path.split('/').map(component).collect::<Option<_>>()?;
    if windows {
        let (drive, tail) = parts.split_first()?;
        if drive.len() != 2 || !drive.as_bytes()[0].is_ascii_alphabetic() || !drive.ends_with(':')
            || tail.iter().any(|part| part.contains([':', '<', '>', '"', '|', '?', '*']) || part.ends_with(['.', ' ']))
        { return None; }
        return Some(format!("{drive}/{}", tail.join("/")));
    }
    Some(format!("/{}", parts.join("/")))
}

fn workspace_document(path: &Path) -> Option<serde_json::Value> {
    let before = fs::symlink_metadata(path).ok()?;
    if !before.is_file() || before.len() > 1_048_576 { return None; }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, posix_open::physical_flags(false, true));
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, 0x00200000);
    let file = options.open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !opened.is_file() || opened.len() != before.len() { return None; }
    #[cfg(unix)]
    if !same_directory(&before, &opened) { return None; }
    let mut content = Vec::new();
    file.take(1_048_577).read_to_end(&mut content).ok()?;
    if content.len() > 1_048_576 { return None; }
    serde_json::from_slice(&content).ok()
}

fn authorized_workspace(uri: &str) -> Option<PathBuf> {
    let path = PathBuf::from(local_file_path(uri, cfg!(windows))?);
    if !path.is_absolute() { return None; }
    let root = select_repo_root(&path, Some(&path)).ok()?;
    #[cfg(windows)]
    if !matches!(root.components().next(), Some(std::path::Component::Prefix(prefix)) if matches!(prefix.kind(), std::path::Prefix::Disk(_))) {
        return None;
    }
    fs::read_dir(&root).ok()?;
    if !workspace_document(&root.join("📋️project.json"))?.is_object() { return None; }
    let package = workspace_document(&root.join("package.json"))?;
    package.get("workspaces").is_some_and(|value| value.is_array() || value.is_object()).then_some(root)
}

/// 📍️ Selects the single accessible local repository disclosed by the client.
pub fn select_mcp_client_root<'a>(uris: impl IntoIterator<Item = &'a str>) -> Result<PathBuf, String> {
    let mut selected = None;
    for (root, metadata) in uris.into_iter().filter_map(|uri| {
        let root = authorized_workspace(uri)?;
        let metadata = fs::metadata(&root).ok()?;
        Some((root, metadata))
    }) {
        if let Some((old_root, old_metadata)) = &selected {
            if old_root != &root && !same_directory(old_metadata, &metadata) { return Err(AMBIGUOUS.into()); }
        } else {
            selected = Some((root, metadata));
        }
    }
    selected.map(|(root, _)| root).ok_or_else(|| UNKNOWN.into())
}

#[cfg(unix)]
fn same_directory(left: &fs::Metadata, right: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev() && left.ino() == right.ino()
}

#[cfg(not(unix))]
fn same_directory(_: &fs::Metadata, _: &fs::Metadata) -> bool { false }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
