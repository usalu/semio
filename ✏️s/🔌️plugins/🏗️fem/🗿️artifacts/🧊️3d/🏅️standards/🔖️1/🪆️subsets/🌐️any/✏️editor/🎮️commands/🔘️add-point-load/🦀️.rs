//! 🔘️ Fem3d play app command — `add-point-load`: a force in N at a global point inside a solid, in a load case; the point becomes a mesh node of the solid footprint.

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

//#region 🔖️AddPointLoad
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "add-point-load")]
pub struct AddPointLoad {
    pub solid_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub fx: f64,
    pub fy: f64,
    pub fz: f64,
    pub case_id: Option<String>,
}

/// 🔘️ `true` when the world point lies in the extrusion range of `solid` and its footprint position inside the outline and outside every hole (even-odd rule); a point on a boundary counts as inside.
pub fn inside(solid: &semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid, point: [f64; 3]) -> bool {
    let ([x, y], offset) = solid.axis.from_world(point);
    if offset < solid.base_z - 1e-9 || offset > solid.base_z + solid.height + 1e-9 {
        return false;
    }
    let on_edge = |ring: &[[f64; 2]]| ring.iter().zip(ring.iter().cycle().skip(1)).any(|(a, b)| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        length > 0.0 && ((x - a[0]) * dy - (y - a[1]) * dx).abs() / length < 1e-9 && (x - a[0]) * dx + (y - a[1]) * dy >= -1e-9 * length && (x - a[0]) * dx + (y - a[1]) * dy <= length * length + 1e-9 * length
    });
    let crossings = |ring: &[[f64; 2]]| ring.iter().zip(ring.iter().cycle().skip(1)).filter(|(a, b)| (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])).count() % 2 == 1;
    if std::iter::once(&solid.outline).chain(solid.holes.iter()).any(|ring| on_edge(ring)) {
        return true;
    }
    crossings(&solid.outline) && !solid.holes.iter().any(|hole| crossings(hole))
}

/// 🔘️ Adds one point force; a point outside the solid is refused.
pub fn handle(payload: &AddPointLoad, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let solid = doc.snapshot.solids.iter().find(|solid| solid.id == payload.solid_id);
    super::add_nodal_load::require(solid.is_some(), "fem3d.reference.solid-unknown", &payload.solid_id)?;
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Point { id: load_id, solid_id: payload.solid_id.clone(), x: payload.x, y: payload.y, z: payload.z, fx: payload.fx, fy: payload.fy, fz: payload.fz };
    if let Some(reason) = load.violation() {
        return Err(refuse("fem3d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    if !inside(solid.expect("checked above"), [payload.x, payload.y, payload.z]) {
        return Err(refuse("fem3d.point-load.outside", format!("({}, {}, {}) is outside solid '{}'", payload.x, payload.y, payload.z, payload.solid_id), &[("solid", payload.solid_id.as_str()), ("x", payload.x.to_string().as_str()), ("y", payload.y.to_string().as_str()), ("z", payload.z.to_string().as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddPointLoad
