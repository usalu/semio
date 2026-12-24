//! 🌉️ block3d → `s.stdio.semio@v1` `mesh`, `table`, `graph` and `kit`. The block world is Z-up and is
//! copied verbatim; nothing is rescaled. The document holds no solids, so there is no `brep` hop.

use semio_s_artifact_block_3d_model::{vortex_kinds_of, Block3dSnapshot};
use semio_s_plugin_block::BlockCamera3d;
use semio_s_plugin_block_hubs::{export_hop, loss, mesh, rows, BlockView, Outline, Port, PortKind, Spatial, GRAPH_DIALECT, KIT_DIALECT, MESH_DIALECT, OBJECT, TABLE_DIALECT};
use semio_framework::io_schema::IoOutcome;

/// 🔭️ The snapshot as the dimension-neutral block view.
pub fn view(from: &Block3dSnapshot) -> BlockView {
    BlockView {
        identity: from.object_kind.clone(),
        outline: Outline::default(),
        port_kinds: vortex_kinds_of(from).into_iter().map(|kind| PortKind { id: kind.id, name: kind.name, label: kind.label, color: kind.color, link_kind: kind.default_cable_kind }).collect(),
        ports: from.vortices.iter().map(|vortex| Port { id: vortex.id.clone(), kind: vortex.vortex_kind.clone(), label: vortex.label.clone(), planar: None, spatial: Some(Spatial { position: vortex.position, direction: vortex.direction, radius: vortex.radius }) }).collect(),
        compatibility: from.compatibility.clone(),
        attributes: from.attributes.clone(),
        authors: from.authors.clone(),
        representations: from.representations.clone(),
    }
}

fn with_camera<T>(from: &Block3dSnapshot, mut outcome: IoOutcome<T>) -> IoOutcome<T> {
    if from.camera3d != BlockCamera3d::default() {
        outcome.diagnostics.push(loss("io.block.dropped", "the world camera is view state the target has no place for"));
    }
    outcome
}

export_hop!(Block3dIntoMesh, Block3dSnapshot, MESH_DIALECT, |from| with_camera(from, mesh::mesh(&view(from), OBJECT)?));
export_hop!(Block3dIntoTable, Block3dSnapshot, TABLE_DIALECT, |from| with_camera(from, rows::table(&view(from), false, true)));
export_hop!(Block3dIntoGraph, Block3dSnapshot, GRAPH_DIALECT, |from| with_camera(from, rows::graph(&view(from), OBJECT)));
export_hop!(Block3dIntoKit, Block3dSnapshot, KIT_DIALECT, |from| with_camera(from, rows::kit(&view(from), OBJECT)));
