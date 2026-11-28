//! 🧱️ EN 1991 diff rows (execution): the sparse field patch, key extractor and keyed row delta of 5 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `ConstructionStage` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstructionStageKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::ConstructionStage> for ConstructionStageKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::ConstructionStage) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `ConstructionLoad` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstructionLoadKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::ConstructionLoad> for ConstructionLoadKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::ConstructionLoad) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `ExecutionImperfection` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExecutionImperfectionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::ExecutionImperfection> for ExecutionImperfectionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::ExecutionImperfection) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `CraneHoist` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneHoistKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::CraneHoist> for CraneHoistKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::CraneHoist) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `BulkSolid` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulkSolidKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::BulkSolid> for BulkSolidKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::BulkSolid) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ConstructionStage`.
    pub En1991ConstructionStagePatch of semio_s_artifact_norm_en1991_model::ConstructionStage { set { activity: String, duration_days: f64, return_years: f64, assumed_qk: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `ConstructionStage` list.
    pub En1991ConstructionStageDelta { removal: En1991ConstructionStageRemoval, insertion: En1991ConstructionStageInsertion, relocation: En1991ConstructionStageRelocation, modification: En1991ConstructionStageModification, row: semio_s_artifact_norm_en1991_model::ConstructionStage, patch: En1991ConstructionStagePatch, list: Vec<semio_s_artifact_norm_en1991_model::ConstructionStage>, key: String = by ConstructionStageKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ConstructionLoad`.
    pub En1991ConstructionLoadPatch of semio_s_artifact_norm_en1991_model::ConstructionLoad { set { stage: String, kind: u8, magnitude: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `ConstructionLoad` list.
    pub En1991ConstructionLoadDelta { removal: En1991ConstructionLoadRemoval, insertion: En1991ConstructionLoadInsertion, relocation: En1991ConstructionLoadRelocation, modification: En1991ConstructionLoadModification, row: semio_s_artifact_norm_en1991_model::ConstructionLoad, patch: En1991ConstructionLoadPatch, list: Vec<semio_s_artifact_norm_en1991_model::ConstructionLoad>, key: String = by ConstructionLoadKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ExecutionImperfection`.
    pub En1991ExecutionImperfectionPatch of semio_s_artifact_norm_en1991_model::ExecutionImperfection { set { height: f64, tolerance: f64, vertical_load: f64, x: f64, y: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `ExecutionImperfection` list.
    pub En1991ExecutionImperfectionDelta { removal: En1991ExecutionImperfectionRemoval, insertion: En1991ExecutionImperfectionInsertion, relocation: En1991ExecutionImperfectionRelocation, modification: En1991ExecutionImperfectionModification, row: semio_s_artifact_norm_en1991_model::ExecutionImperfection, patch: En1991ExecutionImperfectionPatch, list: Vec<semio_s_artifact_norm_en1991_model::ExecutionImperfection>, key: String = by ExecutionImperfectionKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `CraneHoist`.
    pub En1991CraneHoistPatch of semio_s_artifact_norm_en1991_model::CraneHoist { set { rated_load: f64, release_fraction: f64, release_device: String } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `CraneHoist` list.
    pub En1991CraneHoistDelta { removal: En1991CraneHoistRemoval, insertion: En1991CraneHoistInsertion, relocation: En1991CraneHoistRelocation, modification: En1991CraneHoistModification, row: semio_s_artifact_norm_en1991_model::CraneHoist, patch: En1991CraneHoistPatch, list: Vec<semio_s_artifact_norm_en1991_model::CraneHoist>, key: String = by CraneHoistKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `BulkSolid`.
    pub En1991BulkSolidPatch of semio_s_artifact_norm_en1991_model::BulkSolid { set { internal_friction: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `BulkSolid` list.
    pub En1991BulkSolidDelta { removal: En1991BulkSolidRemoval, insertion: En1991BulkSolidInsertion, relocation: En1991BulkSolidRelocation, modification: En1991BulkSolidModification, row: semio_s_artifact_norm_en1991_model::BulkSolid, patch: En1991BulkSolidPatch, list: Vec<semio_s_artifact_norm_en1991_model::BulkSolid>, key: String = by BulkSolidKey }
}
