//! 🔑️ The deduplication fingerprint and the token similarity of two summaries.
//!
//! @see https://en.wikipedia.org/wiki/Jaccard_index

use semio_framework_repo_events::digest;

const STOP_WORDS: &[&str] = &[
    "and", "are", "but", "can", "cannot", "did", "does", "for", "from", "got", "has", "have", "its", "not", "that", "the", "then", "there", "they", "this", "was", "were", "when", "which", "while", "will", "with", "after", "before", "into", "than",
];

/// 🧮️ The sorted, deduplicated tokens of a text: lowercase alphanumeric runs of three characters or more that are no stop word.
pub fn tokens(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase();
    let mut found: Vec<String> = lowered
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| token.chars().count() >= 3 && !STOP_WORDS.contains(token))
        .map(str::to_owned)
        .collect();
    found.sort();
    found.dedup();
    found
}

/// 🧼️ The normalized form of a text: its tokens joined by one space.
pub fn normalize(text: &str) -> String {
    tokens(text).join(" ")
}

/// 🔐️ `sha256(category \n normalized(area) \n normalized(summary))` as lowercase hex.
pub fn fingerprint(category: &str, area: &str, summary: &str) -> String {
    digest(format!("{category}\n{}\n{}", normalize(area), normalize(summary)).as_bytes())
}

/// 📏️ The Jaccard index of two sorted token sets; zero when both are empty.
pub fn jaccard(left: &[String], right: &[String]) -> f64 {
    let shared = left.iter().filter(|token| right.binary_search(token).is_ok()).count();
    let union = left.len() + right.len() - shared;
    if union == 0 { 0.0 } else { shared as f64 / union as f64 }
}
