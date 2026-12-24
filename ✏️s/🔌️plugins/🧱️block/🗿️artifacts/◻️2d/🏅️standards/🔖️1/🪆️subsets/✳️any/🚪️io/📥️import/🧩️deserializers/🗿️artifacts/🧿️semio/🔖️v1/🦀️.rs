//! 🌉️ block2d ← `s.stdio.semio@v1` `drawing` and `kit`: the smallest node kind holding the content.

use semio_s_artifact_block_2d_model::{Block2dHandleKind, Block2dHandleTemplate, Block2dPresentation, Block2dSnapshot};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use semio_s_plugin_block_hubs::{drawing, import_hop, rows, BlockView, DRAWING_DIALECT, KIT_DIALECT, NODE};
use semio_framework::io_schema::IoOutcome;

/// 🧱️ A node kind holding exactly what the view holds.
pub fn snapshot(view: BlockView) -> Block2dSnapshot {
    let outline = view.outline;
    Block2dSnapshot {
        node_kind: view.identity,
        presentation: Block2dPresentation { shape: outline.shape, radius: outline.radius, width: outline.width, height: outline.height, color: outline.color, icon_kind: outline.icon_kind },
        handle_kinds: view.port_kinds.into_iter().map(|kind| Block2dHandleKind { id: kind.id, name: kind.name, label: kind.label, color: kind.color, default_wire_kind: kind.link_kind }).collect(),
        handles: view.ports.into_iter().filter_map(|port| port.planar.map(|planar| Block2dHandleTemplate { id: port.id, handle_kind: port.kind, angle: planar.angle, radius: planar.distance })).collect(),
        ..Block2dSnapshot::default()
    }
}

fn built(outcome: IoOutcome<BlockView>) -> IoOutcome<Block2dSnapshot> {
    IoOutcome { value: snapshot(outcome.value), diagnostics: outcome.diagnostics }
}

import_hop!(DrawingIntoBlock2d, Block2dSnapshot, DRAWING_DIALECT, |hub: SemioDrawingSnapshot| drawing::from_drawing(&hub).map(built));
import_hop!(KitIntoBlock2d, Block2dSnapshot, KIT_DIALECT, |hub: SemioKitSnapshot| rows::from_kit(&hub, NODE).map(built));
