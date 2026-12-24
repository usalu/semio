//! 🌉️ block5d ← `s.stdio.semio@v1` `mesh`, `drawing` and `kit`: the smallest part kind holding the content.

use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate, Block5dPart2d, Block5dSnapshot};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_plugin_block_hubs::{drawing, import_hop, loss, mesh, rows, BlockView, DRAWING_DIALECT, KIT_DIALECT, MESH_DIALECT, PART};
use semio_framework::io_schema::IoOutcome;

/// 🧱️ A part kind holding exactly what the view holds; a grip without a world placement keeps zeros.
pub fn snapshot(view: BlockView) -> Block5dSnapshot {
    let outline = view.outline;
    Block5dSnapshot {
        part_kind: view.identity,
        part_2d: Block5dPart2d { shape: outline.shape, radius: outline.radius, width: outline.width, height: outline.height, color: outline.color, icon_kind: outline.icon_kind },
        representations: view.representations,
        grip_kinds: view.port_kinds.into_iter().map(|kind| Block5dGripKind { id: kind.id, name: kind.name, label: kind.label, color: kind.color, default_rope_kind: kind.link_kind }).collect(),
        grips: view
            .ports
            .into_iter()
            .map(|port| {
                let planar = port.planar.unwrap_or_default();
                let spatial = port.spatial.unwrap_or_default();
                Block5dGripTemplate { id: port.id, grip_kind: port.kind, angle: planar.angle, radius_2d: planar.distance, position: spatial.position, direction: spatial.direction, radius_3d: spatial.radius }
            })
            .collect(),
        ..Block5dSnapshot::default()
    }
}

fn built(outcome: IoOutcome<BlockView>) -> IoOutcome<Block5dSnapshot> {
    let mut diagnostics = outcome.diagnostics;
    if outcome.value.ports.iter().any(|port| port.spatial.is_none()) {
        diagnostics.push(loss("io.block.missing", "the source places no grip in 3D; their position, direction and 3D radius are zero"));
    }
    IoOutcome { value: snapshot(outcome.value), diagnostics }
}

import_hop!(MeshIntoBlock5d, Block5dSnapshot, MESH_DIALECT, |hub: SemioMeshSnapshot| mesh::from_mesh(&hub).map(built));
import_hop!(DrawingIntoBlock5d, Block5dSnapshot, DRAWING_DIALECT, |hub: SemioDrawingSnapshot| drawing::from_drawing(&hub).map(built));
import_hop!(KitIntoBlock5d, Block5dSnapshot, KIT_DIALECT, |hub: SemioKitSnapshot| rows::from_kit(&hub, PART).map(built));
