//! 💡️ Din18599 inference schema — the fourth schema family alongside snapshot/diff/mutations
//! (ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING). Directory
//! shape mirrors `🧬️mutations/`: this file is the family-root assembly (never mod's/includes the
//! slug dirs directly — `🦀️.rs` is the sole mounting mechanism, same as mutations); each named
//! inference gets its own `<emoji><slug>/` child (currently: `🧾outline/`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use framework_schema::ArtifactSchema;

//#region 🔖️Inference
/// 💡️ Everything inferable from a din18599 snapshot. One field per named inference under
/// `💡️inferences/` (currently: `outline`, backed by the `🧾outline/` slug dir — this document's
/// own field/section structure, since a norm compliance record IS the document it describes).
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.norm-energy.din18599.inference")]
pub struct Din18599Inference {
    #[derived]
    pub outline: Din18599Outline,
}

impl protocol::Inference<Din18599Snapshot> for Din18599Inference {
    fn infer(snapshot: &Din18599Snapshot) -> Result<Self, semio_framework_value::ValueError> {
        Ok({
        Self { outline: Din18599Outline::compute(snapshot) }
    
        })
    }
}

impl Default for Din18599Inference {
    fn default() -> Self {
        let snapshot = &Din18599Snapshot::default();

        Self { outline: Din18599Outline::compute(snapshot) }
    }
}

impl protocol::InferenceSpec<Din18599Snapshot> for Din18599Inference {
    fn inference_schema_id() -> &'static str {
        "s.norm-energy.din18599.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec {
            id: "s.norm-energy.din18599.inference.outline",
            reads: &[
                "buildingCategory",
                "attachment",
                "useClass",
                "method",
                "netFloorAreaM2",
                "heatedVolumeM3",
                "gegQpFactor",
                "deltaUWbWM2k",
                "thermalBridgeCorrection",
                "airTreatmentEvidence",
                "automationClass",
                "constructionState",
                "zones",
                "elements",
                "heating",
                "dhw",
                "ventilation",
                "cooling",
                "lighting",
                "renewables",
                "climate",
                "climateTable",
                "statedZeros",
            ],
        }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.norm-energy.din18599.inference`'s facet leaves into the OS-wide inference catalog — call once at
/// plugin init, alongside `din18599_artifact_schema_descriptor`'s registration.
pub fn din18599_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.norm-energy.din18599.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}
//#endregion 🔖️Descriptor

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔖️ComplianceReport
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_artifact_norm_din18599_checks::evaluate_document;
pub use semio_s_artifact_norm_din18599_checks::{evaluate_scoped, CARRIER_CHOICES, USAGE_PROFILE_CHOICES};
use semio_s_plugin_norm_compliance::incremental_evaluation::owned;

/// 📋️ Full annual balancing / GEG evaluation per DIN V 18599.
pub fn balance_annual(inputs: &Din18599Snapshot) -> CheckReport {
    evaluate(inputs)
}

/// 🧮️ `Din18599Snapshot -> CheckReport` conformance law — building energy / GEG evaluation, every check filed under its owning zone or element exactly as the fold of [`Din18599Units`] does.
pub fn evaluate(document: &Din18599Snapshot) -> CheckReport {
    owned::<Din18599Units>(document, evaluate_document(document))
}
//#endregion 🔖️ComplianceReport

//#region 🧪️ComplianceReportTests
#[cfg(test)]
#[path = "🧪️tests/🔬️compliance-report/🦀️.rs"]
mod compliance_report_tests;
//#endregion 🧪️ComplianceReportTests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::outline::Din18599Outline;
//#endregion 🔁️Re-exports

//#region 🪢️Mounts
#[path = "🧾outline/🦀️.rs"]
pub mod outline;
#[path = "🧮️units/🦀️.rs"]
pub mod units;
pub use units::Din18599Units;
//#endregion 🪢️Mounts

//#region 🛰️LiveEvaluation
semio_s_plugin_norm_compliance::live_report!(pub mod live(Din18599Snapshot) = Din18599Units);
//#endregion 🛰️LiveEvaluation
