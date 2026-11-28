//! 🧱️ EN 1991 diff rows (atmospheric): the sparse field patch, key extractor and keyed row delta of 8 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `RoofArea` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofAreaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RoofArea> for RoofAreaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RoofArea) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `WindFace` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindFaceKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::WindFace> for WindFaceKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::WindFace) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `RoofSurface` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofSurfaceKey;

/// 🔑️ Key extractor of the foreign `Placement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacementKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::RoofSurface> for RoofSurfaceKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::RoofSurface) -> String {
        row.id.clone()
    }
}

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::Placement> for PlacementKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::Placement) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `WindBridge` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindBridgeKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::WindBridge> for WindBridgeKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::WindBridge) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `DynamicElement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DynamicElementKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::DynamicElement> for DynamicElementKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::DynamicElement) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `ThermalSection` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermalSectionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::ThermalSection> for ThermalSectionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::ThermalSection) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RoofArea`.
    pub En1991RoofPatch of semio_s_artifact_norm_en1991_model::RoofArea { set { roof_type: String, pitch_deg: f64, c_e: f64, c_t: f64, has_parapet: bool, parapet_height: f64, drift_obstruction_height: f64, multi_span: bool, assumed_sk: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RoofArea` list.
    pub En1991RoofDelta { removal: En1991RoofRemoval, insertion: En1991RoofInsertion, relocation: En1991RoofRelocation, modification: En1991RoofModification, row: semio_s_artifact_norm_en1991_model::RoofArea, patch: En1991RoofPatch, list: Vec<semio_s_artifact_norm_en1991_model::RoofArea>, key: String = by RoofAreaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `WindFace`.
    pub En1991WindFacePatch of semio_s_artifact_norm_en1991_model::WindFace { set { zone: String, z: f64, c_pe10: f64, c_pe1: f64, c_pi: f64, c_s: f64, c_d: f64, loaded_area: f64, assumed_wp: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `WindFace` list.
    pub En1991WindFaceDelta { removal: En1991WindFaceRemoval, insertion: En1991WindFaceInsertion, relocation: En1991WindFaceRelocation, modification: En1991WindFaceModification, row: semio_s_artifact_norm_en1991_model::WindFace, patch: En1991WindFacePatch, list: Vec<semio_s_artifact_norm_en1991_model::WindFace>, key: String = by WindFaceKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `RoofSurface`.
    pub En1991RoofSurfacePatch of semio_s_artifact_norm_en1991_model::RoofSurface { set { face: String, shape: String, pitch_deg: f64, extent: f64 } }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `Placement`.
    pub En1991PlacementPatch of semio_s_artifact_norm_en1991_model::Placement { set { x: f64, y: f64, z: f64, yaw: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `RoofSurface` list.
    pub En1991RoofSurfaceDelta { removal: En1991RoofSurfaceRemoval, insertion: En1991RoofSurfaceInsertion, relocation: En1991RoofSurfaceRelocation, modification: En1991RoofSurfaceModification, row: semio_s_artifact_norm_en1991_model::RoofSurface, patch: En1991RoofSurfacePatch, list: Vec<semio_s_artifact_norm_en1991_model::RoofSurface>, key: String = by RoofSurfaceKey }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `Placement` list.
    pub En1991PlacementDelta { removal: En1991PlacementRemoval, insertion: En1991PlacementInsertion, relocation: En1991PlacementRelocation, modification: En1991PlacementModification, row: semio_s_artifact_norm_en1991_model::Placement, patch: En1991PlacementPatch, list: Vec<semio_s_artifact_norm_en1991_model::Placement>, key: String = by PlacementKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `WindBridge`.
    pub En1991WindBridgePatch of semio_s_artifact_norm_en1991_model::WindBridge { set { deck_width: f64, deck_depth: f64, parapet_kind: u8, parapet_height: f64, traffic_kind: u8, height_above_ground: f64, span: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `WindBridge` list.
    pub En1991WindBridgeDelta { removal: En1991WindBridgeRemoval, insertion: En1991WindBridgeInsertion, relocation: En1991WindBridgeRelocation, modification: En1991WindBridgeModification, row: semio_s_artifact_norm_en1991_model::WindBridge, patch: En1991WindBridgePatch, list: Vec<semio_s_artifact_norm_en1991_model::WindBridge>, key: String = by WindBridgeKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `DynamicElement`.
    pub En1991DynamicElementPatch of semio_s_artifact_norm_en1991_model::DynamicElement { set { height: f64, width: f64, first_frequency: f64, log_decrement: f64, mass_per_length: f64, strouhal: f64, assumed_cscd: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `DynamicElement` list.
    pub En1991DynamicElementDelta { removal: En1991DynamicElementRemoval, insertion: En1991DynamicElementInsertion, relocation: En1991DynamicElementRelocation, modification: En1991DynamicElementModification, row: semio_s_artifact_norm_en1991_model::DynamicElement, patch: En1991DynamicElementPatch, list: Vec<semio_s_artifact_norm_en1991_model::DynamicElement>, key: String = by DynamicElementKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ThermalSection`.
    pub En1991ThermalSectionPatch of semio_s_artifact_norm_en1991_model::ThermalSection { set { deck_type: u8, surfacing: u8, length: f64, depth: f64, alpha_micro: f64, assumed_range: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `ThermalSection` list.
    pub En1991ThermalSectionDelta { removal: En1991ThermalSectionRemoval, insertion: En1991ThermalSectionInsertion, relocation: En1991ThermalSectionRelocation, modification: En1991ThermalSectionModification, row: semio_s_artifact_norm_en1991_model::ThermalSection, patch: En1991ThermalSectionPatch, list: Vec<semio_s_artifact_norm_en1991_model::ThermalSection>, key: String = by ThermalSectionKey }
}

/// 🔑️ Key extractor of the foreign `SnowGuard` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnowGuardKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::SnowGuard> for SnowGuardKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::SnowGuard) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `SnowGuard`.
    pub En1991SnowGuardPatch of semio_s_artifact_norm_en1991_model::SnowGuard { set { roof_id: String, slope_length: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `SnowGuard` list.
    pub En1991SnowGuardDelta { removal: En1991SnowGuardRemoval, insertion: En1991SnowGuardInsertion, relocation: En1991SnowGuardRelocation, modification: En1991SnowGuardModification, row: semio_s_artifact_norm_en1991_model::SnowGuard, patch: En1991SnowGuardPatch, list: Vec<semio_s_artifact_norm_en1991_model::SnowGuard>, key: String = by SnowGuardKey }
}
