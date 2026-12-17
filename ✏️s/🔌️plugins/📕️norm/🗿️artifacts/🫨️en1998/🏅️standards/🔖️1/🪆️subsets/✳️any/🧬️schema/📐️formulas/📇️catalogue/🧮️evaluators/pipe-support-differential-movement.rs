//! ↔️ Relative movement of above-ground pipeline supports under EN 1998-4 §5.3.3.

#[derive(Debug, PartialEq)]
pub enum Assessment {
    OutsideScope,
    NoGroundTrigger,
    Unverified,
    GroundMovement(f64),
    SeismicResponse(f64),
    AbsoluteEnvelope(f64),
}

fn magnitude(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// 🪢️ Resolves the documented motion by arrangement and bounds the relative component with the sum of absolute peaks.
pub fn assess(support: &str, ground: &str, reference: &str, method: &str, relative: Option<f64>, peaks: Option<(f64, f64)>) -> Assessment {
    if support == "outside" {
        return Assessment::OutsideScope;
    }
    if reference.trim().is_empty() {
        return Assessment::Unverified;
    }
    let measured = relative.filter(|value| magnitude(*value));
    match (support, ground, method, measured) {
        ("ground", "unlikely", _, _) => Assessment::NoGroundTrigger,
        ("ground", "likely", "ground-evaluation", Some(value)) => Assessment::GroundMovement(value),
        ("structures", _, "relative-response", Some(value)) => Assessment::SeismicResponse(value),
        ("structures", _, "absolute-envelope", _) => peaks
            .filter(|(first, second)| magnitude(*first) && magnitude(*second))
            .map(|(first, second)| first + second)
            .filter(|sum| magnitude(*sum))
            .map_or(Assessment::Unverified, Assessment::AbsoluteEnvelope),
        _ => Assessment::Unverified,
    }
}
