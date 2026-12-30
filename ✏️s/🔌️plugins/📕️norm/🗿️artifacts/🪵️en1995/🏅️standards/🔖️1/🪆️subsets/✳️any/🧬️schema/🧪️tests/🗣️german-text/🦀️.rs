//! 🗣️ What must not stand in a German text of EN 1995: a decimal point, an English word of a calculation step and a stored choice in place of its label.

use semio_s_artifact_norm_en1995_schema::checks::timber::case_inputs::VOCABULARY;
use std::collections::BTreeSet;

const ENGLISH: &[&str] = &["vs", "with", "at", "limit", "governing", "required", "provided", "years", "persons", "unverified", "above", "predrilled", "loss", "withdrawal", "anchorage", "rigid", "after", "edge", "block"];

const UNITS: &[&str] = &["mm", "cm", "m", "N", "kN", "kNm", "MPa", "N/mm", "min", "Hz", "kg", "%", "°"];

/// 🏷️ The stored choices that differ from both labels and are no German word of their label.
pub fn stored_words() -> BTreeSet<&'static str> {
    let choices = VOCABULARY.iter().flat_map(|row| row.choices.iter());
    choices.filter(|choice| choice.value.len() > 3 && choice.value != choice.en && !words(choice.de).any(|word| word.eq_ignore_ascii_case(choice.value))).map(|choice| choice.value).collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-'))).filter(|word| !word.is_empty())
}

/// 📏️ Whether a number between `before` and `after` is a value: it follows a sign of comparison or a unit follows it.
fn measured(before: &str, after: &str) -> bool {
    let unit = after.trim_start();
    before.trim_end().ends_with(['=', '≤', '≥', '<', '>']) || UNITS.iter().any(|name| unit.strip_prefix(name).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric)))
}

/// 🔎️ The first part of `text` that is not German; clause and table numbers and the ids of registry rows keep their point.
pub fn leak(text: &str, stored: &BTreeSet<&'static str>) -> Option<String> {
    let text = &text.split_whitespace().filter(|word| !word.trim_start_matches('(').starts_with("ndp.")).collect::<Vec<_>>().join(" ");
    let decimal = text.split(|c: char| !(c.is_ascii_digit() || c == '.')).map(|token| token.trim_matches('.')).find(|token| {
        let at = token.as_ptr() as usize - text.as_ptr() as usize;
        token.split_once('.').is_some_and(|(whole, part)| !part.contains('.') && (whole == "0" || part.len() >= 3 || measured(&text[..at], &text[at + token.len()..])))
    });
    decimal.or_else(|| words(text).find(|word| ENGLISH.contains(word) || stored.contains(*word))).map(str::to_owned)
}
