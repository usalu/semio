//! 💡️ En1993 inference schema — the fourth schema family alongside snapshot/diff/mutations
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

use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use framework_schema::ArtifactSchema;

//#region 🔖️Inference
/// 💡️ Everything inferable from a en1993 snapshot. One field per named inference under
/// `💡️inferences/` (currently: `outline`, backed by the `🧾outline/` slug dir — this document's
/// own field/section structure, since a norm compliance record IS the document it describes).
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.norm-eurocode-structural.en1993.inference")]
pub struct En1993Inference {
    #[derived]
    pub outline: En1993Outline,
}

impl protocol::Inference<En1993Snapshot> for En1993Inference {
    fn infer(snapshot: &En1993Snapshot) -> Result<Self, semio_framework_value::ValueError> {
        Ok({
        Self { outline: En1993Outline::compute(snapshot) }
    
        })
    }
}

impl protocol::InferenceSpec<En1993Snapshot> for En1993Inference {
    fn inference_schema_id() -> &'static str {
        "s.norm-eurocode-structural.en1993.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "s.norm-eurocode-structural.en1993.inference.outline", reads: &["annex", "reliabilityClass", "materials", "sections", "members", "loadCases", "memberActions", "joints", "fatigueDetails", "fireExposures", "coldFormedMembers", "platedPanels", "siloShells", "tensionComponents", "bridgeFatigue", "towerLegs", "piles", "craneRunways", "storeys", "restraints", "builtUpMembers", "weldGroups", "parametricSections", "hollowJoints", "jointRows", "frameNodes", "frameBars", "placements", "fatigueStresses", "bucklingLengths", "formingGains", "fastenedJoints", "materialDuctility", "cases"] }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.norm-eurocode-structural.en1993.inference`'s facet leaves into the OS-wide inference catalog — call once at
/// plugin init, alongside `en1993_artifact_schema_descriptor`'s registration.
pub fn en1993_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.norm-eurocode-structural.en1993.inference",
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
/// 📋️ Full EN 1993 compliance-report conformance law — hierarchical steel structure.
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_artifact_norm_en1993_checks::check_full_steel_structure;

/// 📋️ `En1993Snapshot -> CheckReport` conformance law — the artifact's compliance evaluation.
pub fn evaluate(document: &En1993Snapshot) -> CheckReport {
    check_full_steel_structure(document)
}
//#endregion 🔖️ComplianceReport

//#region 🧪️ComplianceReportTests
#[cfg(test)]
#[path = "🧪️tests/🔬️compliance-report/🦀️.rs"]
mod compliance_report_tests;
//#endregion 🧪️ComplianceReportTests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::outline::En1993Outline;
//#endregion 🔁️Re-exports

//#region 🪢️Mounts
#[path = "🧾outline/🦀️.rs"]
pub mod outline;
//#endregion 🪢️Mounts

//#region 🛰️LiveEvaluation
semio_s_plugin_norm_compliance::live_report!(pub mod live(En1993Snapshot) = semio_s_artifact_norm_en1993_checks::En1993Units);
//#endregion 🛰️LiveEvaluation
