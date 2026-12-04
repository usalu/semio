//! 🧺️ Lifetime-free retained identity pages for one scoped typed child selection.
use super::*;

struct OwnedChildIdentity {
    slot: &'static str,
    child: [u8; CHILD_RESTORE_MAXIMUM_FIELD_BYTES],
    artifact: [u8; CHILD_RESTORE_MAXIMUM_FIELD_BYTES],
    child_len: usize,
    artifact_len: usize,
}
impl OwnedChildIdentity {
    fn new(slot: &'static str, fields: ChildRefFields<'_>) -> Self {
        let mut child = [0; CHILD_RESTORE_MAXIMUM_FIELD_BYTES];
        let mut artifact = [0; CHILD_RESTORE_MAXIMUM_FIELD_BYTES];
        child[..fields.child_id.len()].copy_from_slice(fields.child_id.as_bytes());
        artifact[..fields.artifact_id.len()].copy_from_slice(fields.artifact_id.as_bytes());
        Self { slot, child, artifact, child_len: fields.child_id.len(), artifact_len: fields.artifact_id.len() }
    }
    fn fields(&self) -> ChildRefFields<'_> {
        ChildRefFields { child_id: std::str::from_utf8(&self.child[..self.child_len]).expect("validated child identity"), artifact_id: std::str::from_utf8(&self.artifact[..self.artifact_len]).expect("validated artifact identity"), artifact_kind: "", standard: "", subset: "" }
    }
}

