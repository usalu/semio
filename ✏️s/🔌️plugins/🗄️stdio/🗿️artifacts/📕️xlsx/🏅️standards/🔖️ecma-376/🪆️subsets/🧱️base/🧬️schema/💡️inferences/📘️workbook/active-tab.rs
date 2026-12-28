//! 🧭 XML Schema lexical parsing and visible fallback for a saved worksheet tab.

/// 🔢 Parses an XML Schema unsignedInt after XML whitespace collapse.
pub fn parse(value: &str) -> Option<usize> {
    let value = value.trim_matches([' ', '\t', '\r', '\n']);
    let value = if let Some(negative) = value.strip_prefix('-') {
        if negative.is_empty() || !negative.bytes().all(|byte| byte == b'0') { return None; }
        "0"
    } else { value };
    usize::try_from(value.parse::<u32>().ok()?).ok()
}

/// 👁️ Selects the saved physical tab only if visible, otherwise the first visible tab.
pub fn select(visible: &[bool], active: Option<usize>) -> Option<usize> {
    active.filter(|index| visible.get(*index) == Some(&true)).or_else(|| visible.iter().position(|value| *value))
}
