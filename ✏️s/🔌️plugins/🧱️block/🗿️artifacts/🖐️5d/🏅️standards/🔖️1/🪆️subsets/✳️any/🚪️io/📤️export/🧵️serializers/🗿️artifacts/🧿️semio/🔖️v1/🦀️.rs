//! 🌉️ block5d → `s.stdio.semio@v1` `mesh`, `drawing`, `table`, `graph` and `kit`. The board projection
//! is the drawing plane (x right, y down, radians), the world projection is Z-up; both copied verbatim.

use semio_s_artifact_block_5d_model::{Block5dPart3d, Block5dSnapshot};
use semio_s_plugin_block::{BlockCamera2d, BlockCamera3d};
use semio_s_plugin_block_hubs::{drawing, export_hop, loss, mesh, rows, BlockView, Outline, Planar, Port, PortKind, Spatial, DRAWING_DIALECT, GRAPH_DIALECT, KIT_DIALECT, MESH_DIALECT, PART, TABLE_DIALECT};
use semio_framework::io_schema::IoOutcome;

/// 🔭️ The snapshot as the dimension-neutral block view.
pub fn view(from: &Block5dSnapshot) -> BlockView {
    let part = &from.part_2d;
    BlockView {
        identity: from.part_kind.clone(),
        outline: Outline { shape: part.shape.clone(), radius: part.radius, width: part.width, height: part.height, color: part.color.clone(), icon_kind: part.icon_kind.clone() },
        port_kinds: from.grip_kinds.iter().map(|kind| PortKind { id: kind.id.clone(), name: kind.name.clone(), label: kind.label.clone(), color: kind.color.clone(), link_kind: kind.default_rope_kind.clone() }).collect(),
        ports: from.grips.iter().map(|grip| Port { id: grip.id.clone(), kind: grip.grip_kind.clone(), label: None, planar: Some(Planar { angle: grip.angle, distance: grip.radius_2d }), spatial: Some(Spatial { position: grip.position, direction: grip.direction, radius: grip.radius_3d }) }).collect(),
        compatibility: from.compatibility.clone(),
        attributes: from.attributes.clone(),
        authors: from.authors.clone(),
        representations: from.representations.clone(),
    }
}

fn with_rest<T>(from: &Block5dSnapshot, mut outcome: IoOutcome<T>) -> IoOutcome<T> {
    if from.camera2d != BlockCamera2d::default() || from.camera3d != BlockCamera3d::default() {
        outcome.diagnostics.push(loss("io.block.dropped", "the cameras are view state the target has no place for"));
    }
    if from.part_3d != Block5dPart3d::default() {
        outcome.diagnostics.push(loss("io.block.dropped", "the target has no place for the part's default orientation and scale"));
    }
    outcome
}

export_hop!(Block5dIntoMesh, Block5dSnapshot, MESH_DIALECT, |from| with_rest(from, mesh::mesh(&view(from), PART)?));
export_hop!(Block5dIntoDrawing, Block5dSnapshot, DRAWING_DIALECT, |from| {
    let mut outcome = with_rest(from, drawing::drawing(&view(from)));
    if !from.grips.is_empty() || !from.representations.is_empty() {
        outcome.diagnostics.push(loss("io.block.dropped", "a drawing holds no 3D grip placement and no representation mesh"));
    }
    outcome
});
export_hop!(Block5dIntoTable, Block5dSnapshot, TABLE_DIALECT, |from| with_rest(from, rows::table(&view(from), true, true)));
export_hop!(Block5dIntoGraph, Block5dSnapshot, GRAPH_DIALECT, |from| with_rest(from, rows::graph(&view(from), PART)));
export_hop!(Block5dIntoKit, Block5dSnapshot, KIT_DIALECT, |from| with_rest(from, rows::kit(&view(from), PART)));
