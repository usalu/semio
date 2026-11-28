//! 🧱️ EN 1991 diff rows (gravity): the sparse field patch, key extractor and keyed row delta of 4 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `FloorArea` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorAreaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::FloorArea> for FloorAreaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::FloorArea) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `SelfWeightElement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfWeightElementKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::SelfWeightElement> for SelfWeightElementKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::SelfWeightElement) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `LoadDispersal` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadDispersalKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::LoadDispersal> for LoadDispersalKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::LoadDispersal) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `RotatingMachine` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotatingMachineKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RotatingMachine> for RotatingMachineKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RotatingMachine) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `FloorArea`.
    pub En1991FloorPatch of semio_s_artifact_norm_en1991_model::FloorArea { set { category: String, area: f64, assumed_qk: f64, assumed_qk_concentrated: f64, assumed_partitions: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `FloorArea` list.
    pub En1991FloorDelta { removal: En1991FloorRemoval, insertion: En1991FloorInsertion, relocation: En1991FloorRelocation, modification: En1991FloorModification, row: semio_s_artifact_norm_en1991_model::FloorArea, patch: En1991FloorPatch, list: Vec<semio_s_artifact_norm_en1991_model::FloorArea>, key: String = by FloorAreaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `SelfWeightElement`.
    pub En1991SelfWeightElementPatch of semio_s_artifact_norm_en1991_model::SelfWeightElement { set { material: String, thickness: f64, assumed_gk: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `SelfWeightElement` list.
    pub En1991SelfWeightElementDelta { removal: En1991SelfWeightElementRemoval, insertion: En1991SelfWeightElementInsertion, relocation: En1991SelfWeightElementRelocation, modification: En1991SelfWeightElementModification, row: semio_s_artifact_norm_en1991_model::SelfWeightElement, patch: En1991SelfWeightElementPatch, list: Vec<semio_s_artifact_norm_en1991_model::SelfWeightElement>, key: String = by SelfWeightElementKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `LoadDispersal`.
    pub En1991LoadDispersalPatch of semio_s_artifact_norm_en1991_model::LoadDispersal { set { wheel_length: f64, wheel_width: f64, pavement_thickness: f64, slab_thickness: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `LoadDispersal` list.
    pub En1991LoadDispersalDelta { removal: En1991LoadDispersalRemoval, insertion: En1991LoadDispersalInsertion, relocation: En1991LoadDispersalRelocation, modification: En1991LoadDispersalModification, row: semio_s_artifact_norm_en1991_model::LoadDispersal, patch: En1991LoadDispersalPatch, list: Vec<semio_s_artifact_norm_en1991_model::LoadDispersal>, key: String = by LoadDispersalKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RotatingMachine`.
    pub En1991RotatingMachinePatch of semio_s_artifact_norm_en1991_model::RotatingMachine { set { mass: f64, eccentricity: f64, frequency: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RotatingMachine` list.
    pub En1991RotatingMachineDelta { removal: En1991RotatingMachineRemoval, insertion: En1991RotatingMachineInsertion, relocation: En1991RotatingMachineRelocation, modification: En1991RotatingMachineModification, row: semio_s_artifact_norm_en1991_model::RotatingMachine, patch: En1991RotatingMachinePatch, list: Vec<semio_s_artifact_norm_en1991_model::RotatingMachine>, key: String = by RotatingMachineKey }
}
