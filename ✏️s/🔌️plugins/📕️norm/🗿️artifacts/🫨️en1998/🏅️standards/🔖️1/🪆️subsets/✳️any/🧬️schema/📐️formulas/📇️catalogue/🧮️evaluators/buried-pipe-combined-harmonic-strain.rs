//! 🌗️ Phase-compatible axial and single-plane bending strain in welded circular pipe.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, QuantityKind, Row};
use crate::part_4::welded_pipe_strain_limits;

/// 📐️ Finds the maximum absolute strain across both outer fibres over a full period.
pub fn peak_strain(axial: f64, bending: f64, phase_deg: f64) -> Option<f64> {
    if ![axial, bending].into_iter().all(|value| value.is_finite() && value >= 0.0)
        || !(0.0..=360.0).contains(&phase_deg)
    {
        return None;
    }
    let peak = match phase_deg {
        0.0 | 180.0 | 360.0 => axial + bending,
        90.0 | 270.0 => axial.hypot(bending),
        _ => {
            let (sine, cosine) = phase_deg.to_radians().sin_cos();
            (axial + bending * cosine.abs()).hypot(bending * sine)
        }
    };
    peak.is_finite().then_some(peak)
}

/// 🧮️ Compares qualified harmonic strains with the local limits and records the separate global check.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("pipe_harmonic_strain_basis").unwrap_or("");
    let reference = q.t("pipe_harmonic_strain_reference").unwrap_or("").trim();
    let row = |key, status, steps| Row::evidence(
        key, "Combined pipe strain", "Kombinierte Rohrdehnung", status, steps,
    );
    if basis == "outside" {
        return Ok(vec![row("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "Use the project response model for the assessed segment.",
            "Projektbezogenes Beanspruchungsmodell für den bewerteten Abschnitt verwenden.",
        ))]);
    }
    let qualify = || {
        if basis != "harmonic" || reference.is_empty() {
            return None;
        }
        let limits = welded_pipe_strain_limits(
            q.n("pipe_harmonic_strain_radius").ok()?,
            q.n("pipe_harmonic_strain_thickness").ok()?,
        )?;
        let limit = q.n("pipe_harmonic_strain_elastic_limit").ok()?;
        if !limit.is_finite() || limit < 0.0 {
            return None;
        }
        let peak = peak_strain(
            q.n("pipe_harmonic_strain_axial").ok()?,
            q.n("pipe_harmonic_strain_bending").ok()?,
            q.n("pipe_harmonic_strain_phase").ok()?,
        )?;
        Some((peak, limit, limits))
    };
    let Some((peak, limit, limits)) = qualify() else {
        return Ok(vec![row("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the stable-soil segment, welded circular pipe geometry, common wavelength, strain phase, zero-mean single-plane model and its elastic range.",
            "Abschnitt in stabilem Boden, Geometrie des geschweißten Kreisrohrs, gemeinsame Wellenlänge, Dehnungsphase, mittelwertfreies Modell mit einachsiger Biegung und seinen elastischen Bereich dokumentieren.",
        ))]);
    };
    if peak > limit {
        return Ok(vec![row("outside-elastic-range", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("The trial peak strain {peak:.8e} exceeds the documented elastic range {limit:.8e} ({reference}). Use a qualified response model."),
            format!("Die vorläufige Spitzendehnung {} überschreitet den dokumentierten elastischen Bereich {} ({reference}). Geeignetes Beanspruchungsmodell verwenden.", semio_s_plugin_norm_compliance::german_number(format_args!("{peak:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.8e}"))),
        ))]);
    }
    let kind = QuantityKind::Dimensionless;
    let global = q.n("pipe_harmonic_strain_global");
    let global_source = q.t("pipe_harmonic_strain_global_source").unwrap_or("").trim();
    let global = match global {
        Ok(value) if value.is_finite() && value >= 0.0 && !global_source.is_empty() =>
            Row::new("global-buckling", "Global buckling from the project analysis", "Globales Knicken nach Projektberechnung",
                kind, value, 1.0, format!("Ed/Rd = {value:.8e}")).cited(global_source),
        _ => row("global-buckling", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Record the global buckling utilisation and analysis for the same segment and design action.",
            "Ausnutzungsgrad für globales Knicken und Berechnung für denselben Abschnitt und dieselbe Bemessungssituation angeben.",
        )),
    };
    Ok(vec![
        Row::new("tension", "Maximum combined tensile strain", "Größte kombinierte Zugdehnung",
            kind, peak, limits.tensile, format!("εt = {peak:.8e}, εt,lim = {:.8e}", limits.tensile)).cited(reference),
        Row::new("local-buckling", "Local buckling under compression", "Lokales Knicken bei Druck",
            kind, peak, limits.compressive,
            format!("|εc| = {peak:.8e}, εc,lim = min(0.01, 0.20 t/r) = {:.8e}", limits.compressive)).cited(reference),
        global,
    ])
}
