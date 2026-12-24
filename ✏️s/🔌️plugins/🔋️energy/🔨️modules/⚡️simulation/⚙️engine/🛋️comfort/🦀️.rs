//! 😌️ Thermal comfort: PMV, PPD, operative temperature, MRT, adaptive models.

extern crate semio_s_plugin_energy_engine_props as props;

use crate::props::saturation_pressure_pa;
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️ComfortInput
/// 🧍️ Inputs for comfort evaluation per ISO 7730 / ASHRAE 55.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ComfortInput {
    pub air_temp_c: f64,
    pub mean_radiant_temp_c: f64,
    pub air_speed_m_s: f64,
    pub relative_humidity: f64,
    pub metabolic_rate_met: f64,
    pub clothing_insulation_clo: f64,
    pub external_work_met: f64,
}
// #endregion 🔖️ComfortInput

// #region 🔖️AdaptiveComfort
/// 🌿️ Adaptive comfort standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum AdaptiveStandard {
    Ashrae55,
    Cen15251,
}
// #endregion 🔖️AdaptiveComfort

// #region 🔖️OperativeTemp
/// 🌡️ Operative temperature [°C] from convective/radiant weighting.
pub fn operative_temp_c(air_temp_c: f64, mean_radiant_temp_c: f64, air_speed_m_s: f64) -> f64 {
    let v = air_speed_m_s.max(0.05);
    let hc = 2.38 * (air_temp_c - mean_radiant_temp_c).abs().powf(0.25).max(3.0);
    let hv = 12.1 * v.sqrt();
    let h = if v > 0.2 { hv } else { hc };
    let hr = 4.0;
    (h * air_temp_c + hr * mean_radiant_temp_c) / (h + hr)
}

/// ☀️ Mean radiant temperature [°C] from surface temperatures and view factors.
pub fn mean_radiant_temp_c(surface_temps_k: &[f64], view_factors: &[f64]) -> f64 {
    if surface_temps_k.is_empty() || surface_temps_k.len() != view_factors.len() {
        return 293.15 - 273.15;
    }
    let t4: f64 = surface_temps_k.iter().zip(view_factors.iter()).map(|(&t, &vf)| vf * (t / 100.0).powi(4)).sum();
    100.0 * t4.powf(0.25) - 273.15
}

/// ☀️ MRT from dry-bulb and enclosure delta-T approximation [°C].
pub fn mean_radiant_temp_from_enclosure(air_temp_c: f64, enclosure_delta_t_k: f64) -> f64 {
    air_temp_c + enclosure_delta_t_k
}
// #endregion 🔖️OperativeTemp

// #region 🔖️Pmv
/// 😌️ Predicted Mean Vote after ISO 7730 Annex D (Fanger), clamped to the ±3 scale.
pub fn pmv(input: &ComfortInput) -> f64 {
    let m = input.metabolic_rate_met * 58.15;
    let heat = m - input.external_work_met * 58.15;
    let insulation = 0.155 * input.clothing_insulation_clo;
    let area_factor = if insulation <= 0.078 { 1.0 + 1.29 * insulation } else { 1.05 + 0.645 * insulation };
    let t_a = input.air_temp_c;
    let vapor_pa = input.relative_humidity.clamp(0.0, 1.0) * saturation_pressure_pa(t_a);
    let (t_cl, h_c) = clothing_surface(input, heat, insulation, area_factor);
    let skin_diffusion = 3.05e-3 * (5733.0 - 6.99 * heat - vapor_pa);
    let sweating = if heat > 58.15 { 0.42 * (heat - 58.15) } else { 0.0 };
    let latent_respiration = 1.7e-5 * m * (5867.0 - vapor_pa);
    let dry_respiration = 0.0014 * m * (34.0 - t_a);
    let radiation = 3.96e-8 * area_factor * ((t_cl + 273.0).powi(4) - (input.mean_radiant_temp_c + 273.0).powi(4));
    let convection = area_factor * h_c * (t_cl - t_a);
    let load = heat - skin_diffusion - sweating - latent_respiration - dry_respiration - radiation - convection;
    ((0.303 * (-0.036 * m).exp() + 0.028) * load).clamp(-3.0, 3.0)
}

/// 👕️ Clothing surface temperature [°C] and convective coefficient [W/(m²·K)] solving the clothing heat balance.
fn clothing_surface(input: &ComfortInput, heat: f64, insulation: f64, area_factor: f64) -> (f64, f64) {
    let t_a = input.air_temp_c;
    let forced = 12.1 * input.air_speed_m_s.max(0.0).sqrt();
    let radiant_4 = (input.mean_radiant_temp_c + 273.0).powi(4);
    let mut t_cl = t_a + (35.5 - t_a) / (3.5 * insulation + 0.1);
    let mut h_c = forced;
    for _ in 0..150 {
        h_c = forced.max(2.38 * (t_cl - t_a).abs().powf(0.25));
        let next = 35.7 - 0.028 * heat - insulation * (3.96e-8 * area_factor * ((t_cl + 273.0).powi(4) - radiant_4) + area_factor * h_c * (t_cl - t_a));
        if (next - t_cl).abs() < 1e-4 {
            return (next, h_c);
        }
        t_cl = 0.5 * (t_cl + next);
    }
    (t_cl, h_c)
}
// #endregion 🔖️Pmv

// #region 🔖️Ppd
/// 📊️ Predicted Percentage Dissatisfied from PMV.
pub fn ppd(pmv_value: f64) -> f64 {
    let pmv_c = pmv_value.clamp(-3.0, 3.0);
    100.0 - 95.0 * (-0.03353 * pmv_c.powi(4) - 0.2179 * pmv_c.powi(2)).exp()
}
// #endregion 🔖️Ppd

// #region 🔖️Adaptive
/// 🌿️ Adaptive comfort acceptable temperature range [°C] (lower, upper).
pub fn adaptive_comfort_range_c(standard: AdaptiveStandard, running_mean_outdoor_temp_c: f64, acceptability_class: u8) -> (f64, f64) {
    let t_rm = running_mean_outdoor_temp_c;
    let (center, band) = match standard {
        AdaptiveStandard::Ashrae55 => (0.31 * t_rm + 17.8, if acceptability_class <= 1 { 2.5 } else { 3.5 }),
        AdaptiveStandard::Cen15251 => (0.33 * t_rm + 18.8, if acceptability_class <= 1 { 2.0 } else { 3.0 }),
    };
    (center - band, center + band)
}

/// ✅️ Whether operative temperature is within adaptive comfort band.
pub fn adaptive_comfort_ok(standard: AdaptiveStandard, operative_temp_c: f64, running_mean_outdoor_temp_c: f64, acceptability_class: u8) -> bool {
    let (lo, hi) = adaptive_comfort_range_c(standard, running_mean_outdoor_temp_c, acceptability_class);
    operative_temp_c >= lo && operative_temp_c <= hi
}
// #endregion 🔖️Adaptive

// #region 🔖️RadiantAsymmetry
/// ☀️ Radiant asymmetry comfort limit check [°C] (ceiling vs floor).
pub fn radiant_asymmetry_ok(temp_high_c: f64, temp_low_c: f64, max_asymmetry_k: f64) -> bool {
    (temp_high_c - temp_low_c).abs() <= max_asymmetry_k
}
// #endregion 🔖️RadiantAsymmetry

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
