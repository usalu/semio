//! 🧱️ EN 1998 diff rows (buildings): the sparse field patch, key extractor and keyed row delta of 7 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1998_diff_rows_loads::En1998VariableActionDelta;

/// 🔑️ Key extractor of the foreign `En1998System` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998SystemKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998System> for En1998SystemKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998System) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Storey` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998StoreyKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Storey> for En1998StoreyKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Storey) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Member` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998MemberKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Member> for En1998MemberKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Member) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Building` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998BuildingKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Building> for En1998BuildingKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Building) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998System`.
    pub En1998SystemPatch of semio_s_artifact_norm_en1998_model::En1998System { set { direction: semio_s_artifact_norm_en1998_model::AnalysisDirection, system_type: semio_s_artifact_norm_en1998_model::SystemType, material: semio_s_artifact_norm_en1998_model::StructuralMaterial, ductility_class: semio_s_artifact_norm_en1998_model::DuctilityClass, q0: f64, alpha_u_over_alpha_1: f64, k_w: f64, base_shear_resistance_n: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998System` list.
    pub En1998SystemDelta { removal: En1998SystemRemoval, insertion: En1998SystemInsertion, relocation: En1998SystemRelocation, modification: En1998SystemModification, row: semio_s_artifact_norm_en1998_model::En1998System, patch: En1998SystemPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998System>, key: String = by En1998SystemKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Storey`.
    pub En1998StoreyPatch of semio_s_artifact_norm_en1998_model::En1998Storey { set { height_m: f64, permanent_gk_n: f64, correlated_occupancy: bool } nest { variables: En1998VariableActionDelta } set { stiffness_x: f64, stiffness_y: f64, centre_of_mass_x_m: f64, centre_of_mass_y_m: f64, centre_of_stiffness_x_m: f64, centre_of_stiffness_y_m: f64, drift_x_m: f64, drift_y_m: f64, shear_resistance_n: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Storey` list.
    pub En1998StoreyDelta { removal: En1998StoreyRemoval, insertion: En1998StoreyInsertion, relocation: En1998StoreyRelocation, modification: En1998StoreyModification, row: semio_s_artifact_norm_en1998_model::En1998Storey, patch: En1998StoreyPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Storey>, key: String = by En1998StoreyKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Member`.
    pub En1998MemberPatch of semio_s_artifact_norm_en1998_model::En1998Member { set { material: semio_s_artifact_norm_en1998_model::StructuralMaterial, role: semio_s_artifact_norm_en1998_model::MemberKind, detailing_compatible_with_q: bool, min_dimension_m: f64, rho: f64, rho_prime: f64, omega_wd: f64, steel_section_class: u8, fastener_diameter_mm: f64, timber_thickness_mm: f64, wall_thickness_m: f64, wall_effective_height_m: f64, wall_length_m: f64, wall_direction_rad: f64, wall_storey_id: String, wall_start_x_m: f64, wall_start_y_m: f64, wall_poisson_ratio: f64, effective_stiffness_basis: semio_s_artifact_norm_en1998_model::StiffnessBasis, effective_stiffness_ratio: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Member` list.
    pub En1998MemberDelta { removal: En1998MemberRemoval, insertion: En1998MemberInsertion, relocation: En1998MemberRelocation, modification: En1998MemberModification, row: semio_s_artifact_norm_en1998_model::En1998Member, patch: En1998MemberPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Member>, key: String = by En1998MemberKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Building`.
    pub En1998BuildingPatch of semio_s_artifact_norm_en1998_model::En1998Building { set { name: String, plan_width_m: f64, plan_length_m: f64 } nest { systems: En1998SystemDelta, storeys: En1998StoreyDelta, members: En1998MemberDelta } set { plan_regular: bool, elevation_regular: bool, t1_method: semio_s_artifact_norm_en1998_model::T1Method, t1_given_s: f64, ct: f64, drift_limit_class: semio_s_artifact_norm_en1998_model::DriftLimitClass, nu: f64, multiple_resisting_systems: bool, claims_simple_masonry: bool, masonry_wall_area_ratio: f64, accidental_eccentricity_ratio: f64, setback_ratio: f64, plan_envelope_gap_ratio: f64, joint_gap_m: f64, nonstructural_weight_n: f64, nonstructural_height_m: f64, nonstructural_period_s: f64, nonstructural_q: f64, nonstructural_resistance_n: f64, column_moment_sum_nm: f64, beam_moment_sum_nm: f64, overturning_base_x_m: f64, overturning_base_y_m: f64, tie_down_moment_nm: f64, storey_stiffness_basis: semio_s_artifact_norm_en1998_model::StiffnessBasis, storey_stiffness_ratio: f64, nonstructural_gamma_a: f64, analysis_method: semio_s_artifact_norm_en1998_model::AnalysisMethodChoice, structural_model: semio_s_artifact_norm_en1998_model::StructuralModel } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Building` list.
    pub En1998BuildingDelta { removal: En1998BuildingRemoval, insertion: En1998BuildingInsertion, relocation: En1998BuildingRelocation, modification: En1998BuildingModification, row: semio_s_artifact_norm_en1998_model::En1998Building, patch: En1998BuildingPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Building>, key: String = by En1998BuildingKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Diaphragm`.
    pub En1998DiaphragmPatch of semio_s_artifact_norm_en1998_model::En1998Diaphragm { set { building_id: String, storey_id: String, material: semio_s_artifact_norm_en1998_model::DiaphragmMaterial, thickness_m: f64, span_m: f64, depth_m: f64, opening_width_m: f64, shear_strength_mpa: f64, chord_area_m2: f64, chord_strength_mpa: f64, gamma_d: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998Diaphragm` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998DiaphragmDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Diaphragm> for En1998DiaphragmDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Diaphragm) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Diaphragm` list.
    pub En1998DiaphragmDelta { removal: En1998DiaphragmRemoval, insertion: En1998DiaphragmInsertion, relocation: En1998DiaphragmRelocation, modification: En1998DiaphragmModification, row: semio_s_artifact_norm_en1998_model::En1998Diaphragm, patch: En1998DiaphragmPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Diaphragm>, key: String = by En1998DiaphragmDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998TieBeam`.
    pub En1998TieBeamPatch of semio_s_artifact_norm_en1998_model::En1998TieBeam { set { foundation_a_id: String, foundation_b_id: String, span: f64, width: f64, depth: f64, steel_area: f64, steel_design_strength: f64, relative_displacement: f64, displacement_limit: f64, displacement_limit_source: String } }
}
/// 🔑️ Key extractor of the foreign `En1998TieBeam` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998TieBeamDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998TieBeam> for En1998TieBeamDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998TieBeam) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998TieBeam` list.
    pub En1998TieBeamDelta { removal: En1998TieBeamRemoval, insertion: En1998TieBeamInsertion, relocation: En1998TieBeamRelocation, modification: En1998TieBeamModification, row: semio_s_artifact_norm_en1998_model::En1998TieBeam, patch: En1998TieBeamPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998TieBeam>, key: String = by En1998TieBeamDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998CriticalRegion`.
    pub En1998CriticalRegionPatch of semio_s_artifact_norm_en1998_model::En1998CriticalRegion { set { building_id: String, member_id: String, section_width_m: f64, section_depth_m: f64, clear_length_m: f64, hooped_length_m: f64, core_width_m: f64, core_depth_m: f64, axial_force_n: f64, concrete_design_strength_mpa: f64, steel_design_yield_mpa: f64, hoop_design_yield_mpa: f64, longitudinal_steel_area_m2: f64, longitudinal_bar_diameter_m: f64, longitudinal_bar_max_diameter_m: f64, hoop_diameter_m: f64, hoop_spacing_m: f64, hoop_legs_x: f64, hoop_legs_y: f64, restrained_bar_count: f64, restrained_bar_spacing_m: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998CriticalRegion` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998CriticalRegionDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998CriticalRegion> for En1998CriticalRegionDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998CriticalRegion) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998CriticalRegion` list.
    pub En1998CriticalRegionDelta { removal: En1998CriticalRegionRemoval, insertion: En1998CriticalRegionInsertion, relocation: En1998CriticalRegionRelocation, modification: En1998CriticalRegionModification, row: semio_s_artifact_norm_en1998_model::En1998CriticalRegion, patch: En1998CriticalRegionPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998CriticalRegion>, key: String = by En1998CriticalRegionDeltaKey }
}
