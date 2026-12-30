//! 🧱️ EN 1998 diff rows (bridges): the sparse field patch, key extractor and keyed row delta of 6 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1998_diff_rows_loads::En1998VariableActionDelta;

/// 🔑️ Key extractor of the foreign `En1998Bridge` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998BridgeKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Bridge> for En1998BridgeKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Bridge) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Bridge`.
    pub En1998BridgePatch of semio_s_artifact_norm_en1998_model::En1998Bridge { set { period_ratio: f64, fundamental_period_s: f64, v_rd_n: f64, bearing_d_rd_m: f64, permanent_gk_n: f64 } nest { variables: En1998VariableActionDelta } set { pier_height_m: f64, pier_moment_rd_nm: f64, pier_shear_rd_n: f64, deck_length_m: f64, deck_ei_nm2: f64, importance_class: f64, vertical_period_s: f64, pier_cracked_inertia_ratio: f64, bearing_offset_displacement_m: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Bridge` list.
    pub En1998BridgeDelta { removal: En1998BridgeRemoval, insertion: En1998BridgeInsertion, relocation: En1998BridgeRelocation, modification: En1998BridgeModification, row: semio_s_artifact_norm_en1998_model::En1998Bridge, patch: En1998BridgePatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Bridge>, key: String = by En1998BridgeKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Pier`.
    pub En1998PierPatch of semio_s_artifact_norm_en1998_model::En1998Pier { set { bridge_id: String, x_m: f64, height_m: f64, section_b_m: f64, section_h_m: f64, modulus_mpa: f64, moment_rd_nm: f64, shear_rd_n: f64 , reinforcement_ratio: f64, cover_m: f64, concrete_fck_mpa: f64, steel_fyk_mpa: f64, axial_load_n: f64, stiffness_basis: semio_s_artifact_norm_en1998_model::PierStiffnessBasis} }
}
/// 🔑️ Key extractor of the foreign `En1998Pier` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998PierDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Pier> for En1998PierDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Pier) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Pier` list.
    pub En1998PierDelta { removal: En1998PierRemoval, insertion: En1998PierInsertion, relocation: En1998PierRelocation, modification: En1998PierModification, row: semio_s_artifact_norm_en1998_model::En1998Pier, patch: En1998PierPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Pier>, key: String = by En1998PierDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Bearing`.
    pub En1998BearingPatch of semio_s_artifact_norm_en1998_model::En1998Bearing { set { bridge_id: String, pier_id: String, device: semio_s_artifact_norm_en1998_model::BearingDevice, x_m: f64, stiffness_n_per_m: f64, d_rd_m: f64, seat_length_m: f64, min_support_length_m: f64, offset_displacement_m: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998Bearing` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998BearingDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Bearing> for En1998BearingDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Bearing) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Bearing` list.
    pub En1998BearingDelta { removal: En1998BearingRemoval, insertion: En1998BearingInsertion, relocation: En1998BearingRelocation, modification: En1998BearingModification, row: semio_s_artifact_norm_en1998_model::En1998Bearing, patch: En1998BearingPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Bearing>, key: String = by En1998BearingDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Joint`.
    pub En1998JointPatch of semio_s_artifact_norm_en1998_model::En1998Joint { set { building_id: String, storey_id: String, column_id: String, beam_id: String, x_m: f64, y_m: f64, column_moment_rd_nm: f64, beam_moment_rd_nm: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998Joint` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998JointDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Joint> for En1998JointDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Joint) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Joint` list.
    pub En1998JointDelta { removal: En1998JointRemoval, insertion: En1998JointInsertion, relocation: En1998JointRelocation, modification: En1998JointModification, row: semio_s_artifact_norm_en1998_model::En1998Joint, patch: En1998JointPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Joint>, key: String = by En1998JointDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998IsolationSystem`.
    pub En1998IsolationSystemPatch of semio_s_artifact_norm_en1998_model::En1998IsolationSystem { set { bridge_id: String, building_id: String, strength_n: f64, stiffness_n_per_m: f64, yield_displacement_m: f64, capacity_m: f64, offset_displacement_m: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998IsolationSystem` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998IsolationSystemDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998IsolationSystem> for En1998IsolationSystemDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998IsolationSystem) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998IsolationSystem` list.
    pub En1998IsolationSystemDelta { removal: En1998IsolationSystemRemoval, insertion: En1998IsolationSystemInsertion, relocation: En1998IsolationSystemRelocation, modification: En1998IsolationSystemModification, row: semio_s_artifact_norm_en1998_model::En1998IsolationSystem, patch: En1998IsolationSystemPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998IsolationSystem>, key: String = by En1998IsolationSystemDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998PierBase`.
    pub En1998PierBasePatch of semio_s_artifact_norm_en1998_model::En1998PierBase { set { bridge_id: String, pier_id: String, radius_m: f64, soil_vs_m_s: f64, soil_unit_weight_n_m3: f64, poisson_ratio: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998PierBase` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998PierBaseDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998PierBase> for En1998PierBaseDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998PierBase) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998PierBase` list.
    pub En1998PierBaseDelta { removal: En1998PierBaseRemoval, insertion: En1998PierBaseInsertion, relocation: En1998PierBaseRelocation, modification: En1998PierBaseModification, row: semio_s_artifact_norm_en1998_model::En1998PierBase, patch: En1998PierBasePatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998PierBase>, key: String = by En1998PierBaseDeltaKey }
}
