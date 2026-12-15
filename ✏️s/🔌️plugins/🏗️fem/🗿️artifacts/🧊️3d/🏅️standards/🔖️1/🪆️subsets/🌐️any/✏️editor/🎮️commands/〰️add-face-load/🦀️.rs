//! 〰️ Fem3d play app command — `add-face-load`: a uniform traction in Pa (global axes) on one face of a solid — `0` the base, `1` the top, `2 + i` the side wall over footprint edge `i` — in a load case.

use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️AddFaceLoad
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "add-face-load")]
pub struct AddFaceLoad {
    pub solid_id: String,
    pub face: u32,
    pub fx: f64,
    pub fy: f64,
    pub fz: f64,
    pub case_id: Option<String>,
}

/// 〰️ The number of faces of a solid: base, top and one side wall per footprint edge of the outline and of every hole.
pub fn face_count(solid: &semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid) -> usize {
    2 + solid.outline.len() + solid.holes.iter().map(Vec::len).sum::<usize>()
}

/// 〰️ Adds one face traction; a face the solid does not have is refused.
pub fn handle(payload: &AddFaceLoad, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let solid = doc.snapshot.solids.iter().find(|solid| solid.id == payload.solid_id);
    super::add_nodal_load::require(solid.is_some(), "fem3d.reference.solid-unknown", &payload.solid_id)?;
    let count = face_count(solid.expect("checked above"));
    if payload.face as usize >= count {
        return Err(refuse("fem3d.face-load.face-unknown", format!("solid '{}' has {count} faces, not face {}", payload.solid_id, payload.face), &[("solid", payload.solid_id.as_str()), ("face", payload.face.to_string().as_str()), ("count", count.to_string().as_str())]));
    }
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Face { id: load_id, solid_id: payload.solid_id.clone(), face: payload.face as usize, fx: payload.fx, fy: payload.fy, fz: payload.fz };
    if let Some(reason) = load.violation() {
        return Err(refuse("fem3d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddFaceLoad
