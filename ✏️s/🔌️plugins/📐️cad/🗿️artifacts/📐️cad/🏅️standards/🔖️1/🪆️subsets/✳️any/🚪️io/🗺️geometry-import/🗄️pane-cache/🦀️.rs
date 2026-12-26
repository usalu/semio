//! 🗄️ Composed panes remembered by child revision, and the faults of children that are live but unreadable. A child's
//! content revision covers its identity, genesis and whole edit history, so an undo, a redo or a remote edit names a
//! different entry and a hit always is the current content.

use super::{CadComposedPane, CadPaneId, CadSnapshot, SemioModelSnapshot};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, cad_pane_model_slot};
use std::cell::{Cell, RefCell};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// 📏️ Four panes, each with the revision it shows and the two an undo or a lagging refresh returns to.
const PANE_CACHE_CAPACITY: usize = 12;

/// 📬️ What a reader of one child answers.
pub enum CadChildRead<T> {
    /// 🕳️ No live child; the pane reads its genesis content.
    Absent,
    /// 🚨️ A live child whose content this build cannot read.
    Unreadable,
    Content(T),
}

/// 🚨️ The live child `child_id` in `slot` that `pane` could not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CadPaneFault {
    pub pane: CadPaneId,
    pub slot: String,
    pub child_id: String,
}

#[derive(Clone, PartialEq, Eq)]
struct PaneKey {
    document: String,
    pane: &'static str,
    child: Option<String>,
    model: Option<[u8; 32]>,
    breps: u64,
}

impl PaneKey {
    fn of(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId, breps: u64) -> Self {
        let child = cad_pane_model(snapshot, pane).map(|handle| handle.child_id.clone());
        let model = child.as_ref().and_then(|child| children.revision(cad_pane_model_slot(pane), child).ok());
        Self { document: snapshot.id.clone(), pane: pane.model_definition_id(), child, model, breps }
    }
}

/// 📋️ The ordered BREP revision roster shared by the panes of this document view.
pub(super) fn brep_roster_revision(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView) -> u64 {
    let mut breps = std::collections::hash_map::DefaultHasher::new();
    for brep in &snapshot.breps {
        #[cfg(test)]
        BREP_REVISION_READS.set(BREP_REVISION_READS.get() + 1);
        brep.child_id.hash(&mut breps);
        children.revision("breps", &brep.child_id).ok().hash(&mut breps);
    }
    breps.finish()
}

thread_local! {
    static PANES: RefCell<Vec<(PaneKey, Arc<CadComposedPane>)>> = const { RefCell::new(Vec::new()) };
    static COMPOSED: Cell<usize> = const { Cell::new(0) };
    static TESSELLATED: Cell<usize> = const { Cell::new(0) };
}

#[cfg(test)]
thread_local! {
    static BREP_REVISION_READS: Cell<usize> = const { Cell::new(0) };
}

/// 🔢️ How many panes this thread composed afresh.
pub fn cad_composed_pane_count() -> usize {
    COMPOSED.get()
}

/// 🔢️ How many brep children this thread tessellated.
pub fn cad_tessellated_brep_count() -> usize {
    TESSELLATED.get()
}

pub(super) fn count_tessellated_brep() {
    TESSELLATED.set(TESSELLATED.get() + 1);
}

pub(super) fn geometry_stamp(topology: Option<[u8; 32]>) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    topology.hash(&mut hasher);
    hasher.finish()
}

/// 🔑️ The revision of everything `pane` is composed from, for caches derived from the composed pane.
pub fn cad_pane_revision_key(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId) -> u64 {
    let key = PaneKey::of(snapshot, children, pane, brep_roster_revision(snapshot, children));
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (key.document, key.pane, key.child, key.model, key.breps).hash(&mut hasher);
    hasher.finish()
}

/// 🚨️ The first pane child that is live but unreadable, which blocks every commit and export.
pub fn cad_unreadable_child(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView) -> Option<CadPaneFault> {
    CadPaneId::all().into_iter().find_map(|pane| CadComposedPane::compose_cached(snapshot, children, pane).fault.clone())
}

impl CadComposedPane {
    pub(super) fn compose_live(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId, previous: Option<&Self>) -> Self {
        let slot = cad_pane_model_slot(pane);
        Self::compose_read(
            snapshot,
            pane,
            |child_id| match children.dialect(slot, child_id) {
                None => CadChildRead::Absent,
                Some(dialect) if dialect.artifact_kind == "s.stdio.semio" && dialect.standard == "v1" && dialect.subset == "model" => children.typed_read::<SemioModelSnapshot>(slot, child_id).map_or(CadChildRead::Unreadable, CadChildRead::Content),
                Some(_) => CadChildRead::Unreadable,
            },
            |child_id| match children.dialect("breps", child_id) {
                None => CadChildRead::Absent,
                Some(_) => children.typed_read::<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>("breps", child_id).map_or(CadChildRead::Unreadable, CadChildRead::Content),
            },
            |child_id| children.revision("breps", child_id).ok(),
            previous,
        )
    }

