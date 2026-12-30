//! 🧬️ Din4108 diff schema — sparse scalar fields plus keyed row deltas for every list the document owns.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;
use protocol::{ColdDiffAlgebra, DiffAlgebra, MutationDiff};

use semio_s_artifact_norm_din4108_model::Din4108Snapshot;

//#region 🔖️Rows
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ZoneWindow`.
    pub Din4108WindowPatch of semio_s_artifact_norm_din4108_model::ZoneWindow { set { orientation: String, inclination_deg: f64, area_m2: f64, g_value: f64, shading_fc: f64 } }
}

/// 🔑️ Key extractor of the foreign `ZoneWindow` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din4108WindowDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din4108_model::ZoneWindow> for Din4108WindowDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din4108_model::ZoneWindow) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `ZoneWindow` list.
    pub Din4108WindowDelta { removal: Din4108WindowRemoval, insertion: Din4108WindowInsertion, relocation: Din4108WindowRelocation, modification: Din4108WindowModification, row: semio_s_artifact_norm_din4108_model::ZoneWindow, patch: Din4108WindowPatch, list: Vec<semio_s_artifact_norm_din4108_model::ZoneWindow>, key: String = by Din4108WindowDeltaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `LayerDocument`.
    pub Din4108LayerPatch of semio_s_artifact_norm_din4108_model::LayerDocument { set { material_id: String, thickness_m: f64, lambda: f64, mu: f64, density: f64, application_type: String, compressive_class: String, water_class: String, tensile_class: String, acoustic_class: String, segments: Vec<semio_s_artifact_norm_din4108_model::LayerSegment> } }
}

/// 🔑️ Key extractor of the foreign `LayerDocument` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din4108LayerDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din4108_model::LayerDocument> for Din4108LayerDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din4108_model::LayerDocument) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `LayerDocument` list.
    pub Din4108LayerDelta { removal: Din4108LayerRemoval, insertion: Din4108LayerInsertion, relocation: Din4108LayerRelocation, modification: Din4108LayerModification, row: semio_s_artifact_norm_din4108_model::LayerDocument, patch: Din4108LayerPatch, list: Vec<semio_s_artifact_norm_din4108_model::LayerDocument>, key: String = by Din4108LayerDeltaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ThermalZone`.
    pub Din4108ZonePatch of semio_s_artifact_norm_din4108_model::ThermalZone { set { floor_area_m2: f64, heaviness: String, night_ventilation: String } nest { windows: Din4108WindowDelta } }
}

/// 🔑️ Key extractor of the foreign `ThermalZone` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din4108ZoneDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din4108_model::ThermalZone> for Din4108ZoneDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din4108_model::ThermalZone) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `ThermalZone` list.
    pub Din4108ZoneDelta { removal: Din4108ZoneRemoval, insertion: Din4108ZoneInsertion, relocation: Din4108ZoneRelocation, modification: Din4108ZoneModification, row: semio_s_artifact_norm_din4108_model::ThermalZone, patch: Din4108ZonePatch, list: Vec<semio_s_artifact_norm_din4108_model::ThermalZone>, key: String = by Din4108ZoneDeltaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `EnvelopeElement`.
    pub Din4108ElementPatch of semio_s_artifact_norm_din4108_model::EnvelopeElement { set { kind: String, zone_id: String, orientation_deg: f64, inclination_deg: f64, adjacent: String, area_m2: f64, delta_u_g: f64, delta_u_f: f64, delta_u_r: f64 } nest { layers: Din4108LayerDelta } }
}

