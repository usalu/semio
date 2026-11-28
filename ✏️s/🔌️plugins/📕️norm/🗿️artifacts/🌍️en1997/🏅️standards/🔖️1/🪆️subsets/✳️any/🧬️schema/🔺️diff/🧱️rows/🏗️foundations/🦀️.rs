//! 🧱️ EN 1997 diff rows (foundations): the sparse field patch, key extractor and keyed row delta of 6 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `SpreadFoundation` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadFoundationKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::SpreadFoundation> for SpreadFoundationKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::SpreadFoundation) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `Pile` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::Pile> for PileKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::Pile) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `PileGroup` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileGroupKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::PileGroup> for PileGroupKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::PileGroup) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `Placement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacementKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::Placement> for PlacementKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::Placement) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `FoundationLoadCase` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoundationLoadCaseKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::FoundationLoadCase> for FoundationLoadCaseKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::FoundationLoadCase) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `load_cases` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997FootingsLoadCasesPatch of semio_s_artifact_norm_en1997_model::FoundationLoadCase { set { design_situation: semio_s_artifact_norm_en1997_model::SituationChoice, vertical_permanent: f64, vertical_variable: f64, horizontal_permanent: f64, horizontal_variable: f64, moment_permanent: f64, moment_variable: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `load_cases` list (rows keyed by `id`).
    pub En1997FootingsLoadCasesRows { removal: En1997FootingsLoadCasesRemoved, insertion: En1997FootingsLoadCasesInserted, relocation: En1997FootingsLoadCasesMoved, modification: En1997FootingsLoadCasesModified, row: semio_s_artifact_norm_en1997_model::FoundationLoadCase, patch: En1997FootingsLoadCasesPatch, list: Vec<semio_s_artifact_norm_en1997_model::FoundationLoadCase>, key: String = by FoundationLoadCaseKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `footings` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997FootingsPatch of semio_s_artifact_norm_en1997_model::SpreadFoundation { set { width: f64, length: f64, embedment: f64, base_inclination_deg: f64, settlement_limit: f64 } nest { load_cases: En1997FootingsLoadCasesRows } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `footings` list (rows keyed by `id`).
    pub En1997FootingsRows { removal: En1997FootingsRemoved, insertion: En1997FootingsInserted, relocation: En1997FootingsMoved, modification: En1997FootingsModified, row: semio_s_artifact_norm_en1997_model::SpreadFoundation, patch: En1997FootingsPatch, list: Vec<semio_s_artifact_norm_en1997_model::SpreadFoundation>, key: String = by SpreadFoundationKey }
}
/// 🔑️ Key extractor of the foreign `PileTestProfile` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileTestProfileKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::PileTestProfile> for PileTestProfileKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::PileTestProfile) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `test_profiles` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997PilesTestProfilesPatch of semio_s_artifact_norm_en1997_model::PileTestProfile { set { shaft_resistance: f64, base_resistance: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `test_profiles` list (rows keyed by `id`).
    pub En1997PilesTestProfilesRows { removal: En1997PilesTestProfilesRemoved, insertion: En1997PilesTestProfilesInserted, relocation: En1997PilesTestProfilesMoved, modification: En1997PilesTestProfilesModified, row: semio_s_artifact_norm_en1997_model::PileTestProfile, patch: En1997PilesTestProfilesPatch, list: Vec<semio_s_artifact_norm_en1997_model::PileTestProfile>, key: String = by PileTestProfileKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `piles` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997PilesPatch of semio_s_artifact_norm_en1997_model::Pile { set { pile_type: semio_s_artifact_norm_en1997_model::PileType, diameter: f64, length: f64, count: u32, alpha_s: f64, unit_shaft_resistance: f64, unit_base_resistance: f64, compression_permanent: f64, compression_variable: f64, tension_permanent: f64, tension_variable: f64, bending_stiffness_ei: f64, horizontal_subgrade_modulus: f64, lateral_head_load: f64, elastic_modulus: f64, settling_thickness: f64, negative_friction_beta: f64, dynamic_test_count: f64, dynamic_resistance_mean: f64, dynamic_resistance_min: f64, hammer_weight: f64, drop_height: f64, set_per_blow: f64, elastic_compression: f64, hammer_efficiency: f64, concrete_class: semio_s_artifact_norm_en1997_model::PileConcreteClass } nest { test_profiles: En1997PilesTestProfilesRows } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `piles` list (rows keyed by `id`).
    pub En1997PilesRows { removal: En1997PilesRemoved, insertion: En1997PilesInserted, relocation: En1997PilesMoved, modification: En1997PilesModified, row: semio_s_artifact_norm_en1997_model::Pile, patch: En1997PilesPatch, list: Vec<semio_s_artifact_norm_en1997_model::Pile>, key: String = by PileKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `pile_groups` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997PileGroupsPatch of semio_s_artifact_norm_en1997_model::PileGroup { set { pile_id: String, rows: u32, columns: u32, spacing: f64, cap_vertical: f64, cap_moment_x: f64, cap_moment_y: f64, single_resistance: f64, shaft_cohesion_sum: f64, base_cohesion: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `pile_groups` list (rows keyed by `id`).
    pub En1997PileGroupsRows { removal: En1997PileGroupsRemoved, insertion: En1997PileGroupsInserted, relocation: En1997PileGroupsMoved, modification: En1997PileGroupsModified, row: semio_s_artifact_norm_en1997_model::PileGroup, patch: En1997PileGroupsPatch, list: Vec<semio_s_artifact_norm_en1997_model::PileGroup>, key: String = by PileGroupKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `placements` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997PlacementsPatch of semio_s_artifact_norm_en1997_model::Placement { set { x: f64, y: f64, z: f64, yaw: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `placements` list (rows keyed by `id`).
    pub En1997PlacementsRows { removal: En1997PlacementsRemoved, insertion: En1997PlacementsInserted, relocation: En1997PlacementsMoved, modification: En1997PlacementsModified, row: semio_s_artifact_norm_en1997_model::Placement, patch: En1997PlacementsPatch, list: Vec<semio_s_artifact_norm_en1997_model::Placement>, key: String = by PlacementKey }
}
