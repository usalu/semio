//! 🛠️ Plastic hinge rotation for an unanchored cylindrical steel tank under EN 1998-4 Annex A.9.5.

pub enum Assessment {
    Rotation { demand: f64, capacity: f64, passes: bool },
    NoUplift,
    Unverified,
}

pub struct Geometry {
    pub radius: Option<f64>,
    pub separation: Option<f64>,
    pub uplift: Option<f64>,
}

/// 🧮️ Applies the strict A.61 comparison to a documented partial base separation.
pub fn assess(basis: &str, source: &str, geometry: Geometry, project_capacity: Option<f64>, capacity_source: &str) -> Assessment {
    if source.trim().is_empty() {
        return Assessment::Unverified;
    }
    let Geometry { radius, separation, uplift } = geometry;
    if basis == "no-uplift" {
        return if uplift.is_none_or(|value| value == 0.0) && separation.is_none_or(|value| value == 0.0) {
            Assessment::NoUplift
        } else {
            Assessment::Unverified
        };
    }
    let capacity = match basis {
        "annex-020" => 0.20,
        "project" if !capacity_source.trim().is_empty() => project_capacity.unwrap_or(0.0),
        _ => return Assessment::Unverified,
    };
    let (Some(radius), Some(separation), Some(uplift)) = (radius, separation, uplift) else {
        return Assessment::Unverified;
    };
    if [radius, separation, uplift, capacity].into_iter().any(|value| !value.is_finite() || value <= 0.0) {
        return Assessment::Unverified;
    }
    let proportion = separation / radius;
    if proportion >= 2.0 {
        return Assessment::Unverified;
    }
    let demand = (uplift / separation) * (2.0 - 0.5 * proportion);
    if !demand.is_finite() {
        return Assessment::Unverified;
    }
    let roundoff = (4.0 * f64::EPSILON) * demand.max(capacity);
    Assessment::Rotation { demand, capacity, passes: capacity - demand > roundoff }
}
