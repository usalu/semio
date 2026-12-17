//! 🧱️ Pipeline dynamic model evidence under EN 1998-4 §5.4.1(1)P.

#[derive(Debug, PartialEq, Eq)]
pub enum Assessment<'a> {
    Included,
    Omitted,
    Unreviewed,
    MissingRationale,
    Inapplicable(&'a str),
}

/// 📋️ Recognizes exclusions only for factors with an applicable rationale field and documented reason.
pub fn factor<'a>(finding: &str, reason: Option<&'a str>) -> Assessment<'a> {
    match (finding, reason) {
        ("included", _) => Assessment::Included,
        ("omitted", _) => Assessment::Omitted,
        ("not-needed", Some(reason)) if !reason.trim().is_empty() => Assessment::Inapplicable(reason.trim()),
        ("not-needed", Some(_)) => Assessment::MissingRationale,
        _ => Assessment::Unreviewed,
    }
}
