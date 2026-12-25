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
    fn of(snapshot: &CadSnapshot, children: &semio_plugin::ChildContentView, pane: CadPaneId) -> Self {
        let child = cad_pane_model(snapshot, pane).map(|handle| handle.child_id.clone());
        let model = child.as_ref().and_then(|child| children.revision(cad_pane_model_slot(pane), child).ok());
        let mut breps = std::collections::hash_map::DefaultHasher::new();
        for brep in &snapshot.breps {
            brep.child_id.hash(&mut breps);
            children.revision("breps", &brep.child_id).ok().hash(&mut breps);
        }
        Self { document: snapshot.id.clone(), pane: pane.model_definition_id(), child, model, breps: breps.finish() }
    }
}

thread_local! {
    static PANES: RefCell<Vec<(PaneKey, Arc<CadComposedPane>)>> = const { RefCell::new(Vec::new()) };
    static COMPOSED: Cell<usize> = const { Cell::new(0) };
    static TESSELLATED: Cell<usize> = const { Cell::new(0) };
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
    let key = PaneKey::of(snapshot, children, pane);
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
        let key = PaneKey::of(snapshot, children, pane);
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
