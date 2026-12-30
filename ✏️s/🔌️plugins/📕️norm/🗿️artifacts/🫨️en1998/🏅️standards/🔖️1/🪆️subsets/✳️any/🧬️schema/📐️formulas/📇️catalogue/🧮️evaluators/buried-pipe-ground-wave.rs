//! 🌊️ Buried pipeline seismic wave basis and soil deformation under EN 1998-4 §6.3.3 and Annex B.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};
use crate::part_4::pipe_wave::{GroundWaveDeformation, travelling_wave_ground_deformation};

/// 📝️ Reports the documented Annex B ground deformation input to the pipe response assessment.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("pipe_ground_wave_basis").unwrap_or("");
    let reference = q.t("pipe_ground_wave_reference").unwrap_or("").trim();
    if basis == "outside" {
        return Ok(vec![Row::evidence("outside", "Annex B ground wave model", "Bodenwellenmodell nach Anhang B",
            CheckStatus::NotApplicable, LocalizedCopy::new(
                "The aligned travelling-wave model does not apply to the modelled segment.",
                "Das Modell der entlang der Rohrleitung laufenden Welle ist auf den betrachteten Abschnitt nicht anwendbar.",
            ))]);
    }
    let ground = || {
        if basis != "annex-b" || reference.is_empty() {
            return None;
        }
        travelling_wave_ground_deformation(
            q.n("pipe_ground_wave_velocity").ok()?,
            q.n("pipe_ground_wave_long_speed").ok()?,
            q.n("pipe_ground_wave_acceleration").ok()?,
            q.n("pipe_ground_wave_trans_speed").ok()?,
        )
    };
    let Some(GroundWaveDeformation { axial_strain, curvature_per_m }) = ground() else {
        return Ok(vec![Row::evidence("unconfirmed", "Annex B ground wave model", "Bodenwellenmodell nach Anhang B",
            CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Identify the segment, document the selected wave components and apparent speeds from the geophysical basis, and enter the peak ground motion inputs.",
                "Abschnitt bezeichnen, gewählte Wellenanteile und scheinbare Ausbreitungsgeschwindigkeiten aus der geophysikalischen Grundlage dokumentieren und maximale Bodenbewegungen eingeben.",
            ))]);
    };
    Ok(vec![
        Row::evidence("soil-strain", "Peak longitudinal soil strain", "Maximale Längsdehnung des Bodens",
            CheckStatus::Info, LocalizedCopy::new(
                format!("εₘₐₓ = v/cₗ = {axial_strain:.8e} (B.3). Geophysical basis {reference}."),
                format!("εₘₐₓ = v/cₗ = {} (B.3). Geophysikalische Grundlage {reference}.", semio_s_plugin_norm_compliance::german_number(format_args!("{axial_strain:.8e}"))),
            )),
        Row::evidence("soil-curvature", "Peak curvature from transverse ground motion", "Maximale Krümmung aus Bodenquerbewegung",
            CheckStatus::Info, LocalizedCopy::new(
                format!("χₘₐₓ = a/cₜ² = {curvature_per_m:.8e} m⁻¹ (B.5). Geophysical basis {reference}."),
                format!("χₘₐₓ = a/cₜ² = {} m⁻¹ (B.5). Geophysikalische Grundlage {reference}.", semio_s_plugin_norm_compliance::german_number(format_args!("{curvature_per_m:.8e}"))),
            )),
    ])
}
