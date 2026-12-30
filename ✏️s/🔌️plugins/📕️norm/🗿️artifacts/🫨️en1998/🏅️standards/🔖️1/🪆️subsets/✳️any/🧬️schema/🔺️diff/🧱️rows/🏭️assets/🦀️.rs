//! 🧱️ EN 1998 diff rows (assets): the sparse field patch, key extractor and keyed row delta of 6 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1998_diff_rows_loads::{En1998VariableActionDelta};

/// 🔑️ Key extractor of the foreign `En1998Assessment` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998AssessmentKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Assessment> for En1998AssessmentKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Assessment) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Silo` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998SiloKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Silo> for En1998SiloKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Silo) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Tank` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998TankKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Tank> for En1998TankKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Tank) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998TankShellAssessment` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998TankShellAssessmentKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998TankShellAssessment> for En1998TankShellAssessmentKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998TankShellAssessment) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Tower` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998TowerKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Tower> for En1998TowerKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Tower) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Placement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998PlacementKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Placement> for En1998PlacementKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Placement) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Assessment`.
    pub En1998AssessmentPatch of semio_s_artifact_norm_en1998_model::En1998Assessment { set { knowledge_level: semio_s_artifact_norm_en1998_model::KnowledgeLevel, limit_state: semio_s_artifact_norm_en1998_model::LimitState, supported_building_id: String, r_k_n: f64, gamma_el: f64, chord_rotation_demand_rad: f64, chord_rotation_yield_rad: f64, chord_rotation_ultimate_rad: f64, section_depth_m: f64, section_width_m: f64, effective_depth_m: f64, shear_span_m: f64, axial_force_n: f64, tension_steel_area_m2: f64, compression_steel_area_m2: f64, bar_diameter_mm: f64, steel_yield_mpa: f64, concrete_strength_mpa: f64, stirrup_leg_area_m2: f64, stirrup_spacing_m: f64, stirrup_yield_mpa: f64, core_width_m: f64, core_depth_m: f64, restrained_bar_count: f64, restrained_bar_spacing_m: f64, diagonal_reinforcement_ratio: f64, shear_cracking_before_yield: f64, shear_force_demand_n: f64 , intermediate_steel_area_m2: f64, analysis_method: semio_s_artifact_norm_en1998_model::AnalysisMethodChoice, retrofit_chord_rotation_yield_rad: f64, retrofit_chord_rotation_ultimate_rad: f64, retrofit_capacity_source: String} }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Assessment` list.
    pub En1998AssessmentDelta { removal: En1998AssessmentRemoval, insertion: En1998AssessmentInsertion, relocation: En1998AssessmentRelocation, modification: En1998AssessmentModification, row: semio_s_artifact_norm_en1998_model::En1998Assessment, patch: En1998AssessmentPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Assessment>, key: String = by En1998AssessmentKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Silo`.
    pub En1998SiloPatch of semio_s_artifact_norm_en1998_model::En1998Silo { set { height_m: f64, radius_m: f64, permanent_gk_n: f64, content_qk_n: f64, content_category: semio_s_artifact_norm_en1998_model::ImposedCategory, filling_ratio: f64, n_rd_n: f64, v_rd_n: f64, q_nominal: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Silo` list.
    pub En1998SiloDelta { removal: En1998SiloRemoval, insertion: En1998SiloInsertion, relocation: En1998SiloRelocation, modification: En1998SiloModification, row: semio_s_artifact_norm_en1998_model::En1998Silo, patch: En1998SiloPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Silo>, key: String = by En1998SiloKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Tank`.
    pub En1998TankPatch of semio_s_artifact_norm_en1998_model::En1998Tank { set { height_m: f64, radius_m: f64, permanent_gk_n: f64, content_qk_n: f64, content_category: semio_s_artifact_norm_en1998_model::ImposedCategory, filling_ratio: f64, v_rd_n: f64, shell_strength_mpa: f64, shell_thickness_m: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Tank` list.
    pub En1998TankDelta { removal: En1998TankRemoval, insertion: En1998TankInsertion, relocation: En1998TankRelocation, modification: En1998TankModification, row: semio_s_artifact_norm_en1998_model::En1998Tank, patch: En1998TankPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Tank>, key: String = by En1998TankKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998TankShellAssessment`.
    pub En1998TankShellAssessmentPatch of semio_s_artifact_norm_en1998_model::En1998TankShellAssessment { set { tank_id: String, scope: String, height_m: f64, roster_source: String, sections: Vec<semio_s_artifact_norm_en1998_model::En1998TankShellSection> } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998TankShellAssessment` list.
    pub En1998TankShellAssessmentDelta { removal: En1998TankShellAssessmentRemoval, insertion: En1998TankShellAssessmentInsertion, relocation: En1998TankShellAssessmentRelocation, modification: En1998TankShellAssessmentModification, row: semio_s_artifact_norm_en1998_model::En1998TankShellAssessment, patch: En1998TankShellAssessmentPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998TankShellAssessment>, key: String = by En1998TankShellAssessmentKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Tower`.
    pub En1998TowerPatch of semio_s_artifact_norm_en1998_model::En1998Tower { set { height_m: f64, m_rd_nm: f64, is_chimney: bool, q_nominal: f64, permanent_gk_n: f64, correlated_occupancy: bool } nest { variables: En1998VariableActionDelta } set { ei_nm2: f64, base_rotational_stiffness_nm: f64 } }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Placement`.
    pub En1998PlacementPatch of semio_s_artifact_norm_en1998_model::En1998Placement { set { x: f64, y: f64, z: f64, yaw: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Tower` list.
    pub En1998TowerDelta { removal: En1998TowerRemoval, insertion: En1998TowerInsertion, relocation: En1998TowerRelocation, modification: En1998TowerModification, row: semio_s_artifact_norm_en1998_model::En1998Tower, patch: En1998TowerPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Tower>, key: String = by En1998TowerKey }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Placement` list.
    pub En1998PlacementDelta { removal: En1998PlacementRemoval, insertion: En1998PlacementInsertion, relocation: En1998PlacementRelocation, modification: En1998PlacementModification, row: semio_s_artifact_norm_en1998_model::En1998Placement, patch: En1998PlacementPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Placement>, key: String = by En1998PlacementKey }
}
