//! 🛢️ EN 1998-4:2006 §4.5.1.3(3) tank attachment elastic limit.

/// ⚖️ Compare a matched force and elastic limit using the explicitly selected factor; a factor below 1 would reduce the action instead of amplifying it and gives no verdict.
pub fn elastic_limit(confirmed: bool, source: &str, factor: Option<f64>, action: Option<f64>, limit: Option<f64>) -> Option<(f64, f64)> {
    if !confirmed || source.trim().is_empty() { return None; }
    let factor = factor.filter(|v| v.is_finite() && *v >= 1.0)?;
    let action = action.filter(|v| v.is_finite() && *v >= 0.0)?;
    let limit = limit.filter(|v| v.is_finite() && *v > 0.0)?;
    let demand = factor * action;
    demand.is_finite().then_some((demand, limit))
}

/// 📐 Minimum relative displacement from EN 1998-4:2006 §4.5.2.3(1), expression (4.1).
pub fn minimum_pipe_displacement(distance: f64, ground: f64) -> Option<f64> {
    if !distance.is_finite() || distance <= 0.0 || !ground.is_finite() || ground < 0.0 {
        return None;
    }
    let displacement = (distance / 500.0) * ground;
    displacement.is_finite().then_some(displacement)
}

/// 🧷 Checks matched single-mode connection yielding after the assessed displacement is established.
pub fn piping_connection_uls(source: &str, applied: Option<f64>, minimum: Option<f64>, factor: Option<f64>, pipe: Option<f64>, limit: Option<f64>) -> Option<(f64, f64)> {
    let applied = applied.filter(|value| value.is_finite() && *value >= 0.0)?;
    if minimum.is_some_and(|minimum| applied.next_up() < minimum) {
        return None;
    }
    elastic_limit(true, source, factor, pipe.filter(|value| *value > 0.0), limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_force_cases_and_invalid_inputs() {
        for line in include_str!("../🧪️tests/🔬️unit/tank-attachment.tsv").lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            let numbers: Vec<f64> = fields[1..].iter().map(|value| value.parse().unwrap()).collect();
            let pair = elastic_limit(true, "source", Some(numbers[0]), Some(numbers[1]), Some(numbers[2])).unwrap();
            assert!((pair.0 - numbers[3]).abs() < 1e-8, "{}", fields[0]);
            assert_eq!(pair.0 <= pair.1, fields[0] != "fail");
        }
        assert_eq!(elastic_limit(false, "source", Some(1.3), Some(1.0), Some(2.0)), None);
        assert_eq!(elastic_limit(true, " ", Some(1.3), Some(1.0), Some(2.0)), None);
        for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0, 0.99] { assert_eq!(elastic_limit(true, "source", Some(bad), Some(1.0), Some(2.0)), None); }
        assert_eq!(elastic_limit(true, "source", Some(1.3), Some(f64::MAX), Some(2.0)), None);
        assert_eq!(elastic_limit(true, "source", Some(1.3), Some(1.0), Some(0.0)), None);
    }
}
