//! 🔘️ Fem2d play app command — `add-point-load`: a force in N at a point inside a region, in a load case. The mesher gets the point as a node.

use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️AddPointLoad
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-point-load")]
pub struct AddPointLoad {
    pub region_id: String,
    pub x: f64,
    pub y: f64,
    pub fx: f64,
    pub fy: f64,
    pub case_id: Option<String>,
}

/// 🔘️ `true` when `(x, y)` lies inside the outline and outside every hole (even-odd rule); a point on a boundary counts as inside.
pub fn inside(region: &semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion, x: f64, y: f64) -> bool {
    let on_edge = |ring: &[[f64; 2]]| ring.iter().zip(ring.iter().cycle().skip(1)).any(|(a, b)| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        length > 0.0 && ((x - a[0]) * dy - (y - a[1]) * dx).abs() / length < 1e-9 && (x - a[0]) * dx + (y - a[1]) * dy >= -1e-9 * length && (x - a[0]) * dx + (y - a[1]) * dy <= length * length + 1e-9 * length
    });
    let crossings = |ring: &[[f64; 2]]| ring.iter().zip(ring.iter().cycle().skip(1)).filter(|(a, b)| (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])).count() % 2 == 1;
    if std::iter::once(&region.outline).chain(region.holes.iter()).any(|ring| on_edge(ring)) {
        return true;
    }
    crossings(&region.outline) && !region.holes.iter().any(|hole| crossings(hole))
}

/// 🔘️ Adds one point force; a point outside the region is refused.
pub fn handle(payload: &AddPointLoad, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let region = doc.snapshot.regions.iter().find(|region| region.id == payload.region_id);
    super::add_nodal_load::require(region.is_some(), "fem2d.reference.region-unknown", &payload.region_id)?;
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Point { id: load_id, region_id: payload.region_id.clone(), x: payload.x, y: payload.y, fx: payload.fx, fy: payload.fy };
    if let Some(reason) = load.violation() {
        return Err(refuse("fem2d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    if !inside(region.expect("checked above"), payload.x, payload.y) {
        return Err(refuse("fem2d.point-load.outside", format!("({}, {}) is outside region '{}'", payload.x, payload.y, payload.region_id), &[("region", payload.region_id.as_str()), ("x", payload.x.to_string().as_str()), ("y", payload.y.to_string().as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddPointLoad
