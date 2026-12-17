//! 🛢️ Radial base-plate membrane stress under EN 1998-4 Annex A.9.4.

pub enum Assessment {
    Estimate(f64),
    AnalysisRequired,
    Unverified,
}

pub struct Plate {
    pub radius: f64,
    pub separation: f64,
    pub thickness: f64,
    pub modulus: f64,
    pub poisson: f64,
    pub pressure: f64,
}

/// 🧮️ Estimates radial membrane stress only on the documented membrane-dominated basis.
pub fn assess(basis: &str, source: &str, plate: Option<Plate>) -> Assessment {
    if source.trim().is_empty() {
        return Assessment::Unverified;
    }
    if basis == "bending" {
        return Assessment::AnalysisRequired;
    }
    let Some(Plate { radius, separation, thickness, modulus, poisson, pressure }) = plate.filter(|_| basis == "membrane") else {
        return Assessment::Unverified;
    };
    if [radius, separation, thickness, modulus].into_iter().any(|value| !value.is_finite() || value <= 0.0)
        || separation / radius >= 2.0 || !(poisson > -1.0 && poisson < 0.5)
        || !pressure.is_finite() || pressure < 0.0 {
        return Assessment::Unverified;
    }
    let radial = pressure.cbrt() * separation.cbrt() / thickness.cbrt();
    let stress = (modulus / (6.0 * (1.0 - poisson * poisson))).cbrt() * radial.powi(2);
    if stress.is_finite() { Assessment::Estimate(stress) } else { Assessment::Unverified }
}