    /// 🟰️ Whether `other` holds the same content. A revision names a history, so an undo or a redo names a new one over
    /// content already composed; keeping that composition keeps every cache derived from it.
    fn holds(&self, other: &Self) -> bool {
        let genesis = |pane: &Self| pane.genesis.as_ref().map(Arc::as_ptr);
        self.fault == other.fault && self.geometry_stamp == other.geometry_stamp && self.brep_revisions == other.brep_revisions && genesis(self) == genesis(other) && self.objects == other.objects
    }

    /// 🗄️ [`Self::compose`] once per child revision.
    pub fn compose_cached(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId) -> Arc<Self> {
        Self::compose_cached_with_brep_revision(snapshot, children, pane, brep_roster_revision(snapshot, children))
    }

    pub(super) fn compose_cached_with_brep_revision(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId, breps: u64) -> Arc<Self> {
        let key = PaneKey::of(snapshot, children, pane, breps);
        let hit = PANES.with_borrow_mut(|cache| {
            let at = cache.iter().position(|(held, _)| *held == key)?;
            let entry = cache.remove(at);
            let composed = entry.1.clone();
            cache.push(entry);
            Some(composed)
        });
        if let Some(composed) = hit {
            return composed;
        }
        let previous = PANES.with_borrow(|cache| cache.iter().rev().find(|(held, _)| held.document == key.document && held.pane == key.pane).map(|(_, composed)| composed.clone()));
        let composed = Self::compose_live(snapshot, children, pane, previous.as_deref());
        COMPOSED.set(COMPOSED.get() + 1);
        let held = PANES.with_borrow(|cache| cache.iter().rev().find(|(held, known)| held.document == key.document && held.pane == key.pane && known.holds(&composed)).map(|(_, known)| known.clone()));
        let composed = held.unwrap_or_else(|| Arc::new(composed));
        PANES.with_borrow_mut(|cache| {
            if cache.len() >= PANE_CACHE_CAPACITY {
                cache.remove(0);
            }
            cache.push((key, composed.clone()));
        });
        composed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_cad_cad_model::snapshot::{cad_named_pane_child, cad_named_pane_topology_child, empty_cad_snapshot};

    #[test]
    fn a_batch_reads_the_brep_roster_once_and_reuses_single_pane_keys() {
        let fixture: semio_framework_value::DslValue =
            semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let expected = |key| fixture.get(key).unwrap().as_i64().unwrap() as usize;
        assert_eq!(CadPaneId::all().len(), fixture.get("panes").unwrap().as_array().unwrap().len());
        let mut document = empty_cad_snapshot();
        document.id = "pane-roster-regression".into();
        document.breps = fixture.get("breps").unwrap().as_array().unwrap().iter()
            .map(|name| cad_named_pane_topology_child(name.as_str().unwrap(), CadPaneId::Shape))
            .collect();
        let children = semio_plugin::ChildContentView::EMPTY;
        let start = BREP_REVISION_READS.get();
        let first = super::super::CadComposedPanes::compose(&document, &children);
        assert_eq!(BREP_REVISION_READS.get() - start, expected("rosterReadsPerBatch"));
        let again = super::super::CadComposedPanes::compose(&document, &children);
        assert_eq!(BREP_REVISION_READS.get() - start, 2 * expected("rosterReadsPerBatch"));
        for pane in CadPaneId::all() {
            let start = BREP_REVISION_READS.get();
            let single = CadComposedPane::compose_cached(&document, &children, pane);
            assert_eq!(BREP_REVISION_READS.get() - start, expected("rosterReadsPerSinglePane"));
            assert!(Arc::ptr_eq(first.shared(pane), again.shared(pane)));
            assert!(Arc::ptr_eq(first.shared(pane), &single));
        }

        let breps = brep_roster_revision(&document, &children);
        let before = CadPaneId::all().map(|pane| PaneKey::of(&document, &children, pane, breps));
        document.shape_model = Some(cad_named_pane_child(&document.id, CadPaneId::Shape));
        let after = CadPaneId::all().map(|pane| PaneKey::of(&document, &children, pane, breps));
        let changed: Vec<_> = before.iter().zip(after.iter()).enumerate()
            .filter_map(|(index, (before, after))| (before != after).then_some(index))
            .collect();
        let expected_changed: Vec<_> = fixture.get("changedPaneKeyIndices").unwrap().as_array().unwrap().iter()
            .map(|index| index.as_i64().unwrap() as usize)
            .collect();
        assert_eq!(changed, expected_changed);
    }
}
