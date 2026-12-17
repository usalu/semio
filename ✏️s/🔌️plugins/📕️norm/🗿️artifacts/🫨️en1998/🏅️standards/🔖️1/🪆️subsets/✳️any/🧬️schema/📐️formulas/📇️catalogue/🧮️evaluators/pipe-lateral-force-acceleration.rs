//! 📈️ Applied lateral acceleration under EN 1998-4 §5.4.2(3).

#[derive(Debug, PartialEq)]
pub enum Assessment {
    OutsideScope,
    Unverified,
    SupportSpectrum { peak: f64, applied: f64 },
    ProjectJustified(f64),
}

fn magnitude(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// 🎚️ Resolves the selected basis for the specified support and direction.
pub fn assess(scope: &str, reference: &str, method: &str, peak: Option<f64>, justified: Option<f64>, justification: &str) -> Assessment {
    if scope == "outside" {
        return Assessment::OutsideScope;
    }
    if scope != "lateral" || reference.trim().is_empty() {
        return Assessment::Unverified;
    }
    match method {
        "support-spectrum" => peak.filter(|value| magnitude(*value)).map_or(Assessment::Unverified, |peak| {
            let applied = 1.5 * peak;
            if applied.is_finite() { Assessment::SupportSpectrum { peak, applied } } else { Assessment::Unverified }
        }),
        "project-justified" if !justification.trim().is_empty() =>
            justified.filter(|value| magnitude(*value)).map_or(Assessment::Unverified, Assessment::ProjectJustified),
        _ => Assessment::Unverified,
    }
}
