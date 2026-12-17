//! 🧭️ Above-ground pipeline seismic analysis evidence under EN 1998-4 §5.4.2.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finding {
    Included,
    Omitted,
    Unreviewed,
    UnconfirmedRoute,
    MissingBasis,
    OutsideScope,
    NoTrigger,
}

fn reported(value: &str) -> Finding {
    match value {
        "included" => Finding::Included,
        "omitted" => Finding::Omitted,
        _ => Finding::Unreviewed,
    }
}

/// 🚧️ Determines the direction and ground-motion evidence independently for an identified pipeline.
pub fn assess(scope: &str, reference: &str, length_m: Option<f64>, geology: &str, topography: &str, directions: &str, variability: &str) -> (Finding, Finding) {
    if scope == "outside" {
        return (Finding::OutsideScope, Finding::OutsideScope);
    }
    if scope != "above-ground" || reference.trim().is_empty() {
        return (Finding::MissingBasis, Finding::MissingBasis);
    }
    let valid_length = length_m.filter(|length| length.is_finite() && *length > 0.0);
    let spatial = if valid_length.is_some_and(|length| length > 600.0) || geology == "present" || topography == "present" {
        reported(variability)
    } else if valid_length.is_some() && geology == "absent" && topography == "absent" {
        Finding::NoTrigger
    } else {
        Finding::UnconfirmedRoute
    };
    (reported(directions), spatial)
}
