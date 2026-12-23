//! 🩹️ Fem3d play app command — `patch-mesh-size`: one-field edit of a local mesh size (`size`, `radius`, `targetKind`, `targetId`, `x`, `y`, `z`).

use super::add_mesh_size::{point_value, resolve_target};
use super::set_mesh_settings::{admitted_size, refuse};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_artifact_fem_3d_analysis::standards::v1::subsets::any::schema::mutations::change_mesh_size::{ChangeMeshSize, Fem3dMeshSizePatch};
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️PatchMeshSize
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-mesh-size")]
pub struct PatchMeshSize {
    pub id: String,
    pub field: String,
    pub value: String,
}

fn number(field: &str, value: &str) -> Result<f64, Fault> {
    value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| refuse("fem3d.mesh-size.value", format!("'{value}' is not a number"), &[("field", field), ("value", value)]))
}

fn kind_and_target(target: &FemMeshTarget) -> (&'static str, Option<&str>, Option<[f64; 3]>) {
    match target {
        FemMeshTarget::Node { id } => ("node", Some(id), None),
        FemMeshTarget::Element { id } => ("element", Some(id), None),
        FemMeshTarget::Solid { id } => ("solid", Some(id), None),
        FemMeshTarget::Point { at } => ("point", None, Some(*at)),
    }
}

/// 🩹️ Edits one scalar or retargets one size control; the unchanged value emits nothing.
pub fn handle(payload: &PatchMeshSize, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let before = doc.snapshot.mesh.as_ref().and_then(|mesh| mesh.sizes.iter().find(|size| size.id == payload.id)).ok_or_else(|| refuse("fem3d.mesh-size.missing", format!("the mesh size '{}' does not exist", payload.id), &[("id", payload.id.as_str())]))?;
    let mut size = before.clone();
    let (kind, id, at) = kind_and_target(&size.target);
    let (mut kind, mut id, mut at) = (kind.to_string(), id.map(str::to_string), at);
    match payload.field.as_str() {
        "size" => size.size = number("size", &payload.value)?,
        "radius" => size.radius = if matches!(payload.value.trim(), "" | "none") { None } else { Some(number("radius", &payload.value)?) },
        "targetKind" => kind = payload.value.trim().to_string(),
        "targetId" => id = Some(payload.value.trim().to_string()),
        "x" => at = Some([number("x", &payload.value)?, at.map_or(0.0, |at| at[1]), at.map_or(0.0, |at| at[2])]),
        "y" => at = Some([at.map_or(0.0, |at| at[0]), number("y", &payload.value)?, at.map_or(0.0, |at| at[2])]),
        "z" => at = Some([at.map_or(0.0, |at| at[0]), at.map_or(0.0, |at| at[1]), number("z", &payload.value)?]),
        "nodeTarget" => {
            kind = "node".to_string();
            id = Some(payload.value.trim().to_string());
        }
        "elementTarget" => {
            kind = "element".to_string();
            id = Some(payload.value.trim().to_string());
        }
        "solidTarget" => {
            kind = "solid".to_string();
            id = Some(payload.value.trim().to_string());
        }
        "pointTarget" => {
            kind = "point".to_string();
            at = Some(point_value(&payload.value)?);
        }
        other => return Err(refuse("fem3d.mesh-size.field", format!("'{other}' is not a mesh size field"), &[("field", other)])),
    }
    if payload.field.ends_with("Target") || matches!(payload.field.as_str(), "targetKind" | "targetId" | "x" | "y" | "z") {
        *size.target = resolve_target(doc.snapshot, &kind, id.as_deref(), at.map(|at| at[0]), at.map(|at| at[1]), at.map(|at| at[2]))?;
    }
    if size == *before {
        return Ok(Emit::default());
    }
    let size = admitted_size(size)?;
    let patch = Fem3dMeshSizePatch {
        size: (size.size != before.size).then_some(size.size),
        radius: size.radius.filter(|_| size.radius != before.radius),
        clear_radius: size.radius.is_none() && before.radius.is_some(),
        target: (size.target != before.target).then(|| size.target.as_ref().clone()),
        ..Default::default()
    };
    Ok(Emit::mutations(vec![Fem3dMutation::ChangeMeshSize(ChangeMeshSize { id: size.id, patch })]))
}
//#endregion 🔖️PatchMeshSize

//#region 🧪️Tests
//#endregion 🧪️Tests
