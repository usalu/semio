//! 🧹️ Fem2d play app command — `remove-mesh-size`: removes one local mesh size control by id.

use super::set_mesh_settings::{refuse};
use semio_s_artifact_fem_2d_analysis::standards::v1::subsets::any::schema::mutations::delete_mesh_size::DeleteMeshSize;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️RemoveMeshSize
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "remove-mesh-size")]
pub struct RemoveMeshSize {
    pub id: String,
}

/// 🧹️ Drops the named size control and keeps every other meshing setting.
pub fn handle(payload: &RemoveMeshSize, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    doc.snapshot.mesh.as_ref().and_then(|mesh| mesh.sizes.iter().find(|size| size.id == payload.id)).ok_or_else(|| refuse("fem2d.mesh-size.missing", format!("the mesh size '{}' does not exist", payload.id), &[("id", payload.id.as_str())]))?;
    Ok(Emit::mutations(vec![Fem2dMutation::DeleteMeshSize(DeleteMeshSize { id: payload.id.clone() })]))
}
//#endregion 🔖️RemoveMeshSize

//#region 🧪️Tests
//#endregion 🧪️Tests
