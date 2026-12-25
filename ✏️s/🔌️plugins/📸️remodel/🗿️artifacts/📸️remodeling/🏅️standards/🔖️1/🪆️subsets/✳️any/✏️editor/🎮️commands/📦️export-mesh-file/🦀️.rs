//! 📦️ Remodeling play app command — `export-mesh-file`: the current reconstructed mesh as a file in a chosen format,
//! unit, up axis and texture size; cloud files
//! take the reconstructed point cloud. The editor runs it as a resumable job; nothing about the choice is stored.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-mesh-file")]
pub struct ExportMeshFile {
    pub format: String,
    pub unit: String,
    pub up: String,
    pub texture: String,
}

/// 🧵️ Refuses the direct reducer route: the file is only written by the command's resumable job.
pub fn handle(_payload: &ExportMeshFile, _doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.mesh-file.job-required"), "a mesh file is written by its resumable export job"))
}
