//! ⚓ EN 1998-4:2006 §3.5.2.3(1)P matching anchor-connection resistances.

/// ⚖️ The common required resistance and each independently documented connection resistance.
pub fn connection_resistances(confirmed: bool, source: &str, anchor: Option<f64>, structure: Option<f64>, foundation: Option<f64>) -> [Option<(f64, f64)>; 2] {
    let demand = anchor.filter(|v| confirmed && !source.trim().is_empty() && v.is_finite() && *v > 0.0).map(|v| 1.25 * v).filter(|v| v.is_finite());
    [structure, foundation].map(|connection| demand.zip(connection.filter(|v| v.is_finite() && *v >= 0.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nonfinite_resistances_never_produce_a_verified_comparison() {
        assert_eq!(connection_resistances(true, "source", Some(f64::NAN), Some(1.0), Some(1.0)), [None, None]);
        assert_eq!(connection_resistances(true, "source", Some(1.0), Some(f64::INFINITY), Some(2.0)), [None, Some((1.25, 2.0))]);
    }
}
