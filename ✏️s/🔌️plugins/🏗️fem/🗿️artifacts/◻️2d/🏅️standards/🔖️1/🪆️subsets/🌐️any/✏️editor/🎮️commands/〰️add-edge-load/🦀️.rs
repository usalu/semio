//! 〰️ Fem2d play app command — `add-edge-load`: a traction in N/m, uniform or varying linearly from the first to the second vertex, on one boundary edge of a region, in a load case.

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

//#region 🔖️AddEdgeLoad
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-edge-load")]
pub struct AddEdgeLoad {
    pub region_id: String,
    pub edge: u32,
    pub fx0: f64,
    pub fy0: f64,
    pub fx1: Option<f64>,
    pub fy1: Option<f64>,
    pub case_id: Option<String>,
}

/// 〰️ The number of boundary edges of a region: the outline's, then every hole's.
pub fn edge_count(region: &semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion) -> usize {
    region.outline.len() + region.holes.iter().map(Vec::len).sum::<usize>()
}

/// 〰️ Adds one edge traction; an end traction left out repeats the start, so a single force pair is a uniform line load.
pub fn handle(payload: &AddEdgeLoad, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let region = doc.snapshot.regions.iter().find(|region| region.id == payload.region_id);
    super::add_nodal_load::require(region.is_some(), "fem2d.reference.region-unknown", &payload.region_id)?;
    let count = edge_count(region.expect("checked above"));
    if payload.edge as usize >= count {
        return Err(refuse("fem2d.edge-load.edge-unknown", format!("region '{}' has {count} edges, not edge {}", payload.region_id, payload.edge), &[("region", payload.region_id.as_str()), ("edge", payload.edge.to_string().as_str()), ("count", count.to_string().as_str())]));
    }
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Edge { id: load_id, region_id: payload.region_id.clone(), edge: payload.edge as usize, fx0: payload.fx0, fy0: payload.fy0, fx1: payload.fx1.unwrap_or(payload.fx0), fy1: payload.fy1.unwrap_or(payload.fy0) };
    if let Some(reason) = load.violation() {
        return Err(refuse("fem2d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddEdgeLoad
