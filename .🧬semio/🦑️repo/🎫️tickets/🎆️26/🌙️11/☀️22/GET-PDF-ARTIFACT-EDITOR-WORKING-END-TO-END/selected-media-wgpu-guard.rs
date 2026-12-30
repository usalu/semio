//! 🛡️ Detached selected-media native authority and descriptor guard candidate.

#[derive(Debug, PartialEq, Eq)]
pub struct SelectedAuthority<'a> {
    pub controller: &'a str, pub plugin: &'a str, pub app: &'a str, pub instance: u32,
    pub parent: &'a str, pub revision: [u8; 32], pub id: &'a str,
}

pub fn matches_owner(expected: &SelectedAuthority<'_>, actual: &SelectedAuthority<'_>) -> bool {
    !expected.controller.is_empty() && !expected.plugin.is_empty() && !expected.app.is_empty()
        && !expected.parent.is_empty() && !expected.id.is_empty() && expected.id.len() <= 4096
        && expected == actual
}

fn length(input: &[u8], offset: &mut usize) -> Option<usize> {
    let first = *input.get(*offset)?; *offset += 1;
    if first < 128 { return Some(first as usize); }
    let second = *input.get(*offset)?; *offset += 1;
    if second == 0 || second > 32 { return None; }
    let value = (first as usize & 127) | ((second as usize) << 7);
    (value <= 4096).then_some(value)
}

pub fn selected_filename<'a>(input: &'a [u8], expected_id: &str, expected_revision: &[u8; 32]) -> Option<&'a str> {
    if input.first() != Some(&1) { return None; }
    let mut at = 1;
    let id_len = length(input, &mut at)?;
    let end = at.checked_add(id_len)?;
    if input.get(at..end)? != expected_id.as_bytes() || id_len == 0 { return None; }
    at = end;
    let end = at.checked_add(32)?;
    if input.get(at..end)? != expected_revision { return None; }
    at = end;
    let name_len = length(input, &mut at)?;
    let end = at.checked_add(name_len)?;
    if end != input.len() || name_len == 0 { return None; }
    let name = std::str::from_utf8(input.get(at..end)?).ok()?;
    if name == "." || name == ".." || name.chars().any(|c| c == '/' || c == '\\' || c == '\0' || c.is_control()) { return None; }
    Some(name)
}
