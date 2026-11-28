//! 🧱️ EN 1991 diff rows (traffic): the sparse field patch, key extractor and keyed row delta of 8 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `BridgeLane` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeLaneKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::BridgeLane> for BridgeLaneKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::BridgeLane) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `SpecialVehicle` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecialVehicleKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::SpecialVehicle> for SpecialVehicleKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::SpecialVehicle) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `DerailmentCase` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DerailmentCaseKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::DerailmentCase> for DerailmentCaseKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::DerailmentCase) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `Footbridge` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootbridgeKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::Footbridge> for FootbridgeKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::Footbridge) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `RailDynamic` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailDynamicKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RailDynamic> for RailDynamicKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RailDynamic) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `BridgeLane`.
    pub En1991BridgeLanePatch of semio_s_artifact_norm_en1991_model::BridgeLane { set { width: f64, offset: f64, lm1_lane: u8 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `BridgeLane` list.
    pub En1991BridgeLaneDelta { removal: En1991BridgeLaneRemoval, insertion: En1991BridgeLaneInsertion, relocation: En1991BridgeLaneRelocation, modification: En1991BridgeLaneModification, row: semio_s_artifact_norm_en1991_model::BridgeLane, patch: En1991BridgeLanePatch, list: Vec<semio_s_artifact_norm_en1991_model::BridgeLane>, key: String = by BridgeLaneKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `SpecialVehicle`.
    pub En1991SpecialVehiclePatch of semio_s_artifact_norm_en1991_model::SpecialVehicle { set { designation: String, x: f64, y: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `SpecialVehicle` list.
    pub En1991SpecialVehicleDelta { removal: En1991SpecialVehicleRemoval, insertion: En1991SpecialVehicleInsertion, relocation: En1991SpecialVehicleRelocation, modification: En1991SpecialVehicleModification, row: semio_s_artifact_norm_en1991_model::SpecialVehicle, patch: En1991SpecialVehiclePatch, list: Vec<semio_s_artifact_norm_en1991_model::SpecialVehicle>, key: String = by SpecialVehicleKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `DerailmentCase`.
    pub En1991DerailmentCasePatch of semio_s_artifact_norm_en1991_model::DerailmentCase { set { distance: f64, design_force_x: f64, design_force_y: f64, x: f64, y: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `DerailmentCase` list.
    pub En1991DerailmentCaseDelta { removal: En1991DerailmentCaseRemoval, insertion: En1991DerailmentCaseInsertion, relocation: En1991DerailmentCaseRelocation, modification: En1991DerailmentCaseModification, row: semio_s_artifact_norm_en1991_model::DerailmentCase, patch: En1991DerailmentCasePatch, list: Vec<semio_s_artifact_norm_en1991_model::DerailmentCase>, key: String = by DerailmentCaseKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `Footbridge`.
    pub En1991FootbridgePatch of semio_s_artifact_norm_en1991_model::Footbridge { set { loaded_length: f64, deck_width: f64, natural_frequency: f64 , assumed_service_axle: f64} }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `Footbridge` list.
    pub En1991FootbridgeDelta { removal: En1991FootbridgeRemoval, insertion: En1991FootbridgeInsertion, relocation: En1991FootbridgeRelocation, modification: En1991FootbridgeModification, row: semio_s_artifact_norm_en1991_model::Footbridge, patch: En1991FootbridgePatch, list: Vec<semio_s_artifact_norm_en1991_model::Footbridge>, key: String = by FootbridgeKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RailDynamic`.
    pub En1991RailDynamicPatch of semio_s_artifact_norm_en1991_model::RailDynamic { set { determinant_length: f64, maintenance: String } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RailDynamic` list.
    pub En1991RailDynamicDelta { removal: En1991RailDynamicRemoval, insertion: En1991RailDynamicInsertion, relocation: En1991RailDynamicRelocation, modification: En1991RailDynamicModification, row: semio_s_artifact_norm_en1991_model::RailDynamic, patch: En1991RailDynamicPatch, list: Vec<semio_s_artifact_norm_en1991_model::RailDynamic>, key: String = by RailDynamicKey }
}

/// 🔑️ Key extractor of the foreign `RailLoadGroup` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailLoadGroupKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RailLoadGroup> for RailLoadGroupKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RailLoadGroup) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RailLoadGroup`.
    pub En1991RailLoadGroupPatch of semio_s_artifact_norm_en1991_model::RailLoadGroup { set { load_group: String, factor_vertical: f64, factor_longitudinal: f64, factor_lateral: f64, assumed_axle_load: f64, assumed_udl: f64, assumed_longitudinal: f64, assumed_lateral: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RailLoadGroup` list.
    pub En1991RailLoadGroupDelta { removal: En1991RailLoadGroupRemoval, insertion: En1991RailLoadGroupInsertion, relocation: En1991RailLoadGroupRelocation, modification: En1991RailLoadGroupModification, row: semio_s_artifact_norm_en1991_model::RailLoadGroup, patch: En1991RailLoadGroupPatch, list: Vec<semio_s_artifact_norm_en1991_model::RailLoadGroup>, key: String = by RailLoadGroupKey }
}

/// 🔑️ Key extractor of the foreign `RailDerailment` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailDerailmentKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RailDerailment> for RailDerailmentKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RailDerailment) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RailDerailment`.
    pub En1991RailDerailmentPatch of semio_s_artifact_norm_en1991_model::RailDerailment { set { situation: String, assumed_line_load: f64, loaded_length: f64, offset: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RailDerailment` list.
    pub En1991RailDerailmentDelta { removal: En1991RailDerailmentRemoval, insertion: En1991RailDerailmentInsertion, relocation: En1991RailDerailmentRelocation, modification: En1991RailDerailmentModification, row: semio_s_artifact_norm_en1991_model::RailDerailment, patch: En1991RailDerailmentPatch, list: Vec<semio_s_artifact_norm_en1991_model::RailDerailment>, key: String = by RailDerailmentKey }
}

/// 🔑️ Key extractor of the foreign `FatigueModel` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FatigueModelKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::FatigueModel> for FatigueModelKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::FatigueModel) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `FatigueModel`.
    pub En1991FatigueModelPatch of semio_s_artifact_norm_en1991_model::FatigueModel { set { model: String, lane: u8, assumed_axle_load: f64, assumed_udl: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `FatigueModel` list.
    pub En1991FatigueModelDelta { removal: En1991FatigueModelRemoval, insertion: En1991FatigueModelInsertion, relocation: En1991FatigueModelRelocation, modification: En1991FatigueModelModification, row: semio_s_artifact_norm_en1991_model::FatigueModel, patch: En1991FatigueModelPatch, list: Vec<semio_s_artifact_norm_en1991_model::FatigueModel>, key: String = by FatigueModelKey }
}
