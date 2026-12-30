//! 📐️ Project a documented rigid differential ground displacement into the pipe frame under EN 1998-4 Annex B.1.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};

/// 🧭️ Resolve moving-side minus reference-side displacement into the directed pipe axes.
pub fn project(shift_m: [f64; 3], heading_deg: f64, inclination_deg: f64) -> Option<[f64; 3]> {
    if !shift_m.into_iter().all(f64::is_finite)
        || !(0.0..=360.0).contains(&heading_deg)
        || !(-90.0..=90.0).contains(&inclination_deg)
    {
        return None;
    }
    let [x, y, z] = shift_m;
    let (sin_heading, cos_heading) = heading_deg.to_radians().sin_cos();
    let (sin_incline, cos_incline) = inclination_deg.to_radians().sin_cos();
    let along_plan = x * cos_heading + y * sin_heading;
    let local = [
        along_plan * cos_incline + z * sin_incline,
        y * cos_heading - x * sin_heading,
        z * cos_incline - along_plan * sin_incline,
    ];
    local.into_iter().all(f64::is_finite).then_some(local)
}

/// 🪨️ Shows documented boundary displacements for the subsequent affected-segment response model.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("pipe_fault_shift_basis").unwrap_or("");
    let reference = q.t("pipe_fault_shift_reference").unwrap_or("").trim();
    let summary = |key, status, steps| Row::evidence(key, "Rigid fault displacement model", "Modell des starren Versatzes an der Verwerfung", status, steps);
    if basis == "outside" {
        return Ok(vec![summary("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The rigid displacement idealization does not apply to the modelled crossing.",
            "Das Modell des starren Versatzes ist auf die betrachtete Querung nicht anwendbar.",
        ))]);
    }
    let offsets = || {
        if basis != "rigid" || reference.is_empty() {
            return None;
        }
        project(
            [q.n("pipe_fault_shift_x").ok()?, q.n("pipe_fault_shift_y").ok()?, q.n("pipe_fault_shift_z").ok()?],
            q.n("pipe_fault_shift_heading").ok()?,
            q.n("pipe_fault_shift_inclination").ok()?,
        )
    };
    let Some([along, side, normal]) = offsets() else {
        return Ok(vec![summary("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the fault location, affected extent and displacement scenario. Enter the signed ground movement in the survey axes and the directed pipe heading and inclination.",
            "Lage der Verwerfung, Größe des betroffenen Bereichs und Verschiebungsszenario angeben. Vorzeichenbehaftete Bodenverschiebung in den Vermessungsachsen sowie die gerichtete Achslage und Neigung der Rohrleitung eingeben.",
        ))]);
    };
    let rows = [
        ("axial", "Axial ground displacement", "Axialer Bodenversatz", along),
        ("side", "Ground displacement to the left of the pipe axis in plan", "Bodenversatz links der Rohrachse im Grundriss", side),
        ("normal", "Ground displacement normal to the pipe in the vertical plane", "Bodenversatz normal zur Rohrachse in der Vertikalebene", normal),
    ];
    Ok(rows.into_iter().map(|(key, en, de, shift)| Row::evidence(
        key, en, de, CheckStatus::Info, LocalizedCopy::new(
            format!("{shift:+.6} m. Ground displacement scenario {reference}."),
            format!("{} m. Szenario der Bodenverschiebung {reference}.", semio_s_plugin_norm_compliance::german_number(format_args!("{shift:+.6}"))),
        ),
    )).collect())
}
