//! 🏷️ Bundle scope labels: emoji clusters plus a lowercase area name.

use super::bundle_model::{is_date_section, FLAG, MERGE, METRIC};
use super::emoji_presentation::{cluster_count, cluster_len, is_pictographic, leading_cluster_count};

const RESERVED_BLOCKLIST: [&str; 4] = ["uloc", "repo", "the", "and"];
const TOTAL: &str = "🔢\u{FE0F}";

/// 🔢️ Leading emoji clusters on a line.
pub fn leading_emoji_cluster_count(line: &str) -> usize {
    leading_cluster_count(line.trim())
}

/// 🔖️ Emoji clusters anywhere on a line.
pub fn emoji_cluster_count_in_line(line: &str) -> usize {
    cluster_count(line)
}

/// 🧹️ Strips hand-written metrics and reserved bundle and tag emojis from a scope line.
pub fn normalize_bundle_scope_label(line: &str) -> String {
    let trimmed = line.trim();
    let cut = trimmed.find(METRIC).map_or(trimmed, |index| &trimmed[..index]);
    cut.replace(MERGE, "").replace(FLAG, "").trim().to_owned()
}

/// 🏷️ ASCII tokens of a bundle emoji label, used internally to match git paths.
pub fn label_path_tokens(label: &str) -> Vec<String> {
    let spaced: String = normalize_bundle_scope_label(label).chars().map(|c| if is_pictographic(c) { ' ' } else { c }).collect();
    spaced
        .trim()
        .to_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|token| token.len() >= 2 && !RESERVED_BLOCKLIST.contains(token))
        .map(str::to_owned)
        .collect()
}

fn reserved(text: &str) -> bool {
    text.contains(MERGE) || text.contains(FLAG) || text.contains(METRIC) || text.contains(TOTAL)
}

/// 📦️ A scope line: two or more emojis, or one emoji plus a lowercase technology slug.
pub fn is_bundle_scope_line(line: &str) -> bool {
    let t = normalize_bundle_scope_label(line);
    if t.is_empty() || is_date_section(&t) || t.contains('/') || t.contains('|') || reserved(&t) {
        return false;
    }
    match cluster_count(&t) {
        0 => false,
        1 => {
            let after = cluster_len(&t).map_or(t.as_str(), |length| &t[length..]);
            (3..=25).contains(&after.len()) && after.starts_with(|c: char| c.is_ascii_lowercase()) && after.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        }
        _ => true,
    }
}

/// 🚫️ Validates a bundle scope label before parsing.
pub fn bundle_scope_label_error(line: &str) -> Option<String> {
    let raw = line.trim();
    if raw.contains('|') || raw.contains('/') {
        return Some("commit: bundle scope must be emoji + area name only — no paths or `|`".to_owned());
    }
    if reserved(raw) {
        return Some("commit: bundle scope must not include 🔀️ 🚩️ 📊️metric or 🔢️ — script adds subject and metrics".to_owned());
    }
    let norm = normalize_bundle_scope_label(raw);
    if norm.is_empty() {
        return Some("commit: empty bundle scope after removing reserved emojis".to_owned());
    }
    if label_path_tokens(&norm).is_empty() {
        return Some("commit: bundle scope needs an area name after emojis (e.g. 🏘️compose✍️sketchpad, 🥅️framework, 🖱️ui⚛️react)".to_owned());
    }
    if !is_bundle_scope_line(&norm) {
        return Some(format!("commit: invalid bundle scope: {raw}"));
    }
    None
}
