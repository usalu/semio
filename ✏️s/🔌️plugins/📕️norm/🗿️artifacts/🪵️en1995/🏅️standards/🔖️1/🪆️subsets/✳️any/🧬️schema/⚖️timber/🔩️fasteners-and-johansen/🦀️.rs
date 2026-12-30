//! 🔩️ Fasteners of the EN 1995 timber checks: the characteristic embedment and yield values, the Johansen load-carrying capacities, the effective number and the spacing minima. See [`super`].

use super::*;

pub fn residual_bh(b_m: f64, h_m: f64, d_ef: f64) -> (f64, f64) {
    ((b_m - 2.0 * d_ef).max(0.0), (h_m - 2.0 * d_ef).max(0.0))
}

/// 🧭️ The angle in degrees between the load of a connection and the grain; `None` while its direction or the angle is not entered.
pub fn connection_angle_deg(c: &TimberConnection) -> Option<f64> {
    use semio_s_artifact_norm_en1995_model::LoadDirection;
    match c.load_direction {
        LoadDirection::NotEntered => None,
        LoadDirection::AlongGrain => Some(0.0),
        LoadDirection::AtAngle => Some(c.load_angle_rad.to_degrees()).filter(|angle| positive(*angle)),
    }
}

/// 🌳️ The kind of wood of a strength class, which sets the embedment strength across the grain (EN 1995-1-1 8.5.1.1, Expression 8.33).
pub fn wood_of(class: &str) -> &'static str {
    match strength_row(class) {
        Some(row) if row.product == TimberProduct::Lvl => "lvl",
        Some(row) if row.hardwood => "hardwood",
        _ => "softwood",
    }
}

/// 📏 Tables 8.2 – 8.5 minima `(a1, a3,t, a4,t)` in metres at the entered load angle, along the grain without one.
pub fn spacing_minima(c: &TimberConnection) -> (f64, f64, f64) {
    use semio_s_artifact_norm_en1995_model::FastenerType as F;
    let kind = match c.fastener_type { F::Nail | F::Screw => "nail", F::Bolt => "bolt", F::Dowel => "dowel" };
    let rho = properties_for_class(c.strength_class.id()).map(|p| p.rho_k).unwrap_or(350.0);
    let table = spacing_table(kind, c.diameter_m * 1000.0, connection_angle_deg(c).unwrap_or(0.0), rho);
    let pick = |name: &str| table.iter().find(|r| r.0 == name).map(|r| r.1).unwrap_or(0.0) / 1000.0;
    (pick("a1"), pick("a3t"), pick("a4t"))
}
