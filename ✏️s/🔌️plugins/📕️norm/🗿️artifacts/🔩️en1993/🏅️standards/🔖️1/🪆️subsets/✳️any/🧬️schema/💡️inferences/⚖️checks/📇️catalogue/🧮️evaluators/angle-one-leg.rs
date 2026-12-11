//! 📐 EN 1993-1-8:2005 §3.10.3 and Table 3.8, one-leg angle net-section resistance.

/// 🔩 Returns the resistance for the documented single-row angle, without assessing other joint limit states.
pub fn angle_resistance(basis: &str, source: &str, bolts: &str, d0: Option<f64>, pitch: Option<f64>, edge: Option<f64>, thickness: Option<f64>, net_area: Option<f64>, fu: Option<f64>, gamma: Option<f64>) -> Option<f64> {
    if basis != "confirmed" || source.trim().is_empty() { return None; }
    let positive = |v: Option<f64>| v.filter(|x| x.is_finite() && *x > 0.0);
    let d0 = positive(d0)?;
    let fu = positive(fu)?;
    let gamma = positive(gamma)?;
    let numerator = match bolts {
        "one" => {
            let edge = positive(edge)?;
            let t = positive(thickness)?;
            let width = edge - 0.5 * d0;
            if width <= 0.0 { return None; }
            2.0 * width * t * fu
        }
        "two" | "three-plus" => {
            let pitch = positive(pitch)?;
            let area = positive(net_area)?;
            let ratio = pitch / d0;
            if !ratio.is_finite() { return None; }
            let start = if bolts == "two" { 0.4 } else { 0.5 };
            let fraction = ((ratio - 2.5) / 2.5).clamp(0.0, 1.0);
            let beta = start + (0.7 - start) * fraction;
            beta * area * fu
        }
        _ => return None,
    };
    let resistance = numerator / gamma;
    (resistance.is_finite() && resistance > 0.0).then_some(resistance)
}
