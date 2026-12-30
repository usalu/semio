//! 🫙️ EN 1998-4 formulas for tanks, silos and pipelines.

#[path = "../📏️pipe-strain/🦀️.rs"]
mod pipe_strain;

#[path = "../🌊️pipe-wave/🦀️.rs"]
pub mod pipe_wave;

#[path = "../🌾️silo-pressure/🦀️.rs"]
mod silo_pressure;

pub use self::pipe_strain::{PipeStrainLimits, welded_pipe_strain_limits};
pub use self::pipe_wave::{PipeWaveInput, PipeWaveResponse, bonded_pipe_wave_response};
pub use self::silo_pressure::{SiloPressure, SiloPressureInput, SiloWall, SiloWallSection, granular_silo_pressure};

/// 🫙 Housner impulsive mass ratio m_i/m = tanh(1.7·R/H)/(1.7·R/H) (EN 1998-4 Annex A.3).
pub fn impulsive_mass_ratio(h_over_r: f64) -> f64 {
    let x = 1.7 / h_over_r.max(1e-9);
    x.tanh() / x
}
/// 🫙 Housner convective mass ratio m_c/m = 0.460·(R/H)·tanh(1.84·H/R) = 0.230·(D/H)·tanh(3.68·H/D) (EN 1998-4 Annex A.3, coefficient unverified; the first sloshing mode of the rigid tank gives 2/(ε(ε²−1)) = 0.4548).
pub fn convective_mass_ratio(h_over_r: f64) -> f64 {
    0.460 / h_over_r.max(1e-9) * (1.84 * h_over_r).tanh()
}
/// 🌊 Sloshing period T_c = 2π/ω_c with ω_c² = (1.84·g/R)·tanh(1.84·H/R) (EN 1998-4 Annex A.3).
pub fn convective_period_s(height_m: f64, radius_m: f64) -> f64 {
    let r = radius_m.max(1e-9);
    let omega2 = 1.84 * 9.81 / r * (1.84 * height_m / r).tanh();
    2.0 * std::f64::consts::PI / omega2.max(1e-12).sqrt()
}
/// 🌊 Damping correction of the convective mode, ξ_c = 0.5 % (EN 1998-4 Annex A.3).
pub fn convective_damping_eta() -> f64 { (10.0_f64 / 5.5).sqrt() }
pub fn silo_behaviour_factor(q_nominal: f64) -> f64 { q_nominal.min(1.5).max(1.0) }
pub fn srss(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
/// ↕️ Vertical acceleration of the fluid of a tank for the design ground acceleration a_g = γ_I·a_gR: the plateau 3·0.9·a_g of the vertical spectrum (EN 1998-1 §3.2.2.3, unverified ratio), because the breathing period of the shell is not known.
pub fn tank_vertical_acceleration(a_g: f64) -> f64 {
    3.0 * semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.vertical-spectrum.avg-ratio") * a_g
}

/// 🔄 Overturning moment M = V H/2 at the base of a silo that stands on the ground, the mass spread over the height of the wall.
pub fn silo_overturning_moment_nm(base_shear_n: f64, height_m: f64) -> f64 {
    0.5 * base_shear_n * height_m
}

/// 🔄 Axial force 2M/R with the same largest wall compression as the overturning moment M: M/(π R² t) = N/(2 π R t); infinity without a radius.
pub fn silo_overturning_axial_n(moment_nm: f64, radius_m: f64) -> f64 {
    if radius_m > 0.0 { 2.0 * moment_nm / radius_m } else if moment_nm > 0.0 { f64::INFINITY } else { 0.0 }
}

/// ⬇️ Axial demand of a silo shell N = m·g + max(E_H + 0.3 E_V, 0.3 E_H + E_V): the vertical effect E_V = m·a_vg with a_vg = 0.9·a_g and the design ground acceleration a_g = γ_I·a_gR (EN 1998-1 §3.2.2.3 type 1 ratio, unverified NDP), the horizontal one E_H = 2M/R of the overturning (combination EN 1998-1 §4.3.3.5.2(4)).
pub fn silo_axial_demand_n(mass_kg: f64, a_g: f64, overturning_axial_n: f64) -> f64 {
    let vertical = mass_kg * semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.vertical-spectrum.avg-ratio") * a_g;
    mass_kg * 9.81 + (overturning_axial_n + 0.3 * vertical).max(0.3 * overturning_axial_n + vertical)
}