/// 🧺️ Retains only owned identity bytes between turns; selected fields always borrow the current snapshot.
pub struct OwnedPagedChildRestoreProjection {
    pages: [Vec<OwnedChildIdentity>; CHILD_RESTORE_SCOPED_PAGE_COUNT],
    slots: &'static [semio_framework_schema_composition::ChildSlotSpec],
    prepared: usize,
    length: usize,
    steps: usize,
}
impl OwnedPagedChildRestoreProjection {
    /// 🌱️ Creates only inline page headers without allocating backing.
    pub fn empty() -> Self { Self { pages: std::array::from_fn(|_| Vec::new()), slots: &[], prepared: 0, length: 0, steps: 0 } }
    /// 📏️ Quotes the minimum allocation for one identity page.
    pub const fn page_birth_bytes() -> usize { CHILD_RESTORE_SCOPED_PAGE_ROWS * std::mem::size_of::<OwnedChildIdentity>() }
    /// 📏️ Quotes one page header and admitted cursor write.
    pub const fn page_birth_copy_bytes() -> usize { std::mem::size_of::<Vec<OwnedChildIdentity>>() + std::mem::size_of::<usize>() }
    /// 📏️ Quotes one released page header and cursor write.
    pub const fn page_release_copy_bytes() -> usize { 2 * std::mem::size_of::<Vec<OwnedChildIdentity>>() + std::mem::size_of::<usize>() }
    /// 📏️ Bounds source traversal, identity copies, selected row handoff and cleanup.
    pub const fn metered_max_copy_bytes() -> usize {
        std::mem::size_of::<&'static [semio_framework_schema_composition::ChildSlotSpec]>() + CHILD_RESTORE_MAXIMUM_VISIT_STEPS * std::mem::size_of::<usize>()
            + CHILD_RESTORE_MAXIMUM_REFERENCES * (std::mem::size_of::<OwnedChildIdentity>() + 2 * std::mem::size_of::<usize>())
            + CHILD_RESTORE_SCOPED_PAGE_COUNT * std::mem::size_of::<usize>() + std::mem::size_of::<&'static [semio_framework_schema_composition::ChildSlotSpec]>() + 2 * std::mem::size_of::<usize>()
            + 2 * std::mem::size_of::<Option<(&'static str, ChildRefFields<'static>)>>()
    }
    /// 📐️ Reports actual retained capacity, including allocator rounding.
    pub fn retained_bytes(&self) -> usize { self.pages.iter().map(|page| page.capacity() * std::mem::size_of::<OwnedChildIdentity>()).sum() }
    /// 🏁️ Reports that every bounded identity page is admitted.
    pub fn ready(&self) -> bool { self.prepared == CHILD_RESTORE_SCOPED_PAGE_COUNT }
    /// 🎟️ Reserves one page after its capacity was admitted.
    pub fn try_admit_page(&mut self, maximum_capacity_bytes: usize) -> Result<Option<usize>, std::collections::TryReserveError> {
        if self.ready() || maximum_capacity_bytes < Self::page_birth_bytes() { return Ok(None) }
        let page = &mut self.pages[self.prepared];
        page.try_reserve_exact(CHILD_RESTORE_SCOPED_PAGE_ROWS)?;
        let bytes = page.capacity() * std::mem::size_of::<OwnedChildIdentity>();
        self.prepared += 1;
        Ok(Some(bytes))
    }
    /// 🍃️ Reports that no traversal identity or slot metadata remains resident.
    pub fn source_is_empty(&self) -> bool { self.length == 0 && self.steps == 0 && self.slots.is_empty() && self.pages.iter().all(Vec::is_empty) }
    /// 📏️ Quotes one bounded cleanup step after an interrupted traversal.
    pub fn next_discard_copy_bytes(&self) -> Option<usize> {
        (!self.source_is_empty()).then_some(std::mem::size_of::<usize>() + std::mem::size_of::<&'static [semio_framework_schema_composition::ChildSlotSpec]>() + 2 * std::mem::size_of::<usize>())
    }
    /// 🧹️ Clears one owned page and resets traversal metadata once all pages are empty.
    pub fn discard_one_page(&mut self, maximum_copy_bytes: usize) -> Option<usize> {
        let bytes = self.next_discard_copy_bytes()?;
        if maximum_copy_bytes < bytes { return None }
        if let Some(page) = self.pages.iter_mut().rev().find(|page| !page.is_empty()) { page.clear() }
        if self.pages.iter().all(Vec::is_empty) { self.slots = &[]; self.length = 0; self.steps = 0; }
        Some(bytes)
    }
    /// 📏️ Quotes the actual retained capacity of the last clean page.
    pub fn next_release_bytes(&self) -> Option<usize> {
        (self.prepared > 0 && self.source_is_empty()).then(|| self.pages[self.prepared - 1].capacity() * std::mem::size_of::<OwnedChildIdentity>())
    }
    /// ♻️ Returns one clean page after its exact release is admitted.
    pub fn release_page(&mut self, maximum_release_bytes: usize) -> Option<usize> {
        let bytes = self.next_release_bytes()?;
        if maximum_release_bytes < bytes { return None }
        self.prepared -= 1;
        drop(std::mem::take(&mut self.pages[self.prepared]));
        Some(bytes)
    }
    /// 🪢️ Selects only from one typed snapshot; all retained identities are cleared before normal return.
    pub fn select_snapshot<'a, S: semio_framework_schema_composition::ArtifactCompositionFields>(&mut self, snapshot: &'a S, index: usize, copy_bytes: &mut usize, mut charge: impl FnMut(u64) -> bool) -> Result<(usize, Option<(&'static str, ChildRefFields<'a>)>), MeteredChildRestoreError> {
        *copy_bytes = 0;
        if !self.ready() || !self.source_is_empty() { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
        let slots = S::child_slots();
        if slots.len() > CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit.into()) }
        for (index, slot) in slots.iter().enumerate() {
            let name = slot.name.len().min(CHILD_RESTORE_MAXIMUM_FIELD_BYTES);
            let selection = slot.selection.id().len().min(CHILD_RESTORE_MAXIMUM_FIELD_BYTES);
            if !charge((1 + name * (index + 1) + selection) as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
            if slot.name.is_empty() || slot.name.len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES || slot.selection.id().len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES
                || !match slot.selection { semio_framework_schema_composition::ChildSlotSelection::ArtifactKind(kind) => semio_framework_artifact_reference_borrow::is_canonical_artifact_kind(kind), semio_framework_schema_composition::ChildSlotSelection::Capability(capability) => semio_framework_schema_composition::is_canonical_child_capability(capability) }
                || slots[..index].iter().any(|prior| prior.name == slot.name)
            { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
        }
        let cleanup = CHILD_RESTORE_SCOPED_PAGE_COUNT * std::mem::size_of::<usize>() + std::mem::size_of_val(&self.slots) + 2 * std::mem::size_of::<usize>();
        if !charge(cleanup as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        self.slots = slots;
        *copy_bytes += std::mem::size_of_val(&self.slots);
        let (result, selected) = {
            let mut visitor = OwnedPagedVisitor { projection: self, charge: &mut charge, copy_bytes, index, selected: None };
            let result = snapshot.visit_child_refs(&mut visitor);
            (result, visitor.selected)
        };
        let count = self.length;
        let selected = match result {
            Ok(()) if selected.is_some() && !charge(std::mem::size_of::<Option<(&'static str, ChildRefFields<'a>)>>() as u64) => Err(MeteredChildRestoreError::WorkDenied),
            Ok(()) => { if selected.is_some() { *copy_bytes += std::mem::size_of::<Option<(&'static str, ChildRefFields<'a>)>>(); } Ok(selected) },
            Err(error) => Err(error),
        };
        for page in &mut self.pages { page.clear() }
        self.length = 0; self.steps = 0; self.slots = &[];
        *copy_bytes += cleanup;
        selected.map(|row| (count, row))
    }
    /// 🏁️ Confirms that all identity pages and traversal state were returned.
    pub fn terminal_is_empty(&self) -> bool { self.prepared == 0 && self.source_is_empty() && self.retained_bytes() == 0 }
}
impl Drop for OwnedPagedChildRestoreProjection {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "owned paged projection requires paid page release") }
}

