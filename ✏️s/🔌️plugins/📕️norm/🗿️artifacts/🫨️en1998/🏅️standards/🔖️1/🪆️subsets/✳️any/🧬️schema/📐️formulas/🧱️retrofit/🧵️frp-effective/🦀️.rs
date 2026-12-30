//! 🧵 Corrected EN 1998-3:2005/AC:2013 A.35 and A.36 informational FRP parameters.

/// 🧮 Computes effectiveness, FRP ratio, effective stress in MPa and the dimensionless confinement parameter.
pub fn effective_frp(basis: &str, source: &str, material: &str, width: f64, height: f64, radius: f64, thickness: f64, modulus: f64, strength: f64, concrete: f64) -> Option<(f64, f64, f64, f64)> {
    if basis != "confirmed" || source.trim().is_empty() || ![width, height, radius, thickness, modulus, strength, concrete].into_iter().all(|v| v.is_finite() && v > 0.0) || 2.0 * radius > width.min(height) { return None; }
    let strain = match material { "carbon" | "aramid" => 0.015, "glass" => 0.02, _ => return None };
    let rho = 2.0 * thickness / width;
    let alpha = 1.0 - ((width - 2.0 * radius).powi(2) + (height - 2.0 * radius).powi(2)) / (3.0 * width * height);
    let cap = strength.min(modulus * strain);
    let reduction = (0.7 * rho * cap / concrete).min(0.5);
    let effective = cap * (1.0 - reduction);
    let parameter = alpha * rho * effective / concrete;
    ([alpha, rho, effective, parameter].into_iter().all(|v| v.is_finite() && v > 0.0) && alpha <= 1.0).then_some((alpha, rho, effective, parameter))
}

#[cfg(test)]
#[test]
fn corrected_effective_frp_vectors() {
    for line in include_str!("../frp-effective.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let n = |index: usize| c[index].parse::<f64>().unwrap();
        match effective_frp("confirmed", "source", c[1], n(2), n(3), n(4), n(5), n(6), n(7), n(8)) {
            Some(actual) => for (value, expected) in [actual.0, actual.1, actual.2, actual.3].into_iter().zip(&c[9..]) { assert!((value-expected.parse::<f64>().unwrap()).abs()<1e-9, "{}", c[0]); },
            None => assert_eq!(&c[9..], ["NA", "NA", "NA", "NA"]),
        }
    }
}

#[cfg(test)]
#[test]
fn rejects_undocumented_or_nonfinite_basis() {
    assert!(effective_frp("unconfirmed", "source", "carbon", 300.0, 400.0, 20.0, 1.2, 165000.0, 3000.0, 30.0).is_none());
    assert!(effective_frp("confirmed", " ", "carbon", 300.0, 400.0, 20.0, 1.2, 165000.0, 3000.0, 30.0).is_none());
    assert!(effective_frp("confirmed", "source", "carbon", f64::NAN, 400.0, 20.0, 1.2, 165000.0, 3000.0, 30.0).is_none());
}
