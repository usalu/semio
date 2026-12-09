//! 📅️ Bundle day lines read from micro-commit messages and rendered with computed metric suffixes.

use super::bundle_model::{day_len, Delta, CLOCK, METRIC};
use super::metrics::format::format_bundle_metric_suffixes;

fn timestamp_day(line: &str) -> Option<&str> {
    let length = day_len(line)?;
    line[length..].starts_with(CLOCK).then(|| &line[..length])
}

/// 🎆️ The calendar day inside a micro-commit subject.
pub fn extract_from_subject(subject: &str) -> Option<String> {
    super::bundle_model::find_day(subject.trim()).map(str::to_owned)
}

/// 📅️ The calendar day of the first body timestamp line.
pub fn extract_from_body(body: &str) -> Option<String> {
    body.split('\n').map(str::trim).find(|line| timestamp_day(line).is_some()).and_then(timestamp_day).map(str::to_owned)
}

/// 📆️ The calendar day of a commit: the body timestamp, else the subject.
pub fn extract_from_commit(subject: &str, body: &str) -> Option<String> {
    extract_from_body(body).or_else(|| extract_from_subject(subject))
}

/// 🧹️ Strips hand-written metrics from a day line.
pub fn normalize_date_line(line: &str) -> String {
    let trimmed = line.trim();
    trimmed.find(METRIC).map_or(trimmed, |index| &trimmed[..index]).trim().to_owned()
}

/// 🗓️ A day line with its computed metric suffixes.
pub fn format_bundle_date_line(date_line: &str, uloc: &Delta, size: &Delta, uloc_bloc: i64, size_bloc: i64) -> String {
    format!("{}{}", normalize_date_line(date_line), format_bundle_metric_suffixes(uloc, size, uloc_bloc, size_bloc))
}