struct OwnedPagedVisitor<'frame, 'source, F> {
    projection: &'frame mut OwnedPagedChildRestoreProjection,
    charge: &'frame mut F,
    copy_bytes: &'frame mut usize,
    index: usize,
    selected: Option<(&'static str, ChildRefFields<'source>)>,
}
impl<'source, F: FnMut(u64) -> bool> semio_framework_schema_composition::ChildRefVisitor<'source> for OwnedPagedVisitor<'_, 'source, F> {
    type Error = MeteredChildRestoreError;
    fn step(&mut self) -> Result<(), Self::Error> {
        if !(self.charge)(1) { return Err(MeteredChildRestoreError::WorkDenied) }
        if self.projection.steps == CHILD_RESTORE_MAXIMUM_VISIT_STEPS { return Err(ChildRestoreProjectionError::TraversalLimit.into()) }
        self.projection.steps += 1; *self.copy_bytes += std::mem::size_of::<usize>(); Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: ChildRefFields<'source>) -> Result<(), Self::Error> {
        let count = self.projection.length;
        let selection = if count == self.index { std::mem::size_of::<Option<(&'static str, ChildRefFields<'source>)>>() } else { 0 };
        let work = 1 + CHILD_RESTORE_MAXIMUM_FIELD_BYTES * (2 * self.projection.slots.len() + 2 * count + 12) + selection;
        if !(self.charge)(work as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        if count == CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit.into()) }
        validate_child_row(self.projection.slots, self.projection.pages.iter().flat_map(|page| page.iter().map(|row| (row.slot, row.fields()))), slot, fields)?;
        self.projection.pages[count / CHILD_RESTORE_SCOPED_PAGE_ROWS].push(OwnedChildIdentity::new(slot, fields));
        self.projection.length += 1;
        *self.copy_bytes += std::mem::size_of::<OwnedChildIdentity>() + 2 * std::mem::size_of::<usize>();
        if count == self.index { self.selected = Some((slot, fields)); *self.copy_bytes += selection; }
        Ok(())
    }
}
