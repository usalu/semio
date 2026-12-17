//! 🌊️ Project freeboard and reduced-freeboard protection under EN 1998-4:2006 §4.6.2.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Assessment {
    Freeboard { wave: f64, available: f64 },
    Roof,
    Spillway,
    Inadequate,
    Unverified,
}

/// 🪜️ Applies mandatory freeboard before considering a documented alternative protection assessment.
pub fn assess(scope: &str, source: &str, heights: Option<(f64, f64)>, protection: &str, protection_source: &str) -> Assessment {
    let Some((wave, available)) = heights.filter(|(wave, available)| wave.is_finite() && *wave >= 0.0 && available.is_finite() && *available >= 0.0) else {
        return Assessment::Unverified;
    };
    if !matches!(scope, "mandatory" | "ordinary") || source.trim().is_empty() {
        return Assessment::Unverified;
    }
    if scope == "mandatory" || available >= wave || protection == "none" {
        return Assessment::Freeboard { wave, available };
    }
    if protection_source.trim().is_empty() {
        return Assessment::Unverified;
    }
    match protection {
        "roof" => Assessment::Roof,
        "spillway" => Assessment::Spillway,
        "inadequate" => Assessment::Inadequate,
        _ => Assessment::Unverified,
    }
}
