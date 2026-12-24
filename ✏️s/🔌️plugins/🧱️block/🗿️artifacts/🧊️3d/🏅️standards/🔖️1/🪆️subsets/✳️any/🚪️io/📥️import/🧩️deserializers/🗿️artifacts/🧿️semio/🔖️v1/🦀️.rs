//! 🌉️ block3d ← `s.stdio.semio@v1` `mesh` and `kit`: the smallest object kind holding the content.

use semio_s_artifact_block_3d_model::{set_vortex_kinds, Block3dSnapshot, Block3dVortexKind, Block3dVortexTemplate};
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_plugin_block_hubs::{import_hop, mesh, rows, BlockView, KIT_DIALECT, MESH_DIALECT, OBJECT};
use semio_framework::io_schema::IoOutcome;

/// 🧱️ An object kind holding exactly what the view holds.
pub fn snapshot(view: BlockView) -> Block3dSnapshot {
    let mut snapshot = Block3dSnapshot {
        object_kind: view.identity,
        representations: view.representations,
        vortices: view.ports.into_iter().filter_map(|port| port.spatial.map(|spatial| Block3dVortexTemplate { id: port.id, vortex_kind: port.kind, position: spatial.position, direction: spatial.direction, radius: spatial.radius, label: port.label })).collect(),
        ..Block3dSnapshot::default()
    };
    let kinds: Vec<Block3dVortexKind> = view.port_kinds.into_iter().map(|kind| Block3dVortexKind { id: kind.id, name: kind.name, label: kind.label, color: kind.color, default_cable_kind: kind.link_kind }).collect();
    set_vortex_kinds(&mut snapshot, &kinds);
    snapshot
}

fn built(outcome: IoOutcome<BlockView>) -> IoOutcome<Block3dSnapshot> {
    IoOutcome { value: snapshot(outcome.value), diagnostics: outcome.diagnostics }
}

import_hop!(MeshIntoBlock3d, Block3dSnapshot, MESH_DIALECT, |hub: SemioMeshSnapshot| mesh::from_mesh(&hub).map(built));
import_hop!(KitIntoBlock3d, Block3dSnapshot, KIT_DIALECT, |hub: SemioKitSnapshot| rows::from_kit(&hub, OBJECT).map(built));
