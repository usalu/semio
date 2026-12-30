//! 🧵️ Partial end-lap effect per EN 1998-3:2005+AC:2013 A.4.4.4(3).

/// 🔢️ The least number of lapped bars and the least wrap length per lap length of the end-lap estimate.
pub const BARS_MIN: f64 = 4.0;
pub const WRAP_PER_LAP: f64 = 1.25;

/// 📏️ Returns the minimum lap in mm and plastic-rotation factor for a documented wrapped end lap.
pub fn estimate(lap: f64, wrap: f64, bar: f64, yield_strength: f64, concrete: f64, confinement: f64, bars: f64) -> Option<(f64, f64)> {
    if ![lap, wrap, bar, yield_strength, concrete, confinement, bars].into_iter().all(f64::is_finite)
        || lap <= 0.0 || wrap < WRAP_PER_LAP * lap || bar <= 0.0 || yield_strength <= 0.0 || concrete <= 0.0
        || confinement < 0.0 || bars < BARS_MIN || bars.fract() != 0.0 { return None; }
    let minimum = bar * yield_strength / ((1.05 + 14.5 * (4.0 / bars) * confinement) * concrete.sqrt());
    if !minimum.is_finite() || minimum <= 0.0 { return None; }
    Some((minimum, (lap / minimum).min(1.0)))
}

#[cfg(test)]
#[test]
fn shared_end_lap_cases() {
    for case in include_str!("../../🧪️tests/🔬️unit/frp-end-lap.tsv").lines().skip(1) {
        let v: Vec<f64> = case.split('\t').map(|cell| cell.parse().unwrap()).collect();
        let (minimum, reduction) = estimate(v[0], v[1], v[2], v[3], v[4], v[5], v[6]).unwrap();
        assert!((minimum - v[7]).abs() < 1e-9 * v[7] && (reduction - v[8]).abs() < 1e-12);
    }
}
