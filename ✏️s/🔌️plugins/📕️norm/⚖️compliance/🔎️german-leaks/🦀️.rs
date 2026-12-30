//! 🔎️ Finds German check texts that still read as English.

const ENGLISH_MARKERS: &[&str] = &[
    "the", "and", "of", "for", "not", "with", "is", "are", "to", "must", "missing", "input", "exceeds", "check", "value", "unknown", "required", "should", "than", "from", "which", "does", "has", "have", "below", "above", "within", "increase", "reduce", "raise", "limit", "load", "length", "width", "thickness", "height", "increases", "applies", "only", "outside", "range", "needs", "give", "series", "case", "member", "section", "resistance", "design",
];

const GERMAN_MARKERS: &[&str] = &[
    "der", "die", "das", "und", "oder", "nicht", "mit", "für", "von", "ist", "sind", "muss", "fehlt", "eingaben", "fehlen", "zu", "bei", "auf", "dem", "den", "ein", "eine", "unbekannte", "unbekannter", "unbekanntes", "erforderlich", "zulässig", "kein", "keine", "über", "unter", "zwischen", "als", "nach", "aus", "im", "wird", "werden", "erhöhen", "verringern", "dicke", "länge", "breite", "höhe", "last", "nachweis", "bauteil", "wert", "eingabe",
];

/// 🔎️ Whether `text` reads as an English sentence: ASCII-only words of three or more letters (symbols, units, numbers and ids such as `case-equ-01` or `a:b` are not words), at least one English marker word and no German marker word. Used by the German-rendering tests; symbols and units are the allowlist.
pub fn looks_english(text: &str) -> bool {
    let is_id = |token: &str| token.chars().any(|c| c.is_ascii_digit() || matches!(c, '-' | '_' | ':' | '/' | '#' | '[' | '='));
    let words: Vec<String> = text.split_whitespace().map(|token| token.trim_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '(' | ')' | '"'))).filter(|token| !is_id(token)).flat_map(|token| token.split(|c: char| !c.is_alphabetic() && c != '\'')).filter(|word| word.chars().count() >= 3).map(str::to_lowercase).collect();
    if words.len() < 2 || text.chars().any(|c| c.is_alphabetic() && !c.is_ascii()) {
        return false;
    }
    words.iter().any(|word| ENGLISH_MARKERS.contains(&word.as_str())) && !words.iter().any(|word| GERMAN_MARKERS.contains(&word.as_str()))
}

/// 🇩🇪️ Every German text of `checks` (titles, explanations, remedy actions, subject labels) that still reads as English, as `check id: text`.
pub fn german_check_leaks(checks: &[crate::CheckResult]) -> Vec<String> {
    let mut leaks = Vec::new();
    for check in checks {
        let texts = [&check.title.de, &check.explanation.de, &check.subject.label.de].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action.de));
        for text in texts {
            if looks_english(text) {
                leaks.push(format!("{}: {text}", check.id));
            }
        }
    }
    leaks
}

/// 🇩🇪️ [`german_check_leaks`] over a whole report.
pub fn german_leaks(report: &crate::CheckReport) -> Vec<String> {
    german_check_leaks(&report.checks)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
