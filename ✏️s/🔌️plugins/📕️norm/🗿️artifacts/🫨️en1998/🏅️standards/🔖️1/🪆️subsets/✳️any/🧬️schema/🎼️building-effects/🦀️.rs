//! 🎼️ Lateral effects of a building in the direction of one system by the method the building declares (EN 1998-1 4.3.3.1): modal response spectrum analysis on the effective storey stiffnesses for `mrs`, the lateral force method otherwise. Checks, foundations and drawings share it.

use crate::cracked_stiffness;
use crate::lateral_effects::LateralEffects;
use crate::part_1::{self, DesignBaseShear};
use semio_s_artifact_norm_en1998_model::{AnalysisDirection, AnalysisMethodChoice, En1998Building};

/// 📉️ Design ground motion of the site.
#[derive(Clone, Copy, Debug)]
pub struct GroundMotion {
    pub a_g: f64,
    pub gamma_i: f64,
    pub s: f64,
    pub tb: f64,
    pub tc: f64,
    pub td: f64,
}

/// 🎼️ Whether the building declares a modal response spectrum analysis.
pub fn is_modal(building: &En1998Building) -> bool {
    building.analysis_method == AnalysisMethodChoice::Mrs
}

/// ⏱️ Fundamental periods of the building in its two directions, on the effective storey stiffnesses for the Rayleigh method.
pub fn periods(building: &En1998Building, masses_kg: &[f64]) -> part_1::Periods {
    let (x, y) = cracked_stiffness::storeys_xy(building);
    part_1::fundamental_periods_s(building.t1_method, building.ct, building.t1_given_s, building.storeys.iter().map(|storey| storey.height_m).sum(), masses_kg, &x, &y)
}

/// 🏢️ The effects of `base` in one direction; its behaviour factor also governs the modal spectrum. `None` for a modal analysis with a storey without mass or stiffness: the lateral force method never stands in for it.
pub fn of(building: &En1998Building, direction: AnalysisDirection, base: &DesignBaseShear, masses_kg: &[f64], heights_m: &[f64], ground: GroundMotion) -> Option<LateralEffects> {
    let modal = |stiffness: &[f64]| LateralEffects::from_modes(masses_kg, stiffness, heights_m, |t| part_1::design_spectrum_at(ground.a_g, ground.gamma_i, ground.s, ground.tb, ground.tc, ground.td, base.q_design, t));
    if !is_modal(building) {
        return Some(LateralEffects::from_static(base.f_b, masses_kg, heights_m));
    }
    let (x, y) = cracked_stiffness::storeys_xy(building);
    modal(if direction == AnalysisDirection::Y { &y } else { &x })
}
