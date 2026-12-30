//! 📤️ Export the whole ISO 16757 catalogue as an IFC4 type library.
use crate::export_faults::ExportFault;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;

/// 🎯️ The catalogue of the authoritative snapshot; there is nothing to choose.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-ifc-catalogue")]
#[value(rename_all = "camelCase")]
pub struct ExportIfcCatalogue {}

/// 🧭️ Only the retained job writes the file; a direct call is refused.
pub fn handle(_: &ExportIfcCatalogue, _: &ArtifactView<'_, Iso16757Snapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> {
    Err(ExportFault::CatalogueJob.into())
}
