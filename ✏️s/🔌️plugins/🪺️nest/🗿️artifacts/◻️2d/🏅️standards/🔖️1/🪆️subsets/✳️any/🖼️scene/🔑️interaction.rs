//! 🔑️ Scene and editor identities for physical copies.

/// 📦️ The selection id of a placed or waiting planar copy.
pub fn copy_id(part: &str, copy: u32) -> String {
    format!("copy:{part}#{copy}")
}

/// 📏️ The selection id of a physical linear copy.
pub fn linear_id(part: &str, copy: u32) -> String {
    format!("linear:copy:{part}#{copy}")
}

/// 🖱️ Parses a planar copy selection without interpreting a stock or part id.
pub fn parse_copy(id: &str) -> Option<(&str, u32)> {
    parse_pair(id.strip_prefix("copy:")?)
}

/// 🪢️ Parses a linear copy selection without interpreting a curve control.
pub fn parse_linear(id: &str) -> Option<(&str, u32)> {
    parse_pair(id.strip_prefix("linear:copy:")?)
}

fn parse_pair(id: &str) -> Option<(&str, u32)> {
    let (part, suffix) = id.rsplit_once('#')?;
    let copy: u32 = suffix.parse().ok()?;
    if part.is_empty() || suffix.is_empty() || (suffix.len() > 1 && suffix.starts_with('0')) || !suffix.bytes().all(|value| value.is_ascii_digit()) { return None; }
    Some((part, copy))
}
