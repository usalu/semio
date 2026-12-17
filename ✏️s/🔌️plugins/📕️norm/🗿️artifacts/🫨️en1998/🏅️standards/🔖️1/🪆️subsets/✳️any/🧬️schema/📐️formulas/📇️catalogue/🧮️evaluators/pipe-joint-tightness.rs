//! 💧️ Documented tightness of above-ground pipeline joints under EN 1998-4 §5.6(2)P.

#[derive(Debug, PartialEq, Eq)]
pub enum Assessment {
    OutsideScope,
    MissingCombinedBasis,
    Unreviewed,
    Retained,
    Damage,
}

/// 🧪️ Admits a tightness finding only for matching combined deformation and qualification evidence.
pub fn assess(scope: &str, basis: &str, references: [&str; 3], deformation: Option<(f64, f64)>, finding: &str) -> Assessment {
    if scope == "outside" {
        return Assessment::OutsideScope;
    }
    let valid_deformation = deformation.is_some_and(|(axial, rotation)| axial.is_finite() && rotation.is_finite() && rotation >= 0.0);
    if scope != "above-ground" || basis != "combined-minimum-operating-level" ||
        references.into_iter().any(|reference| reference.trim().is_empty()) || !valid_deformation {
        return Assessment::MissingCombinedBasis;
    }
    match finding {
        "retained" => Assessment::Retained,
        "damage" => Assessment::Damage,
        _ => Assessment::Unreviewed,
    }
}
