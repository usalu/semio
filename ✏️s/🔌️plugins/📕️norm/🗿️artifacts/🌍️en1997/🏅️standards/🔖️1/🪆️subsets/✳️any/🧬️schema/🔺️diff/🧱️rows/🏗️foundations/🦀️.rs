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
/// 🔑️ Key extractor of the foreign `VariableAction` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariableActionKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::VariableAction> for VariableActionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::VariableAction) -> String {
        row.id.clone()
    }
}
semio_s_plugin_norm_compliance::nested_patch! {
    /// 🩹️ Sparse changes of one variable action.
    En1997FootingsLoadCasesVariableActionsPatch for semio_s_artifact_norm_en1997_model::VariableAction {
        leaf category: semio_s_artifact_norm_en1997_model::VariableActionCategory,
        leaf vertical: f64,
        leaf horizontal: f64,
        leaf moment: f64,
        clearable horizontal_lengthwise: f64 = (clear_horizontal_lengthwise),
        clear clear_horizontal_lengthwise: bool = (horizontal_lengthwise),
        clearable moment_lengthwise: f64 = (clear_moment_lengthwise),
        clear clear_moment_lengthwise: bool = (moment_lengthwise)
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `variable_actions` list (rows keyed by `id`).
    pub En1997FootingsLoadCasesVariableActionsRows { removal: En1997FootingsLoadCasesVariableActionsRemoved, insertion: En1997FootingsLoadCasesVariableActionsInserted, relocation: En1997FootingsLoadCasesVariableActionsMoved, modification: En1997FootingsLoadCasesVariableActionsModified, row: semio_s_artifact_norm_en1997_model::VariableAction, patch: En1997FootingsLoadCasesVariableActionsPatch, list: Vec<semio_s_artifact_norm_en1997_model::VariableAction>, key: String = by VariableActionKey }
}
semio_s_plugin_norm_compliance::nested_patch! {
    /// 🩹️ Sparse load case changes with explicit clearing of optional evidence.
    En1997FootingsLoadCasesPatch for semio_s_artifact_norm_en1997_model::FoundationLoadCase {
        leaf design_situation: semio_s_artifact_norm_en1997_model::SituationChoice,
        leaf vertical_permanent: f64,
        leaf horizontal_permanent: f64,
        leaf moment_permanent: f64,
        rows variable_actions: En1997FootingsLoadCasesVariableActionsRows = "variable_actions",
        clearable precaution_reference: String = (clear_precaution_reference),
        clear clear_precaution_reference: bool = (precaution_reference),
        clearable precaution_assessment: String = (clear_precaution_assessment),
        clear clear_precaution_assessment: bool = (precaution_assessment),
        clearable precaution_conclusion: semio_s_artifact_norm_en1997_model::PrecautionConclusion = (clear_precaution_conclusion),
        clear clear_precaution_conclusion: bool = (precaution_conclusion),
        clearable horizontal_permanent_lengthwise: f64 = (clear_horizontal_permanent_lengthwise),
        clear clear_horizontal_permanent_lengthwise: bool = (horizontal_permanent_lengthwise),
        clearable moment_permanent_lengthwise: f64 = (clear_moment_permanent_lengthwise),
        clear clear_moment_permanent_lengthwise: bool = (moment_permanent_lengthwise)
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
/// 🔑️ Key extractor of the foreign `PileVariableAction` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileVariableActionKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::PileVariableAction> for PileVariableActionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::PileVariableAction) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `variable_actions` row addressed by its key.
    pub En1997PilesVariableActionsPatch of semio_s_artifact_norm_en1997_model::PileVariableAction { set { category: semio_s_artifact_norm_en1997_model::VariableActionCategory, compression: f64, tension: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `variable_actions` list (rows keyed by `id`).
    pub En1997PilesVariableActionsRows { removal: En1997PilesVariableActionsRemoved, insertion: En1997PilesVariableActionsInserted, relocation: En1997PilesVariableActionsMoved, modification: En1997PilesVariableActionsModified, row: semio_s_artifact_norm_en1997_model::PileVariableAction, patch: En1997PilesVariableActionsPatch, list: Vec<semio_s_artifact_norm_en1997_model::PileVariableAction>, key: String = by PileVariableActionKey }
}
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_s_plugin_norm_compliance::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse patch of the `piles` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
pub struct En1997PilesPatch {
    pub pile_type: Option<semio_s_artifact_norm_en1997_model::PileType>,
    pub diameter: Option<f64>,
    pub length: Option<f64>,
    pub count: Option<u32>,
    pub alpha_s: Option<f64>,
    pub unit_shaft_resistance: Option<f64>,
    pub unit_base_resistance: Option<f64>,
    pub compression_permanent: Option<f64>,
    pub tension_permanent: Option<f64>,
    pub bending_stiffness_ei: Option<f64>,
    pub horizontal_subgrade_modulus: Option<f64>,
    pub lateral_head_load: Option<f64>,
    pub elastic_modulus: Option<f64>,
    pub settling_thickness: Option<f64>,
    pub negative_friction_beta: Option<f64>,
    pub dynamic_test_count: Option<f64>,
    pub dynamic_resistance_mean: Option<f64>,
    pub dynamic_resistance_min: Option<f64>,
    pub hammer_weight: Option<f64>,
    pub drop_height: Option<f64>,
    pub set_per_blow: Option<f64>,
    pub elastic_compression: Option<f64>,
    pub hammer_efficiency: Option<f64>,
    pub concrete_class: Option<semio_s_artifact_norm_en1997_model::PileConcreteClass>,
    pub variable_actions: En1997PilesVariableActionsRows,
    pub test_profiles: En1997PilesTestProfilesRows,
    pub shaft_mobilisation_settlement: Option<f64>,
    pub clear_shaft_mobilisation_settlement: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::Pile> for En1997PilesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::Pile, capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.pile_type { row.pile_type = value.clone(); }
        if let Some(value) = &self.diameter { row.diameter = value.clone(); }
        if let Some(value) = &self.length { row.length = value.clone(); }
        if let Some(value) = &self.count { row.count = value.clone(); }
        if let Some(value) = &self.alpha_s { row.alpha_s = value.clone(); }
        if let Some(value) = &self.unit_shaft_resistance { row.unit_shaft_resistance = value.clone(); }
        if let Some(value) = &self.unit_base_resistance { row.unit_base_resistance = value.clone(); }
        if let Some(value) = &self.compression_permanent { row.compression_permanent = value.clone(); }
        if let Some(value) = &self.tension_permanent { row.tension_permanent = value.clone(); }
        if let Some(value) = &self.bending_stiffness_ei { row.bending_stiffness_ei = value.clone(); }
        if let Some(value) = &self.horizontal_subgrade_modulus { row.horizontal_subgrade_modulus = value.clone(); }
        if let Some(value) = &self.lateral_head_load { row.lateral_head_load = value.clone(); }
        if let Some(value) = &self.elastic_modulus { row.elastic_modulus = value.clone(); }
        if let Some(value) = &self.settling_thickness { row.settling_thickness = value.clone(); }
        if let Some(value) = &self.negative_friction_beta { row.negative_friction_beta = value.clone(); }
        if let Some(value) = &self.dynamic_test_count { row.dynamic_test_count = value.clone(); }
        if let Some(value) = &self.dynamic_resistance_mean { row.dynamic_resistance_mean = value.clone(); }
        if let Some(value) = &self.dynamic_resistance_min { row.dynamic_resistance_min = value.clone(); }
        if let Some(value) = &self.hammer_weight { row.hammer_weight = value.clone(); }
        if let Some(value) = &self.drop_height { row.drop_height = value.clone(); }
        if let Some(value) = &self.set_per_blow { row.set_per_blow = value.clone(); }
        if let Some(value) = &self.elastic_compression { row.elastic_compression = value.clone(); }
        if let Some(value) = &self.hammer_efficiency { row.hammer_efficiency = value.clone(); }
        if let Some(value) = &self.concrete_class { row.concrete_class = value.clone(); }
        if self.clear_shaft_mobilisation_settlement == Some(true) { row.shaft_mobilisation_settlement = None; } else if self.shaft_mobilisation_settlement.is_some() { row.shaft_mobilisation_settlement = self.shaft_mobilisation_settlement; }
        let next = self.variable_actions.commit_onto(&row.variable_actions, capability).map_err(|error| error.under(["variable_actions"]))?;
        En1997PilesVariableActionsRows::retire_list(std::mem::replace(&mut row.variable_actions, next));
        let next = self.test_profiles.commit_onto(&row.test_profiles, capability).map_err(|error| error.under(["test_profiles"]))?;
        En1997PilesTestProfilesRows::retire_list(std::mem::replace(&mut row.test_profiles, next));
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.pile_type.is_some() { self.pile_type = later.pile_type; }
        if later.diameter.is_some() { self.diameter = later.diameter; }
        if later.length.is_some() { self.length = later.length; }
        if later.count.is_some() { self.count = later.count; }
        if later.alpha_s.is_some() { self.alpha_s = later.alpha_s; }
        if later.unit_shaft_resistance.is_some() { self.unit_shaft_resistance = later.unit_shaft_resistance; }
        if later.unit_base_resistance.is_some() { self.unit_base_resistance = later.unit_base_resistance; }
        if later.compression_permanent.is_some() { self.compression_permanent = later.compression_permanent; }
        if later.tension_permanent.is_some() { self.tension_permanent = later.tension_permanent; }
        if later.bending_stiffness_ei.is_some() { self.bending_stiffness_ei = later.bending_stiffness_ei; }
        if later.horizontal_subgrade_modulus.is_some() { self.horizontal_subgrade_modulus = later.horizontal_subgrade_modulus; }
        if later.lateral_head_load.is_some() { self.lateral_head_load = later.lateral_head_load; }
        if later.elastic_modulus.is_some() { self.elastic_modulus = later.elastic_modulus; }
        if later.settling_thickness.is_some() { self.settling_thickness = later.settling_thickness; }
        if later.negative_friction_beta.is_some() { self.negative_friction_beta = later.negative_friction_beta; }
        if later.dynamic_test_count.is_some() { self.dynamic_test_count = later.dynamic_test_count; }
        if later.dynamic_resistance_mean.is_some() { self.dynamic_resistance_mean = later.dynamic_resistance_mean; }
        if later.dynamic_resistance_min.is_some() { self.dynamic_resistance_min = later.dynamic_resistance_min; }
        if later.hammer_weight.is_some() { self.hammer_weight = later.hammer_weight; }
        if later.drop_height.is_some() { self.drop_height = later.drop_height; }
        if later.set_per_blow.is_some() { self.set_per_blow = later.set_per_blow; }
        if later.elastic_compression.is_some() { self.elastic_compression = later.elastic_compression; }
        if later.hammer_efficiency.is_some() { self.hammer_efficiency = later.hammer_efficiency; }
        if later.concrete_class.is_some() { self.concrete_class = later.concrete_class; }
        if later.clear_shaft_mobilisation_settlement == Some(true) { self.clear_shaft_mobilisation_settlement = Some(true); self.shaft_mobilisation_settlement = None; } else if later.shaft_mobilisation_settlement.is_some() { self.shaft_mobilisation_settlement = later.shaft_mobilisation_settlement; self.clear_shaft_mobilisation_settlement = None; }
        self.variable_actions.absorb(later.variable_actions);
        self.test_profiles.absorb(later.test_profiles);
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::Pile) -> Self {
        Self {
            pile_type: self.pile_type.as_ref().map(|_| row.pile_type.clone()),
            diameter: self.diameter.as_ref().map(|_| row.diameter.clone()),
            length: self.length.as_ref().map(|_| row.length.clone()),
            count: self.count.as_ref().map(|_| row.count.clone()),
            alpha_s: self.alpha_s.as_ref().map(|_| row.alpha_s.clone()),
            unit_shaft_resistance: self.unit_shaft_resistance.as_ref().map(|_| row.unit_shaft_resistance.clone()),
            unit_base_resistance: self.unit_base_resistance.as_ref().map(|_| row.unit_base_resistance.clone()),
            compression_permanent: self.compression_permanent.as_ref().map(|_| row.compression_permanent.clone()),
            tension_permanent: self.tension_permanent.as_ref().map(|_| row.tension_permanent.clone()),
            bending_stiffness_ei: self.bending_stiffness_ei.as_ref().map(|_| row.bending_stiffness_ei.clone()),
            horizontal_subgrade_modulus: self.horizontal_subgrade_modulus.as_ref().map(|_| row.horizontal_subgrade_modulus.clone()),
            lateral_head_load: self.lateral_head_load.as_ref().map(|_| row.lateral_head_load.clone()),
            elastic_modulus: self.elastic_modulus.as_ref().map(|_| row.elastic_modulus.clone()),
            settling_thickness: self.settling_thickness.as_ref().map(|_| row.settling_thickness.clone()),
            negative_friction_beta: self.negative_friction_beta.as_ref().map(|_| row.negative_friction_beta.clone()),
            dynamic_test_count: self.dynamic_test_count.as_ref().map(|_| row.dynamic_test_count.clone()),
            dynamic_resistance_mean: self.dynamic_resistance_mean.as_ref().map(|_| row.dynamic_resistance_mean.clone()),
            dynamic_resistance_min: self.dynamic_resistance_min.as_ref().map(|_| row.dynamic_resistance_min.clone()),
            hammer_weight: self.hammer_weight.as_ref().map(|_| row.hammer_weight.clone()),
            drop_height: self.drop_height.as_ref().map(|_| row.drop_height.clone()),
            set_per_blow: self.set_per_blow.as_ref().map(|_| row.set_per_blow.clone()),
            elastic_compression: self.elastic_compression.as_ref().map(|_| row.elastic_compression.clone()),
            hammer_efficiency: self.hammer_efficiency.as_ref().map(|_| row.hammer_efficiency.clone()),
            concrete_class: self.concrete_class.as_ref().map(|_| row.concrete_class.clone()),
            variable_actions: self.variable_actions.inverse(&row.variable_actions),
            test_profiles: self.test_profiles.inverse(&row.test_profiles),
            shaft_mobilisation_settlement: if self.shaft_mobilisation_settlement.is_some() || self.clear_shaft_mobilisation_settlement == Some(true) { row.shaft_mobilisation_settlement } else { None },
            clear_shaft_mobilisation_settlement: ((self.shaft_mobilisation_settlement.is_some() || self.clear_shaft_mobilisation_settlement == Some(true)) && row.shaft_mobilisation_settlement.is_none()).then_some(true),
        }
    }
    fn is_empty(&self) -> bool {
        self.pile_type.is_none() && self.diameter.is_none() && self.length.is_none() && self.count.is_none() && self.alpha_s.is_none() && self.unit_shaft_resistance.is_none() && self.unit_base_resistance.is_none() && self.compression_permanent.is_none() && self.tension_permanent.is_none() && self.bending_stiffness_ei.is_none() && self.horizontal_subgrade_modulus.is_none() && self.lateral_head_load.is_none() && self.elastic_modulus.is_none() && self.settling_thickness.is_none() && self.negative_friction_beta.is_none() && self.dynamic_test_count.is_none() && self.dynamic_resistance_mean.is_none() && self.dynamic_resistance_min.is_none() && self.hammer_weight.is_none() && self.drop_height.is_none() && self.set_per_blow.is_none() && self.elastic_compression.is_none() && self.hammer_efficiency.is_none() && self.concrete_class.is_none() && self.variable_actions.is_empty() && self.test_profiles.is_empty() && self.shaft_mobilisation_settlement.is_none() && self.clear_shaft_mobilisation_settlement != Some(true)
    }
    fn retire_cold(self) {
        self.variable_actions.retire_cold();
        self.test_profiles.retire_cold();
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `piles` list (rows keyed by `id`).
    pub En1997PilesRows { removal: En1997PilesRemoved, insertion: En1997PilesInserted, relocation: En1997PilesMoved, modification: En1997PilesModified, row: semio_s_artifact_norm_en1997_model::Pile, patch: En1997PilesPatch, list: Vec<semio_s_artifact_norm_en1997_model::Pile>, key: String = by PileKey }
}
semio_s_plugin_norm_compliance::nested_patch! {
    /// 🩹️ Sparse patch of the `pile_groups` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
    En1997PileGroupsPatch for semio_s_artifact_norm_en1997_model::PileGroup {
        leaf pile_id: String,
        leaf rows: u32,
        leaf columns: u32,
        leaf spacing: f64,
        leaf cap_vertical: f64,
        leaf cap_moment_x: f64,
        leaf cap_moment_y: f64,
        leaf single_resistance: f64,
        leaf shaft_cohesion_sum: f64,
        leaf base_cohesion: f64,
        clearable block_bearing_factor: f64 = (clear_block_bearing_factor),
        clear clear_block_bearing_factor: bool = (block_bearing_factor)
    }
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
