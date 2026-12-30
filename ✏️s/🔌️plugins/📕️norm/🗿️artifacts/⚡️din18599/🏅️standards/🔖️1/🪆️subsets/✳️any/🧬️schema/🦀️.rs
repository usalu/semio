//! 🧬️ Din18599 artifact schema — every field of the artifact with its state class.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_din18599_model::{Adjacency, Attachment, AutomationClass, BuildingCategory, CalculationMethod, ConstructionState, CoolingSystem, DhwSystem, Din18599ClimateChild, EnvelopeElement, HeatingSystem, LightingSystem, MonthlyClimate, Renewables, ThermalZone, UsageProfile, UseClass, VentilationSystem, ThermalBridgeCorrectionEvidence, AirTreatmentEvidence};
use framework_schema::ArtifactSchema;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

//#region 🔖️Artifact
/// 🧬️ Full Din18599 artifact state across the artifact and presence lanes.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.norm-energy.din18599")]
pub struct Din18599Artifact {
    #[state(artifact)]
    pub building_category: BuildingCategory,
    #[state(artifact)]
    pub attachment: Attachment,
    #[state(artifact)]
    pub use_class: UseClass,
    #[state(artifact)]
    pub method: CalculationMethod,
    #[state(artifact)]
    pub net_floor_area_m2: f64,
    #[state(artifact)]
    pub heated_volume_m3: f64,
    #[state(artifact)]
    pub geg_qp_factor: f64,
    #[state(artifact)]
    pub delta_u_wb_w_m2k: f64,
    #[state(artifact)]
    pub automation_class: AutomationClass,
    #[state(artifact)]
    pub construction_state: ConstructionState,
    #[state(artifact)]
    pub zones: Vec<ThermalZone>,
    #[state(artifact)]
    pub elements: Vec<EnvelopeElement>,
    #[state(artifact)]
    pub heating: HeatingSystem,
    #[state(artifact)]
    pub dhw: DhwSystem,
    #[state(artifact)]
    pub ventilation: VentilationSystem,
    #[state(artifact)]
    pub cooling: CoolingSystem,
    #[state(artifact)]
    pub lighting: LightingSystem,
    #[state(artifact)]
    pub renewables: Renewables,
    #[state(artifact)]
    pub climate: MonthlyClimate,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[cfg_attr(any(test, feature = "test-support"), serde(with = "semio_s_plugin_norm_compliance::child_identity_oracle"))]
    pub climate_table: Din18599ClimateChild,
    #[state(artifact)]
    pub thermal_bridge_correction: Option<ThermalBridgeCorrectionEvidence>,
    #[state(artifact)]
    pub air_treatment_evidence: Option<AirTreatmentEvidence>,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<Vec<semio_s_artifact_norm_din18599_model::StatedZero>>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Din18599Artifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> Din18599Snapshot {
        Din18599Snapshot {
            building_category: self.building_category,
            attachment: self.attachment,
            use_class: self.use_class,
            method: self.method,
            net_floor_area_m2: self.net_floor_area_m2,
            heated_volume_m3: self.heated_volume_m3,
            geg_qp_factor: self.geg_qp_factor,
            delta_u_wb_w_m2k: self.delta_u_wb_w_m2k,
            thermal_bridge_correction: self.thermal_bridge_correction.clone(),
            air_treatment_evidence: self.air_treatment_evidence.clone(),
            automation_class: self.automation_class,
            construction_state: self.construction_state,
            zones: self.zones.clone(),
            elements: self.elements.clone(),
            heating: self.heating.clone(),
            dhw: self.dhw.clone(),
            ventilation: self.ventilation.clone(),
            cooling: self.cooling.clone(),
            lighting: self.lighting.clone(),
            renewables: self.renewables.clone(),
            climate: self.climate.clone(),
            climate_table: self.climate_table.clone(),
            stated_zeros: self.stated_zeros.clone(),
        }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: Din18599Snapshot) -> Self {
        Self {
            building_category: snapshot.building_category,
            attachment: snapshot.attachment,
            use_class: snapshot.use_class,
            method: snapshot.method,
            net_floor_area_m2: snapshot.net_floor_area_m2,
            heated_volume_m3: snapshot.heated_volume_m3,
            geg_qp_factor: snapshot.geg_qp_factor,
            delta_u_wb_w_m2k: snapshot.delta_u_wb_w_m2k,
            thermal_bridge_correction: snapshot.thermal_bridge_correction,
            air_treatment_evidence: snapshot.air_treatment_evidence,
            automation_class: snapshot.automation_class,
            construction_state: snapshot.construction_state,
            zones: snapshot.zones,
            elements: snapshot.elements,
            heating: snapshot.heating,
            dhw: snapshot.dhw,
            ventilation: snapshot.ventilation,
            cooling: snapshot.cooling,
            lighting: snapshot.lighting,
            renewables: snapshot.renewables,
            climate: snapshot.climate,
            climate_table: snapshot.climate_table,
            stated_zeros: snapshot.stated_zeros,
        }
    }

}
//#endregion 🔖️Conversions

//#region 🔖️Descriptor
/// 🧬️ Descriptor for `s.norm-energy.din18599` — twenty handcrafted schema leaves.
pub fn din18599_artifact_schema_descriptor() -> semio_framework_schema_registry::ArtifactSchemaDescriptor {
    semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.norm-energy.din18599",
        artifact: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
        snapshot: semio_s_artifact_norm_din18599_model::SNAPSHOT_LEAVES,
        diff: semio_s_artifact_norm_din18599_diff::DIFF_LEAVES,
        mutations: semio_s_artifact_norm_din18599_mutations::MUTATION_LEAVES,
    }
}
//#endregion 🔖️Descriptor

//#region 🪢️Mounts
#[path = "."]
pub mod checks {
    #[cfg(test)]
    #[path = "🧪️tests/🔬️oracle/🦀️.rs"]
    mod oracle_tests;
}
//#endregion 🪢️Mounts
