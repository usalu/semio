//! 🧱️ Fem2d play app command — `add-edge-support`: a support spread over every mesh node of a region boundary edge (`regionId`, `edge`) or of the straight segment between two document nodes (`startNodeId`, `endNodeId`), restraining `fixed` translations (tx, ty) and optionally carrying a distributed spring in N/m per m.

use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupportEdge;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️AddEdgeSupport
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-edge-support")]
pub struct AddEdgeSupport {
    pub region_id: Option<String>,
    pub edge: Option<u32>,
    pub start_node_id: Option<String>,
    pub end_node_id: Option<String>,
    pub fixed: Vec<FemDof>,
    pub spring_tx: Option<f64>,
    pub spring_ty: Option<f64>,
}

/// 🧱️ Adds one support on a line: a region edge when `regionId` is given, else the segment from `startNodeId` to `endNodeId`.
pub fn handle(payload: &AddEdgeSupport, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let spring = FemSupportSpring { tx: payload.spring_tx.unwrap_or_default(), ty: payload.spring_ty.unwrap_or_default(), rz: 0.0 };
    let (node_id, edge) = match payload.region_id.as_deref().filter(|id| !id.is_empty()) {
        Some(region_id) => {
            let region = doc.snapshot.regions.iter().find(|region| region.id == region_id);
            super::add_nodal_load::require(region.is_some(), "fem2d.reference.region-unknown", region_id)?;
            let count = super::add_edge_load::edge_count(region.expect("checked above"));
            let index = payload.edge.unwrap_or_default() as usize;
            if index >= count {
                return Err(refuse("fem2d.edge-load.edge-unknown", format!("region '{region_id}' has {count} edges, not edge {index}"), &[("region", region_id), ("edge", index.to_string().as_str()), ("count", count.to_string().as_str())]));
            }
            (String::new(), FemSupportEdge { region_id: region_id.to_string(), index, end_node_id: String::new() })
        }
        None => {
            let start = payload.start_node_id.clone().unwrap_or_default();
            let end = payload.end_node_id.clone().unwrap_or_default();
            super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == start), "fem2d.reference.node-unknown", &start)?;
            super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == end), "fem2d.reference.node-unknown", &end)?;
            (start, FemSupportEdge { region_id: String::new(), index: 0, end_node_id: end })
        }
    };
    let id = doc.operation()?.entity_id("sup", "supports")?;
    let support = FemSupport { id, node_id, fixed: payload.fixed.clone(), spring, edge };
    if let Some(reason) = support.violation() {
        return Err(refuse("fem2d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem2dMutation::CreateSupport(semio_s_artifact_fem_2d_boundary::standards::v1::subsets::any::schema::mutations::create_support::CreateSupport { support, index: None })]))
}
//#endregion 🔖️AddEdgeSupport
