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
semio_s_plugin_norm_compliance::nested_patch! {
    /// 🩹️ Sparse load case changes with explicit clearing of optional evidence.
    En1997FootingsLoadCasesPatch for semio_s_artifact_norm_en1997_model::FoundationLoadCase {
        leaf design_situation: semio_s_artifact_norm_en1997_model::SituationChoice,
        leaf vertical_permanent: f64,
        leaf vertical_variable: f64,
        leaf horizontal_permanent: f64,
        leaf horizontal_variable: f64,
        leaf moment_permanent: f64,
        leaf moment_variable: f64,
        clearable precaution_reference: String = (clear_precaution_reference),
        clear clear_precaution_reference: bool = (precaution_reference),
        clearable precaution_assessment: String = (clear_precaution_assessment),
        clear clear_precaution_assessment: bool = (precaution_assessment),
        clearable precaution_conclusion: String = (clear_precaution_conclusion),
        clear clear_precaution_conclusion: bool = (precaution_conclusion)
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `load_cases` list (rows keyed by `id`).
    pub En1997FootingsLoadCasesRows { removal: En1997FootingsLoadCasesRemoved, insertion: En1997FootingsLoadCasesInserted, relocation: En1997FootingsLoadCasesMoved, modification: En1997FootingsLoadCasesModified, row: semio_s_artifact_norm_en1997_model::FoundationLoadCase, patch: En1997FootingsLoadCasesPatch, list: Vec<semio_s_artifact_norm_en1997_model::FoundationLoadCase>, key: String = by FoundationLoadCaseKey }
}
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_s_plugin_norm_compliance::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse footing patch with a direct load-case delta and explicit evidence clearing.
pub struct En1997FootingsPatch {
    pub width: Option<f64>,
    pub length: Option<f64>,
    pub embedment: Option<f64>,
    pub base_inclination_deg: Option<f64>,
    pub settlement_limit: Option<f64>,
    pub load_cases: En1997FootingsLoadCasesRows,
    pub base_interface_friction_deg: Option<f64>,
    pub clear_base_interface_friction_deg: Option<bool>,
    pub base_interface_reference: Option<String>,
    pub clear_base_interface_reference: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::SpreadFoundation> for En1997FootingsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::SpreadFoundation, capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = self.width { row.width = value; }
        if let Some(value) = self.length { row.length = value; }
        if let Some(value) = self.embedment { row.embedment = value; }
        if let Some(value) = self.base_inclination_deg { row.base_inclination_deg = value; }
        if let Some(value) = self.settlement_limit { row.settlement_limit = value; }
        if self.clear_base_interface_friction_deg == Some(true) { row.base_interface_friction_deg = None; } else if let Some(value) = &self.base_interface_friction_deg { row.base_interface_friction_deg = Some(value.clone()); }
        if self.clear_base_interface_reference == Some(true) { row.base_interface_reference = None; } else if let Some(value) = &self.base_interface_reference { row.base_interface_reference = Some(value.clone()); }
        let next = self.load_cases.commit_onto(&row.load_cases, capability).map_err(|error| error.under(["load_cases"]))?;
        En1997FootingsLoadCasesRows::retire_list(std::mem::replace(&mut row.load_cases, next));
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.width.is_some() { self.width = later.width; }
        if later.length.is_some() { self.length = later.length; }
        if later.embedment.is_some() { self.embedment = later.embedment; }
        if later.base_inclination_deg.is_some() { self.base_inclination_deg = later.base_inclination_deg; }
        if later.settlement_limit.is_some() { self.settlement_limit = later.settlement_limit; }
        if later.clear_base_interface_friction_deg == Some(true) { self.clear_base_interface_friction_deg = Some(true); self.base_interface_friction_deg = None; } else if later.base_interface_friction_deg.is_some() { self.base_interface_friction_deg = later.base_interface_friction_deg; self.clear_base_interface_friction_deg = None; }
        if later.clear_base_interface_reference == Some(true) { self.clear_base_interface_reference = Some(true); self.base_interface_reference = None; } else if later.base_interface_reference.is_some() { self.base_interface_reference = later.base_interface_reference; self.clear_base_interface_reference = None; }
        self.load_cases.absorb(later.load_cases);
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::SpreadFoundation) -> Self {
        Self {
            width: self.width.as_ref().map(|_| row.width.clone()),
            length: self.length.as_ref().map(|_| row.length.clone()),
            embedment: self.embedment.as_ref().map(|_| row.embedment.clone()),
            base_inclination_deg: self.base_inclination_deg.as_ref().map(|_| row.base_inclination_deg.clone()),
            settlement_limit: self.settlement_limit.as_ref().map(|_| row.settlement_limit.clone()),
            load_cases: self.load_cases.inverse(&row.load_cases),
            base_interface_friction_deg: if self.base_interface_friction_deg.is_some() || self.clear_base_interface_friction_deg == Some(true) { row.base_interface_friction_deg.clone() } else { None },
            clear_base_interface_friction_deg: if (self.base_interface_friction_deg.is_some() || self.clear_base_interface_friction_deg == Some(true)) && row.base_interface_friction_deg.is_none() { Some(true) } else { None },
            base_interface_reference: if self.base_interface_reference.is_some() || self.clear_base_interface_reference == Some(true) { row.base_interface_reference.clone() } else { None },
            clear_base_interface_reference: if (self.base_interface_reference.is_some() || self.clear_base_interface_reference == Some(true)) && row.base_interface_reference.is_none() { Some(true) } else { None },
        }
    }
    fn is_empty(&self) -> bool {
        true && self.width.is_none() && self.length.is_none() && self.embedment.is_none() && self.base_inclination_deg.is_none() && self.settlement_limit.is_none() && self.load_cases.is_empty() && self.base_interface_friction_deg.is_none() && self.clear_base_interface_friction_deg != Some(true) && self.base_interface_reference.is_none() && self.clear_base_interface_reference != Some(true)
    }
    fn retire_cold(self) { self.load_cases.retire_cold(); }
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
