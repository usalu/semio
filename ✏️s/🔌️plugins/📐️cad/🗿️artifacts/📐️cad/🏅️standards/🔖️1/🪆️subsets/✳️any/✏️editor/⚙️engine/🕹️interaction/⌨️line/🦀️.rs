//! ⌨️ Reading of one submitted action line: typed numbers, keyed transitions and tool names. Numbers follow the
//! fixture of `🖱️ui/🔨️modules/⌨️engagement-keys`.

use super::{InteractionCatalogEntry, KeyedTransition};

/// 🔢️ The value of a typed number with a decimal point or comma, or `None` for any other text.
pub fn parse_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let unsigned = trimmed.strip_prefix('-').unwrap_or(trimmed);
    let separators = unsigned.chars().filter(|character| matches!(character, '.' | ',')).count();
    let digits = unsigned.chars().filter(char::is_ascii_digit).count();
    if digits == 0 || separators > 1 || digits + separators != unsigned.chars().count() {
        return None;
    }
    trimmed.replace(',', ".").parse().ok().filter(|value: &f64| value.is_finite())
}

/// 🔑️ The transition a typed token means: the one with exactly that key, else the one with exactly that event id.
pub fn keyed<'a>(transitions: &'a [KeyedTransition], text: &str) -> Option<&'a KeyedTransition> {
    let typed = text.trim();
    transitions.iter().find(|transition| transition.key.eq_ignore_ascii_case(typed)).or_else(|| transitions.iter().find(|transition| transition.event_kind.eq_ignore_ascii_case(typed)))
}

/// 🧰️ The tool a typed token starts among `entries`: exact key, then exact id, then the id's last segment.
pub fn tool<'a>(entries: &[&'a InteractionCatalogEntry], text: &str) -> Option<&'a InteractionCatalogEntry> {
    let typed = text.trim().to_lowercase();
    entries.iter().find(|entry| entry.key.eq_ignore_ascii_case(&typed))
        .or_else(|| entries.iter().find(|entry| entry.id.eq_ignore_ascii_case(&typed)))
        .or_else(|| entries.iter().find(|entry| entry.id.to_lowercase().ends_with(&format!(".{typed}"))))
        .copied()
}

/// 🏷️ The `shortcut` chords of a transition key: `f` also confirms with Enter, `x` also with Escape, `u` also
/// with Backspace; pointer pseudo keys bind none.
pub fn shortcut(key: &str) -> Option<String> {
    match key.to_lowercase().as_str() {
        "rightclick" => None,
        "f" => Some("f,enter".to_string()),
        "x" => Some("x,escape".to_string()),
        "u" => Some("u,backspace".to_string()),
        "," => None,
        other => Some(other.to_string()),
    }
}

/// 🎹️ How a transition key is shown, with the named key that acts like it.
pub fn key_caps(key: &str) -> String {
    match key.to_lowercase().as_str() {
        "f" => "f ⏎".to_string(),
        "x" => "x Esc".to_string(),
        "u" => "u ⌫".to_string(),
        "tab" => "Tab".to_string(),
        "arrowup" => "↑".to_string(),
        "arrowdown" => "↓".to_string(),
        _ => key.to_string(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