/// 🔑️ Key extractor of the foreign `EnvelopeElement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din4108ElementDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din4108_model::EnvelopeElement> for Din4108ElementDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din4108_model::EnvelopeElement) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `EnvelopeElement` list.
    pub Din4108ElementDelta { removal: Din4108ElementRemoval, insertion: Din4108ElementInsertion, relocation: Din4108ElementRelocation, modification: Din4108ElementModification, row: semio_s_artifact_norm_din4108_model::EnvelopeElement, patch: Din4108ElementPatch, list: Vec<semio_s_artifact_norm_din4108_model::EnvelopeElement>, key: String = by Din4108ElementDeltaKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ThermalBridge`.
    pub Din4108ThermalBridgePatch of semio_s_artifact_norm_din4108_model::ThermalBridge { set { psi: f64, length_m: f64, bb2_type: String } }
}

/// 🔑️ Key extractor of the foreign `ThermalBridge` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din4108ThermalBridgeDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din4108_model::ThermalBridge> for Din4108ThermalBridgeDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din4108_model::ThermalBridge) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `ThermalBridge` list.
    pub Din4108ThermalBridgeDelta { removal: Din4108ThermalBridgeRemoval, insertion: Din4108ThermalBridgeInsertion, relocation: Din4108ThermalBridgeRelocation, modification: Din4108ThermalBridgeModification, row: semio_s_artifact_norm_din4108_model::ThermalBridge, patch: Din4108ThermalBridgePatch, list: Vec<semio_s_artifact_norm_din4108_model::ThermalBridge>, key: String = by Din4108ThermalBridgeDeltaKey }
}
//#endregion 🔖️Rows

//#region 🔖️Diff
/// 🔺️ Sparse delta for the Din4108 artifact: the scalar fields a mutation sets and the keyed row deltas of its lists.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.norm-energy.din4108")]
pub struct Din4108Diff {
    #[state(artifact)]
    pub climate_zone: Option<semio_s_plugin_norm_compliance::ClimateZoneDe>,
    #[state(artifact)]
    pub usage: Option<String>,
    #[state(artifact)]
    pub t_int_c: Option<f64>,
    #[state(artifact)]
    pub rh_int: Option<f64>,
    #[state(artifact)]
    pub has_mechanical_ventilation: Option<bool>,
    #[state(artifact)]
    pub airtightness_n50: Option<f64>,
    #[state(artifact)]
    pub bb2_details_conform: Option<bool>,
    #[state(artifact)]
    pub zones: Din4108ZoneDelta,
    #[state(artifact)]
    pub elements: Din4108ElementDelta,
    #[state(artifact)]
    pub thermal_bridges: Din4108ThermalBridgeDelta,
    #[state(artifact)]
    pub cases: semio_s_plugin_norm_compliance::design_case::CaseRowDelta,
}
//#endregion 🔖️Diff

impl MutationDiff<Din4108Snapshot> for Din4108Diff {}

impl protocol::ColdMutationDiff<Din4108Snapshot> for Din4108Diff {
    fn absorb(&mut self, other: Self) {
        if other.climate_zone.is_some() {
            self.climate_zone = other.climate_zone;
        }
        if other.usage.is_some() {
            self.usage = other.usage;
        }
        if other.t_int_c.is_some() {
            self.t_int_c = other.t_int_c;
        }
        if other.rh_int.is_some() {
            self.rh_int = other.rh_int;
        }
        if other.has_mechanical_ventilation.is_some() {
            self.has_mechanical_ventilation = other.has_mechanical_ventilation;
        }
        if other.airtightness_n50.is_some() {
            self.airtightness_n50 = other.airtightness_n50;
        }
        if other.bb2_details_conform.is_some() {
            self.bb2_details_conform = other.bb2_details_conform;
        }
        self.zones.absorb(other.zones);
        self.elements.absorb(other.elements);
        self.thermal_bridges.absorb(other.thermal_bridges);
        self.cases.absorb(other.cases);
    }

    fn apply(&self, unpublished: &mut Din4108Snapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = self.climate_zone {
            next.climate_zone = value;
        }
        if let Some(value) = &self.usage {
            next.usage = value.clone();
        }
        if let Some(value) = self.t_int_c {
            next.t_int_c = value;
        }
        if let Some(value) = self.rh_int {
            next.rh_int = value;
        }
        if let Some(value) = self.has_mechanical_ventilation {
            next.has_mechanical_ventilation = value;
        }
        if let Some(value) = self.airtightness_n50 {
            next.airtightness_n50 = value;
        }
        if let Some(value) = self.bb2_details_conform {
            next.bb2_details_conform = value;
        }
        next.zones = self.zones.commit_onto(&base.zones, capability).map_err(|error| error.under(["zones"]))?;
        next.elements = self.elements.commit_onto(&base.elements, capability).map_err(|error| error.under(["elements"]))?;
        next.thermal_bridges = self.thermal_bridges.commit_onto(&base.thermal_bridges, capability).map_err(|error| error.under(["thermalBridges"]))?;
        next.cases = self.cases.commit_onto(&base.cases, capability).map_err(|error| error.under(["cases"]))?;
        *unpublished = next;
        Ok(())
    }
}

impl DiffAlgebra<Din4108Snapshot> for Din4108Diff {
    fn is_empty(&self) -> bool {
        self.climate_zone.is_none()
            && self.usage.is_none()
            && self.t_int_c.is_none()
            && self.rh_int.is_none()
            && self.has_mechanical_ventilation.is_none()
            && self.airtightness_n50.is_none()
            && self.bb2_details_conform.is_none()
            && self.zones.is_empty()
            && self.elements.is_empty()
            && self.thermal_bridges.is_empty()
            && self.cases.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Din4108Snapshot> for Din4108Diff {
    fn inverse(&self, base: &Din4108Snapshot) -> Self {
        Self {
            climate_zone: self.climate_zone.map(|_| base.climate_zone),
            usage: self.usage.as_ref().map(|_| base.usage.clone()),
            t_int_c: self.t_int_c.map(|_| base.t_int_c),
            rh_int: self.rh_int.map(|_| base.rh_int),
            has_mechanical_ventilation: self.has_mechanical_ventilation.map(|_| base.has_mechanical_ventilation),
            airtightness_n50: self.airtightness_n50.map(|_| base.airtightness_n50),
            bb2_details_conform: self.bb2_details_conform.map(|_| base.bb2_details_conform),
            zones: self.zones.inverse(&base.zones),
            elements: self.elements.inverse(&base.elements),
            thermal_bridges: self.thermal_bridges.inverse(&base.thermal_bridges),
            cases: self.cases.inverse(&base.cases),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `diff` schema facet.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
