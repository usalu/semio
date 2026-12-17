//! 🛟️ Evidence classification for tank bunding under EN 1998-4:2006 §4.6.1.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrangement {
    Individual,
    Shared,
    Missing,
    SharedSingle,
    SharedSevere,
    Unverified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Integrity {
    LeakTight,
    Leakage,
    Unverified,
}

/// 🧾 Classifies the documented layout and the enclosed system’s separate seismic integrity assessment.
pub fn assess(scope: &str, layout_source: &str, layout: &str, consequence: &str, integrity: &str, integrity_source: &str) -> (Arrangement, Integrity) {
    if !matches!(scope, "single" | "group") || layout_source.trim().is_empty() {
        return (Arrangement::Unverified, Integrity::Unverified);
    }
    let arrangement = match (scope, layout, consequence) {
        (_, "none", _) => Arrangement::Missing,
        (_, "individual", _) => Arrangement::Individual,
        ("single", "shared", _) => Arrangement::SharedSingle,
        ("group", "shared", "severe") => Arrangement::SharedSevere,
        ("group", "shared", "non-severe") => Arrangement::Shared,
        _ => Arrangement::Unverified,
    };
    let integrity = match (layout, integrity, integrity_source.trim().is_empty()) {
        ("individual" | "shared", "leak-tight", false) => Integrity::LeakTight,
        ("individual" | "shared", "leakage", false) => Integrity::Leakage,
        _ => Integrity::Unverified,
    };
    (arrangement, integrity)
}
