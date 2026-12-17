//! 🧷️ Documented evaluation of the wall-to-base corner under EN 1998-4 Annex A.10.1.

#[derive(Debug, PartialEq, Eq)]
pub enum Assessment {
    Verified,
    Deficient,
    Incomplete,
    UnverifiedBasis,
}

/// 📋️ Requires a matched seismic analysis and project acceptance basis for the assessed connection.
pub fn assess(anchorage: &str, location: &str, analysis: &str, criteria: &str, stress: &str, strain: &str) -> Assessment {
    if !matches!(anchorage, "anchored" | "unanchored") || [location, analysis, criteria].into_iter().any(|value| value.trim().is_empty()) {
        return Assessment::UnverifiedBasis;
    }
    match (stress, strain) {
        ("deficient", _) | (_, "deficient") => Assessment::Deficient,
        ("acceptable", "acceptable") => Assessment::Verified,
        _ => Assessment::Incomplete,
    }
}
