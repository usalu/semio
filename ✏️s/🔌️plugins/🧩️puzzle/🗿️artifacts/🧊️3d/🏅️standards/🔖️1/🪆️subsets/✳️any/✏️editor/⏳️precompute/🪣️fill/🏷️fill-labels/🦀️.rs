//! 🏷️ Fill labels: the incremental next-label allocation and the typed object conversions a fill placement needs, neither of which detours through a value tree.

use super::*;
use semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dLabelIndex;
use semio_s_artifact_puzzle_3d_model::Puzzle3dScale;
use semio_s_artifact_puzzle_3d_model::Puzzle3dVortex;

/// 🧬️ The document object an engine scene object places as — unlabeled, visible and unlocked; `None` when its scale is neither a number nor an `[x, y, z]` array.
pub fn fill_document_object(object: &EngineSceneObject) -> Option<semio_s_artifact_puzzle_3d_model::Puzzle3dObject> {
    let scale = match object.scale.as_ref() {
        Some(value) => Some(<Puzzle3dScale as semio_framework_value::FromValue>::from_value(value.clone()).ok()?),
        None => None,
    };
    Some(semio_s_artifact_puzzle_3d_model::Puzzle3dObject { representation_id: object.representation_id.clone(),
        id: object.id.clone(),
        label: None,
        object_kind: object.object_kind.clone(),
        anchor: object.anchor,
        origin: object.origin,
        orientation: object.orientation,
        scale,
        mesh_url: object.mesh_url.clone(),
        vortices: object.vortices.iter().map(|vortex| Puzzle3dVortex { id: vortex.id.clone(), vortex_kind: vortex.vortex_kind.clone(), label: None, position: vortex.position, direction: vortex.direction, radius: None, hidden: false, locked: false }).collect(),
        hidden: false,
        locked: false,
    })
}

/// 🧬️ The engine scene object a document object collides as: label, flags and vortex radii are not part of it.
pub fn fill_engine_object(object: &semio_s_artifact_puzzle_3d_model::Puzzle3dObject) -> EngineSceneObject {
    EngineSceneObject {
        id: object.id.clone(),
        object_kind: object.object_kind.clone(),
        anchor: object.anchor,
        mesh_url: object.mesh_url.clone(),
        origin: object.origin,
        orientation: object.orientation,
        scale: object.scale.as_ref().map(semio_framework_value::ToValue::to_value),
        vortices: object.vortices.iter().map(|vortex| VortexProps { id: vortex.id.clone(), vortex_kind: vortex.vortex_kind.clone(), position: vortex.position, direction: vortex.direction }).collect(),
    }
}

/// 🔢️ The peer ledger one fill's next-label allocation reads: the base scene once, then the appended placements, kept in step with their retractions, so a placement's label costs O(1) instead of a rescan of every peer.
pub struct FillLabels {
    catalog_snapshot: Puzzle3dSceneSnapshot,
    index: Puzzle3dLabelIndex,
    base_indexed: bool,
    appended: Vec<Option<usize>>,
}

impl FillLabels {
    pub fn new(catalog_snapshot: Puzzle3dSceneSnapshot) -> Self {
        Self { catalog_snapshot, index: Puzzle3dLabelIndex::new(), base_indexed: false, appended: Vec::new() }
    }

    /// 🧱️ Indexes the base scene objects, once.
    pub fn index_base<'a>(&mut self, base: impl IntoIterator<Item = &'a EngineSceneObject>) {
        if std::mem::replace(&mut self.base_indexed, true) {
            return;
        }
        for object in base {
            if let Some(kind) = object.object_kind.as_deref() {
                self.index.push(kind, None);
            }
        }
    }

    /// 🔁️ Brings the indexed appended placements to exactly `appended`: retracted tails are withdrawn, new ones indexed unlabeled.
    pub fn sync_appended(&mut self, appended: &[EngineSceneObject]) {
        while self.appended.len() > appended.len() {
            if let Some(Some(slot)) = self.appended.pop() {
                self.index.pop_unlabeled(slot);
            }
        }
        for object in &appended[self.appended.len()..] {
            let slot = object.object_kind.as_deref().map(|kind| self.index.push(kind, None));
            self.appended.push(slot);
        }
    }

    /// 📌️ Indexes one peer outside the appended ledger — a placement already labeled by [`FillLabels::next`].
    pub fn push(&mut self, kind_id: &str, label: &str) {
        self.index.push(kind_id, Some(label));
    }

    /// 🔢️ The next label of `kind_id`, equal to `puzzle3d_next_object_label` over the same peers.
    pub fn next(&mut self, kind_id: &str) -> String {
        self.index.next_label(&self.catalog_snapshot, kind_id)
    }
}
