//! 🌊️ Quasi-static axial soil-spring response to sinusoidal ground displacement in the EN 1998-4 Annex B modelling workflow.

use super::{CheckStatus, Inputs, LocalizedCopy, Outcome, Row};
use std::f64::consts::TAU;

/// 📏️ Axial transfer and peak response for a uniform long pipe on linear distributed springs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxialWaveTransfer {
    pub displacement_fraction: f64,
    pub pipe_strain: f64,
    pub soil_slip_m: f64,
}

/// 🔁️ Evaluates complementary response fractions without subtracting nearly equal floating-point values.
pub(super) fn transfer_fractions(foundation_wave_number: f64, ground_wave_number: f64, order: i32) -> (f64, f64) {
    if foundation_wave_number >= ground_wave_number {
        let ratio = (ground_wave_number / foundation_wave_number).powi(order);
        (1.0 / (1.0 + ratio), ratio / (1.0 + ratio))
    } else {
        let ratio = (foundation_wave_number / ground_wave_number).powi(order);
        (ratio / (1.0 + ratio), 1.0 / (1.0 + ratio))
    }
}

/// 🧮️ Solves the bounded static axial response with uniform positive stiffness and a sinusoidal ground displacement.
pub fn transfer(amplitude_m: f64, wavelength_m: f64, axial_rigidity_n: f64, soil_stiffness_n_per_m2: f64) -> Option<AxialWaveTransfer> {
    if !amplitude_m.is_finite() || amplitude_m < 0.0
        || ![wavelength_m, axial_rigidity_n, soil_stiffness_n_per_m2].into_iter().all(|value| value.is_finite() && value > 0.0)
    {
        return None;
    }
    let beta = TAU / wavelength_m;
    let rho = soil_stiffness_n_per_m2.sqrt() / axial_rigidity_n.sqrt();
    if !beta.is_finite() || !rho.is_finite() || rho <= 0.0 {
        return None;
    }
    let (displacement_fraction, slip_fraction) = transfer_fractions(rho, beta, 2);
    let pipe_strain = (amplitude_m * displacement_fraction) * beta;
    let soil_slip_m = amplitude_m * slip_fraction;
    (pipe_strain.is_finite() && soil_slip_m.is_finite()).then_some(AxialWaveTransfer {
        displacement_fraction,
        pipe_strain,
        soil_slip_m,
    })
}

/// 🌐️ Reports the axial wave response only within the documented elastic ranges of the pipe and soil.
pub fn evaluate(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("pipe_axial_transfer_basis").unwrap_or("");
    let reference = q.t("pipe_axial_transfer_reference").unwrap_or("").trim();
    let row = |key, status, steps| Row::evidence(
        key, "Axial pipe response with soil springs", "Axiale Rohrbeanspruchung mit Bodenfedern", status, steps,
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
        let strain_limit = q.n("pipe_axial_transfer_strain_limit").ok()?;
        let slip_limit = q.n("pipe_axial_transfer_slip_limit").ok()?;
        if ![strain_limit, slip_limit].into_iter().all(|value| value.is_finite() && value >= 0.0) {
            return None;
        }
        let result = transfer(
            q.n("pipe_axial_transfer_amplitude").ok()?,
            q.n("pipe_axial_transfer_wavelength").ok()?,
            q.n("pipe_axial_transfer_rigidity").ok()?,
            q.n("pipe_axial_transfer_soil").ok()?,
        )?;
        Some((result, strain_limit, slip_limit))
    };
    let Some((result, strain_limit, slip_limit)) = qualify() else {
        return Ok(vec![row("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the quasi-static axial model, uniform pipe and soil stiffness, wave amplitudes and applicable elastic ranges.",
            "Quasistatisches Axialmodell, gleichmäßige Rohr- und Bodensteifigkeit, Wellenparameter und anwendbare elastische Bereiche dokumentieren.",
        ))]);
    };
    let AxialWaveTransfer { displacement_fraction, pipe_strain, soil_slip_m } = result;
    if pipe_strain > strain_limit || soil_slip_m > slip_limit {
        return Ok(vec![row("outside-linear-range", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("The trial response exceeds at least one documented elastic range. Use a qualified response model. Pipe strain {pipe_strain:.8e} with limit {strain_limit:.8e}, soil slip {soil_slip_m:.8e} m with limit {slip_limit:.8e} m ({reference})."),
            format!("Die vorläufige Beanspruchung überschreitet mindestens einen dokumentierten elastischen Bereich. Geeignetes Beanspruchungsmodell verwenden. Rohrdehnung {} mit Grenze {}, Bodenverschiebung {} m mit Grenze {} m ({reference}).", semio_s_plugin_norm_compliance::german_number(format_args!("{pipe_strain:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{strain_limit:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{soil_slip_m:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{slip_limit:.8e}"))),
        ))]);
    }
    Ok(vec![row("response", CheckStatus::Info, LocalizedCopy::new(
        format!("Axial displacement transfer {displacement_fraction:.8e}, peak pipe strain {pipe_strain:.8e}, peak relative soil slip {soil_slip_m:.8e} m ({reference})."),
        format!("Übertragungsfaktor der Axialverschiebung {}, maximale Rohrdehnung {}, maximale relative Bodenverschiebung {} m ({reference}).", semio_s_plugin_norm_compliance::german_number(format_args!("{displacement_fraction:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{pipe_strain:.8e}")), semio_s_plugin_norm_compliance::german_number(format_args!("{soil_slip_m:.8e}"))),
    ))])
}
