//! 📐 EN 1993-1-8:2005 §3.10.3 and Table 3.8, one-leg angle net-section resistance.

use super::{documented, Inputs};
use semio_s_plugin_norm_compliance::Refusal;

/// 🔖️ A number of Table 3.8 from the registry: its row below `ndp.en1993.1-8.3.10.3.`.
fn row(key: &str) -> f64 {
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1993.1-8.3.10.3.{key}"))
}

/// 🔩 Returns the resistance for the documented single-row angle, without assessing other joint limit states.
pub fn angle_resistance(q: &Inputs<'_>) -> Result<f64, Refusal> {
    if q.t("angle_one_leg_basis")? != "confirmed" {
        return Err(Refusal::new("en1993.angle.basis", &["angle_one_leg_basis"], "Confirm that a single angle is connected by one leg with one row of bolts and that the net area applies", "Bestätigen, dass ein einzelner Winkel an einem Schenkel mit einer Schraubenreihe angeschlossen ist und die Nettofläche gilt"));
    }
    documented(q, "angle_one_leg_source")?;
    let bolts = q.t("angle_one_leg_count")?;
    let d0 = q.positive("angle_one_leg_d0")?;
    let fu = q.positive("angle_one_leg_fu")?;
    let gamma = q.positive("angle_one_leg_gamma")?;
    let (numerator, section) = match bolts {
        "one" => {
            let edge = q.positive("angle_one_leg_edge")?;
            let t = q.positive("angle_one_leg_thickness")?;
            let width = edge - 0.5 * d0;
            if width <= 0.0 {
                return Err(Refusal::new("en1993.angle.edge", &["angle_one_leg_edge", "angle_one_leg_d0"], "The edge distance must be greater than half the hole diameter", "Der Randabstand muss größer als der halbe Lochdurchmesser sein"));
            }
            (2.0 * width * t * fu, "angle_one_leg_thickness")
        }
        "two" | "three-plus" => {
            let pitch = q.positive("angle_one_leg_pitch")?;
            let area = q.positive("angle_one_leg_net_area")?;
            let ratio = pitch / d0;
            if !ratio.is_finite() {
                return Err(Refusal::inconsistent(&["angle_one_leg_pitch", "angle_one_leg_d0"]));
            }
            let start = row(if bolts == "two" { "beta-2.short" } else { "beta-3.short" });
            let pitch_limit = row("pitch");
            let fraction = ((ratio - pitch_limit) / pitch_limit).clamp(0.0, 1.0);
            let beta = start + (row("beta.long") - start) * fraction;
            (beta * area * fu, "angle_one_leg_net_area")
        }
        _ => return Err(Refusal::not_offered("angle_one_leg_count", bolts)),
    };
    let resistance = numerator / gamma;
    (resistance.is_finite() && resistance > 0.0).then_some(resistance).ok_or_else(|| Refusal::inconsistent(&[section, "angle_one_leg_fu", "angle_one_leg_gamma"]))
}
