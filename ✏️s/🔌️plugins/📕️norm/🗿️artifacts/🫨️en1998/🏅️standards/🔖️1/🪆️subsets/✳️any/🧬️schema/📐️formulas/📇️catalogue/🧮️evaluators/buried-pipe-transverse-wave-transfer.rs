//! 🌊️ Quasi-static transverse soil-spring response to sinusoidal ground displacement in the EN 1998-4 Annex B modelling workflow.

use super::buried_pipe_axial_wave_transfer::transfer_fractions;
use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};
use std::f64::consts::TAU;

/// 📏️ Transverse transfer and peak response for a long uniform pipe on linear distributed springs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransverseWaveTransfer {
    pub displacement_fraction: f64,
    pub curvature_per_m: f64,
    pub bending_strain: f64,
    pub soil_slip_m: f64,
}

/// 🧮️ Solves the bounded static beam response to a sinusoidal transverse ground displacement.
pub fn transfer(
    amplitude_m: f64,
    wavelength_m: f64,
    elastic_modulus_pa: f64,
    section_moment_m4: f64,
    soil_stiffness_n_per_m2: f64,
    fibre_distance_m: f64,
) -> Option<TransverseWaveTransfer> {
    if !amplitude_m.is_finite() || amplitude_m < 0.0
        || ![wavelength_m, elastic_modulus_pa, section_moment_m4, soil_stiffness_n_per_m2, fibre_distance_m]
            .into_iter().all(|value| value.is_finite() && value > 0.0)
    {
        return None;
    }
    let fourth_root = |value: f64| value.sqrt().sqrt();
    let beta = TAU / wavelength_m;
    let foundation_wave_number = fourth_root(soil_stiffness_n_per_m2)
        / fourth_root(elastic_modulus_pa) / fourth_root(section_moment_m4);
    if !beta.is_finite() || !foundation_wave_number.is_finite() || foundation_wave_number <= 0.0 {
        return None;
    }
    let (displacement_fraction, slip_fraction) = transfer_fractions(foundation_wave_number, beta, 4);
    let curvature_per_m = ((amplitude_m * displacement_fraction) * beta) * beta;
    let bending_strain = curvature_per_m * fibre_distance_m;
    let soil_slip_m = amplitude_m * slip_fraction;
    [curvature_per_m, bending_strain, soil_slip_m].into_iter().all(f64::is_finite).then_some(TransverseWaveTransfer {
        displacement_fraction,
        curvature_per_m,
        bending_strain,
        soil_slip_m,
    })
}

/// 🌐️ Reports transverse pipe response within the documented elastic ranges of the pipe and soil.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("pipe_transverse_transfer_basis").unwrap_or("");
    let reference = q.t("pipe_transverse_transfer_reference").unwrap_or("").trim();
    let row = |key, status, steps| Row::evidence(
        key, "Transverse pipe response with soil springs", "Rohrquerbeanspruchung mit Bodenfedern", status, steps,
    );
    if basis == "outside" {
        return Ok(vec![row("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "Use the project response model for the assessed segment.",
            "Projektbezogenes Beanspruchungsmodell für den bewerteten Abschnitt verwenden.",
        ))]);
    }
    let qualify = || {
        if basis != "linear" || reference.is_empty() {
            return None;
        }
        let strain_limit = q.n("pipe_transverse_transfer_strain_limit").ok()?;
        let slip_limit = q.n("pipe_transverse_transfer_slip_limit").ok()?;
        if ![strain_limit, slip_limit].into_iter().all(|value| value.is_finite() && value >= 0.0) {
            return None;
        }
        let result = transfer(
            q.n("pipe_transverse_transfer_amplitude").ok()?,
            q.n("pipe_transverse_transfer_wavelength").ok()?,
            q.n("pipe_transverse_transfer_modulus").ok()?,
            q.n("pipe_transverse_transfer_section_moment").ok()?,
            q.n("pipe_transverse_transfer_soil").ok()?,
            q.n("pipe_transverse_transfer_fibre_distance").ok()?,
        )?;
        Some((result, strain_limit, slip_limit))
    };
    let Some((result, strain_limit, slip_limit)) = qualify() else {
        return Ok(vec![row("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the quasi-static transverse model, pipe section, linear soil springs, ground wave and applicable elastic ranges.",
            "Quasistatisches Quermodell, Rohrquerschnitt, lineare Bodenfedern, Bodenwelle und anwendbare elastische Bereiche dokumentieren.",
        ))]);
    };
    let TransverseWaveTransfer { displacement_fraction, curvature_per_m, bending_strain, soil_slip_m } = result;
    if bending_strain > strain_limit || soil_slip_m > slip_limit {
        return Ok(vec![row("outside-linear-range", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("The trial response exceeds at least one documented elastic range. Use a qualified response model. Bending strain {bending_strain:.8e} with limit {strain_limit:.8e}, soil slip {soil_slip_m:.8e} m with limit {slip_limit:.8e} m ({reference})."),
            format!("Die vorläufige Beanspruchung überschreitet mindestens einen dokumentierten elastischen Bereich. Geeignetes Beanspruchungsmodell verwenden. Biegedehnung {} mit Grenze {}, Bodenverschiebung {} m mit Grenze {} m ({reference}).", semio_s_plugin_norm_compliance::german_number(format_args!("{bending_strain:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{strain_limit:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{soil_slip_m:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{slip_limit:.8e}"))),
        ))]);
    }
    Ok(vec![row("response", CheckStatus::Info, LocalizedCopy::new(
        format!("Transverse displacement transfer {displacement_fraction:.8e}, peak curvature {curvature_per_m:.8e} m⁻¹, peak bending strain {bending_strain:.8e}, peak relative soil slip {soil_slip_m:.8e} m ({reference})."),
        format!("Übertragungsfaktor der Querverschiebung {}, maximale Krümmung {} m⁻¹, maximale Biegedehnung {}, maximale relative Bodenverschiebung {} m ({reference}).", semio_s_plugin_norm_compliance::german_number(format_args!("{displacement_fraction:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{curvature_per_m:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{bending_strain:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{soil_slip_m:.8e}"))),
    ))])
}
