//! 🌉️ block2d → `s.stdio.semio@v1` `drawing`, `table`, `graph` and `kit`. The board plane is the drawing
//! plane (x right, y down, angles in radians); nothing is rescaled.

use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_plugin_block::BlockCamera2d;
use semio_s_plugin_block_hubs::{drawing, export_hop, loss, rows, BlockView, Outline, Planar, Port, PortKind, DRAWING_DIALECT, GRAPH_DIALECT, KIT_DIALECT, NODE, TABLE_DIALECT};
use semio_framework::io_schema::IoOutcome;

/// 🔭️ The snapshot as the dimension-neutral block view.
pub fn view(from: &Block2dSnapshot) -> BlockView {
    let presentation = &from.presentation;
    BlockView {
        identity: from.node_kind.clone(),
        outline: Outline { shape: presentation.shape.clone(), radius: presentation.radius, width: presentation.width, height: presentation.height, color: presentation.color.clone(), icon_kind: presentation.icon_kind.clone() },
        port_kinds: from.handle_kinds.iter().map(|kind| PortKind { id: kind.id.clone(), name: kind.name.clone(), label: kind.label.clone(), color: kind.color.clone(), link_kind: kind.default_wire_kind.clone() }).collect(),
        ports: from.handles.iter().map(|handle| Port { id: handle.id.clone(), kind: handle.handle_kind.clone(), label: None, planar: Some(Planar { angle: handle.angle, distance: handle.radius }), spatial: None }).collect(),
        compatibility: from.compatibility.clone(),
        attributes: from.attributes.clone(),
        authors: from.authors.clone(),
        representations: Vec::new(),
    }
}

fn with_camera<T>(from: &Block2dSnapshot, mut outcome: IoOutcome<T>) -> IoOutcome<T> {
    if from.camera2d != BlockCamera2d::default() {
        outcome.diagnostics.push(loss("io.block.dropped", "the board camera is view state the target has no place for"));
    }
    outcome
}

export_hop!(Block2dIntoDrawing, Block2dSnapshot, DRAWING_DIALECT, |from| with_camera(from, drawing::drawing(&view(from))));
export_hop!(Block2dIntoTable, Block2dSnapshot, TABLE_DIALECT, |from| with_camera(from, rows::table(&view(from), true, false)));
export_hop!(Block2dIntoGraph, Block2dSnapshot, GRAPH_DIALECT, |from| with_camera(from, rows::graph(&view(from), NODE)));
export_hop!(Block2dIntoKit, Block2dSnapshot, KIT_DIALECT, |from| with_camera(from, rows::kit(&view(from), NODE)));
