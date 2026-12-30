//! ⭕️ Bounded STEP circle trim derivation in the curve's local orthonormal frame.

/// 🧭️ Resolves distinct endpoints and STEP curve sense into a directed periodic range.
pub fn circle_edge_range(start: [f64; 3], end: [f64; 3], radius: f64, tolerance: f64, same_sense: bool) -> Option<(f64, f64)> {
    if !radius.is_finite() || radius <= 0.0 || !tolerance.is_finite() || tolerance <= 0.0 || tolerance >= radius || start.iter().chain(end.iter()).any(|x| !x.is_finite()) { return None; }
    let angle = |p: [f64; 3]| {
        let radial = p[0].hypot(p[1]);
        if p[2].abs() > tolerance || (radial - radius).abs() > tolerance { None } else { Some(p[1].atan2(p[0]).rem_euclid(std::f64::consts::TAU)) }
    };
    let (a, b) = (angle(start)?, angle(end)?);
    let delta = (b - a).rem_euclid(std::f64::consts::TAU);
    if 2.0 * radius * (delta * 0.5).sin().abs() <= tolerance { return None; }
    Some((a, if same_sense { a + delta } else { a + delta - std::f64::consts::TAU }))
}
