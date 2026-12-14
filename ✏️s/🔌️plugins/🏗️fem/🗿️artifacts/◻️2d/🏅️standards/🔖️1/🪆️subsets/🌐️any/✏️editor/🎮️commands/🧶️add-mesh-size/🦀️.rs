//! 🧶️ Fem2d play app command — `add-mesh-size`: adds one local mesh size control at a node, along a member or boundary edge, over a region, or at a free point.

use super::set_mesh_settings::{admitted, refuse, replace_mesh};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{element_id, FemMeshSize, FemMeshTarget};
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

//#region 🔖️AddMeshSize
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-mesh-size")]
pub struct AddMeshSize {
    pub id: Option<String>,
    pub target_kind: String,
    pub target_id: Option<String>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub size: f64,
    pub radius: Option<f64>,
}

/// 🎯️ The target a payload names, checked against the document: a node, element or region must exist, a point needs both coordinates.
pub fn resolve_target(snapshot: &Fem2dSnapshot, kind: &str, id: Option<&str>, x: Option<f64>, y: Option<f64>) -> Result<FemMeshTarget, Fault> {
    let named = || id.filter(|id| !id.is_empty()).ok_or_else(|| refuse("fem2d.mesh-size.target-id", format!("a {kind} target needs a target id"), &[("kind", kind)]));
    let missing = |id: &str| refuse("fem2d.mesh-size.target-missing", format!("the {kind} '{id}' does not exist"), &[("kind", kind), ("id", id)]);
    match kind {
        "node" => { let id = named()?; snapshot.nodes.iter().any(|node| node.id == id).then(|| FemMeshTarget::Node { id: id.into() }).ok_or_else(|| missing(id)) }
        "element" => { let id = named()?; snapshot.elements.iter().any(|element| element_id(element) == id).then(|| FemMeshTarget::Element { id: id.into() }).ok_or_else(|| missing(id)) }
        "region" => { let id = named()?; snapshot.regions.iter().any(|region| region.id == id).then(|| FemMeshTarget::Region { id: id.into() }).ok_or_else(|| missing(id)) }
        "point" => match (x, y) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok(FemMeshTarget::Point { at: [x, y] }),
            _ => Err(refuse("fem2d.mesh-size.point", "a point target needs finite x and y".into(), &[])),
        },
        other => Err(refuse("fem2d.mesh-size.target-kind", format!("'{other}' is not a mesh size target"), &[("kind", other)])),
    }
}

/// 🧶️ Appends one size control; an id is generated when none is given and a repeated id is refused.
pub fn handle(payload: &AddMeshSize, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let target = resolve_target(doc.snapshot, &payload.target_kind, payload.target_id.as_deref(), payload.x, payload.y)?;
    let mut mesh = doc.snapshot.mesh.clone().unwrap_or_default();
    let id = match payload.id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => id.to_string(),
        None => (1..).map(|number| format!("ms{number}")).find(|candidate| mesh.sizes.iter().all(|size| &size.id != candidate)).unwrap_or_default(),
    };
    if mesh.sizes.iter().any(|size| size.id == id) {
        return Err(refuse("fem2d.mesh-size.duplicate", format!("the mesh size '{id}' already exists"), &[("id", id.as_str())]));
    }
    mesh.sizes.push(FemMeshSize { id, target: Box::new(target), size: payload.size, radius: payload.radius });
    Ok(replace_mesh(doc, admitted(mesh)?))
}
//#endregion 🔖️AddMeshSize

//#region 🧪️Tests
//#endregion 🧪️Tests
