//! 📸️ Snapshot preflight of the FEM 3D session: the current publication, the preflight stages and the pending snapshot. See [`super`].

use super::*;

//#region 💼️MountedSession
/// 🔏️ The document revision a mounted generation answers for: its own solve revision, or a later revision whose edits left the physics fingerprint unchanged.
#[derive(Clone, Copy)]
pub(super) struct RevisionBinding {
    base_revision: RevisionId,
    generation: Generation,
    pub(super) canonical_base_revision: [u8; 32],
}

impl RevisionBinding {
    pub(super) fn of_identity(identity: Identity) -> Self {
        Self { base_revision: identity.base_revision, generation: identity.generation, canonical_base_revision: identity.canonical_base_revision }
    }

    pub(super) fn of_render(render: AppRenderOperationContext) -> Self {
        Self { base_revision: render.base_revision, generation: render.generation, canonical_base_revision: render.canonical_base_revision }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Current {
    pub(super) app_instance_id: u32,
    pub(super) shell: u16,
    pub(super) identity: Identity,
    pub(super) bound: RevisionBinding,
    pub(super) fingerprint: u64,
    pub(super) spawn: semio_plugin::SpawnAck,
}

impl Current {
    /// 🔏️ Whether this generation is the answer for the render's revision, directly or by an unchanged physics fingerprint.
    pub(super) fn matches(&self, render: AppRenderOperationContext) -> bool {
        render.matches_revision(self.app_instance_id, self.bound.base_revision, self.bound.generation, &self.bound.canonical_base_revision)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SnapshotPreflightStage {
    Nodes,
    Elements,
    Regions,
    Supports,
    LoadCases,
    CombinationTerms,
    Loads,
    Complete,
}

#[derive(Clone, Copy)]
pub(super) struct SnapshotPreflight {
    pub(super) stage: SnapshotPreflightStage,
    pub(super) outer: usize,
    pub(super) inner: usize,
    load_count: usize,
    source_lookup: usize,
    source_peer: usize,
    page_items: [u16; FEM3D_VISUAL_PAGES],
    page_bytes: [u32; FEM3D_VISUAL_PAGES],
    pub(super) item_count: u32,
    pub(super) byte_count: u32,
    pub(super) draw_count: u32,
    pub(super) draw_bytes: u32,
}

impl SnapshotPreflight {
    pub(super) fn new() -> Self {
        let mut preflight = Self { stage: SnapshotPreflightStage::Nodes, outer: 0, inner: 0, load_count: 0, source_lookup: 0, source_peer: 0, page_items: [0; FEM3D_VISUAL_PAGES], page_bytes: [0; FEM3D_VISUAL_PAGES], item_count: 0, byte_count: 0, draw_count: 0, draw_bytes: 0 };
        let _ = preflight.charge(0, 1, 3, 0, 3);
        let _ = preflight.charge(20, 1, 2 + FEM3D_VISUAL_LABEL_EN.len(), 0, 0);
        let _ = preflight.charge(20, 1, 2 + FEM3D_VISUAL_LABEL_DE.len(), 0, 0);
        preflight
    }

    fn charge(&mut self, page: usize, items: u16, bytes: usize, draws: u32, draw_bytes: usize) -> Result<(), ()> {
        let page_items = self.page_items[page].checked_add(items).ok_or(())?;
        let page_bytes = self.page_bytes[page].checked_add(u32::try_from(bytes).map_err(|_| ())?).ok_or(())?;
        let item_count = self.item_count.checked_add(u32::from(items)).ok_or(())?;
        let byte_count = self.byte_count.checked_add(u32::try_from(bytes).map_err(|_| ())?).ok_or(())?;
        let draw_count = self.draw_count.checked_add(draws).ok_or(())?;
        let draw_bytes = self.draw_bytes.checked_add(u32::try_from(draw_bytes).map_err(|_| ())?).ok_or(())?;
        if usize::from(page_items) > WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY
            || page_bytes as usize > WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY
            || item_count as usize > FEM3D_VISUAL_PAGES * WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY
            || byte_count as usize > FEM3D_VISUAL_PAGES * WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY
        {
            return Err(());
        }
        self.page_items[page] = page_items;
        self.page_bytes[page] = page_bytes;
        self.item_count = item_count;
        self.byte_count = byte_count;
        self.draw_count = draw_count;
        self.draw_bytes = draw_bytes;
        Ok(())
    }

    pub(super) fn credit(self) -> Result<Fem3dPageCredit, ()> {
        (self.stage == SnapshotPreflightStage::Complete).then_some(Fem3dPageCredit { item_count: self.item_count, byte_count: self.byte_count, draw_count: self.draw_count, draw_bytes: self.draw_bytes }).ok_or(())
    }

    fn next_stage(&mut self, stage: SnapshotPreflightStage) {
        self.stage = stage;
        self.outer = 0;
        self.inner = 0;
    }

    pub(super) fn step_one(&mut self, snapshot: &Fem3dSnapshot) -> Result<bool, ()> {
        match self.stage {
            SnapshotPreflightStage::Nodes => {
                let Some(node) = (*snapshot.nodes).get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::Elements);
                    return Ok(false);
                };
                let page = 2 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY;
                let identity_bytes = protocol::wire::validate_scoped_identity_segments(&["node", &node.id]).map_err(|_| ())?;
                for page in [page, 10 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 12 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 14 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 16 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 18 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY] {
                    self.charge(page, 1, identity_bytes, 1, identity_bytes)?;
                }
                self.outer += 1;
            }
            SnapshotPreflightStage::Elements => {
                let Some(element) = snapshot.elements.get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::Regions);
                    return Ok(false);
                };
                let identity_bytes = protocol::wire::validate_scoped_identity_segments(&["element", element_id(element)]).map_err(|_| ())?;
                self.charge(4 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 1, identity_bytes, 1, identity_bytes)?;
                self.charge(6 + self.outer / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, 1, identity_bytes, 1, identity_bytes)?;
                self.outer += 1;
            }
            SnapshotPreflightStage::Regions => {
                let Some(solid) = snapshot.solids.get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::Supports);
                    return Ok(false);
                };
                let kind_bytes = if solid.layers == 1 { "tetrahedron".len() } else { "hexahedron".len() };
                let identity_bytes = protocol::wire::validate_scoped_identity_segments(&["solid", &solid.id]).map_err(|_| ())?;
                self.charge(1, 1, identity_bytes.checked_add(kind_bytes).ok_or(())?, 1, identity_bytes)?;
                self.outer += 1;
            }
            SnapshotPreflightStage::Supports => {
                let Some(support) = snapshot.supports.get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::LoadCases);
                    return Ok(false);
                };
                let identity_bytes = protocol::wire::validate_scoped_identity_segments(&["support", &support.id]).map_err(|_| ())?;
                self.charge(9, 1, identity_bytes, 1, identity_bytes)?;
                self.outer += 1;
            }
            SnapshotPreflightStage::LoadCases => {
                let Some(case) = snapshot.load_cases.get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::CombinationTerms);
                    return Ok(false);
                };
                if self.outer >= MAXIMUM_LOADS { return Err(()); }
                semio_s_fem_analyses_model::validate_result_source_parts("loadCase", &case.id).map_err(|_| ())?;
                if self.inner < self.outer {
                    if snapshot.load_cases[self.inner].id == case.id { return Err(()); }
                    self.inner += 1;
                    return Ok(false);
                }
                let next = self.load_count.checked_add(case.loads.len()).ok_or(())?;
                if next > MAXIMUM_LOADS {
                    return Err(());
                }
                self.load_count = next;
                self.outer += 1;
                self.inner = 0;
            }
            SnapshotPreflightStage::CombinationTerms => {
                let Some(combination) = snapshot.combinations.get(self.outer) else {
                    self.next_stage(SnapshotPreflightStage::Loads);
                    return Ok(false);
                };
                if self.outer >= MAXIMUM_LOADS || combination.terms.len() > MAXIMUM_LOADS { return Err(()); }
                semio_s_fem_analyses_model::validate_result_source_parts("combination", &combination.id).map_err(|_| ())?;
                if self.source_peer < self.outer {
                    if snapshot.combinations[self.source_peer].id == combination.id { return Err(()); }
                    self.source_peer += 1;
                    return Ok(false);
                }
                let Some((case_id, factor)) = combination.terms.iter().nth(self.inner) else {
                    self.outer += 1;
                    self.inner = 0;
                    self.source_lookup = 0;
                    self.source_peer = 0;
                    return Ok(false);
                };
                if !factor.is_finite() { return Err(()); }
                let Some(case) = snapshot.load_cases.get(self.source_lookup) else { return Err(()) };
                if &case.id == case_id { self.inner += 1; self.source_lookup = 0; } else { self.source_lookup += 1; }
            }
            SnapshotPreflightStage::Loads => {
                let Some(case) = snapshot.load_cases.get(self.outer) else {
                    self.stage = SnapshotPreflightStage::Complete;
                    return Ok(false);
                };
                let Some(load) = case.loads.get(self.inner) else {
                    self.outer += 1;
                    self.inner = 0;
                    return Ok(false);
                };
                let identity_bytes = protocol::wire::validate_scoped_identity_segments(&["load", &case.id, load_id(load)]).map_err(|_| ())?;
                self.charge(8, 1, identity_bytes, 1, identity_bytes)?;
                self.inner += 1;
            }
            SnapshotPreflightStage::Complete => return Ok(true),
        }
        Ok(false)
    }
}

#[derive(Clone, Copy)]
pub(super) struct PendingSnapshot {
    pub(super) render: AppRenderOperationContext,
    pub(super) preflight: SnapshotPreflight,
}
//#endregion 💼️MountedSession
