//! 🔗️ External resource references of glTF 2.0 (§3.6.1.1): relative URIs decoded and confined to the asset's own folder. This module
//! performs no I/O: the caller supplies bytes through a [`GltfResourceResolver`].

/// 🧺️ Supplies the bytes of one external resource, keyed by the normalized relative path of [`resolve_relative_uri`].
pub type GltfResourceResolver<'a> = dyn Fn(&str) -> Option<Vec<u8>> + 'a;

/// 🧭️ Percent-decodes a relative URI into a `/`-separated path below the asset folder. Absolute URIs, schemes, drive letters,
/// backslashes and `..` segments are refused, including their encoded forms. Literal query and fragment delimiters are
/// refused; encoded delimiters are decoded as filename characters.
pub fn resolve_relative_uri(uri: &str) -> Result<String, String> {
    let refuse = |reason: &str| Err(format!("gltf uri {uri:?} refused: {reason}"));
    if uri.contains(['?', '#']) {
        return refuse("query and fragment are not allowed");
    }
    let raw = uri.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut at = 0;
    while at < raw.len() {
        if raw[at] == b'%' {
            let Some(byte) = raw.get(at + 1..at + 3).filter(|hex| hex.iter().all(u8::is_ascii_hexdigit)).and_then(|hex| std::str::from_utf8(hex).ok()).and_then(|hex| u8::from_str_radix(hex, 16).ok()) else { return refuse("malformed percent escape") };
            bytes.push(byte);
            at += 3;
        } else {
            bytes.push(raw[at]);
            at += 1;
        }
    }
    let Ok(path) = String::from_utf8(bytes) else { return refuse("percent escapes are not UTF-8") };
    normalize_resource_path(&path).map_err(|reason| format!("gltf uri {uri:?} refused: {reason}"))
}

/// 📁️ Checks normalized filesystem names without interpreting their punctuation as URI syntax.
pub fn is_literal_resource_path(path: &str) -> bool {
    normalize_resource_path(path).is_ok_and(|normalized| normalized == path)
}

fn normalize_resource_path(path: &str) -> Result<String, &'static str> {
    if path.contains(['\\', ':', '\0']) {
        return Err("scheme, drive letter, backslash or NUL");
    }
    if path.starts_with('/') {
        return Err("absolute path");
    }
    let segments: Vec<&str> = path.split('/').filter(|segment| !segment.is_empty() && *segment != ".").collect();
    if segments.contains(&"..") {
        return Err("path traversal");
    }
    if segments.is_empty() {
        return Err("empty path");
    }
    Ok(segments.join("/"))
}
