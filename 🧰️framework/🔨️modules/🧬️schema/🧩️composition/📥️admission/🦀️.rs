//! 🧒️ Bounded borrowed child restore admission independent of Store lifecycle.

pub use semio_framework_schema_composition::ChildRefFields;

#[path = "🧺️owned-pages.rs"]
mod owned_pages;
pub use owned_pages::OwnedPagedChildRestoreProjection;


/// 📏️ Fixed restore admission bounds; sparse container walks consume their own step budget.
pub const CHILD_RESTORE_MAXIMUM_REFERENCES: usize = 64;
pub const CHILD_RESTORE_MAXIMUM_FIELD_BYTES: usize = 256;
pub const CHILD_RESTORE_MAXIMUM_VISIT_STEPS: usize = 256;

/// 🛑️ Exact loaded-parent projection failures, before opening or publishing any child store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildRestoreProjectionError {
    InvalidSlot,
    InvalidReference,
    DuplicateChild,
    SingularSlot,
    ReferenceLimit,
    TraversalLimit,
    IncompleteSet,
}

/// 🎟️ A metered projection either refuses unfunded work or preserves the schema refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeteredChildRestoreError { WorkDenied, Projection(ChildRestoreProjectionError) }
impl From<ChildRestoreProjectionError> for MeteredChildRestoreError {
    fn from(error: ChildRestoreProjectionError) -> Self { Self::Projection(error) }
}

impl std::fmt::Display for ChildRestoreProjectionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "child restore projection: {self:?}")
    }
}

impl std::error::Error for ChildRestoreProjectionError {}

/// 🌳️ Bounded borrowed authority derived only from the loaded parent's declared child fields.
#[derive(Debug)]
pub struct ChildRestoreProjection<'a> {
    slots: &'static [semio_framework_schema_composition::ChildSlotSpec],
    rows: [Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>; CHILD_RESTORE_MAXIMUM_REFERENCES],
    length: usize,
    steps: usize,
}

/// 📄️ Maximum child handles admitted in one scoped heap page.
pub const CHILD_RESTORE_SCOPED_PAGE_ROWS: usize = 8;
const CHILD_RESTORE_SCOPED_PAGE_COUNT: usize = CHILD_RESTORE_MAXIMUM_REFERENCES / CHILD_RESTORE_SCOPED_PAGE_ROWS;
type ScopedChildRow<'a> = (&'static str, ChildRefFields<'a>);

/// 🧺️ A scoped recipient whose row backing is acquired and released in bounded pages.
pub struct PagedChildRestoreProjection<'a> {
    pages: [Vec<ScopedChildRow<'a>>; CHILD_RESTORE_SCOPED_PAGE_COUNT],
    slots: &'static [semio_framework_schema_composition::ChildSlotSpec],
    prepared: usize,
    length: usize,
    steps: usize,
}
impl<'a> PagedChildRestoreProjection<'a> {
    /// 🌱️ Creates only inline page headers; it acquires no row allocation.
    pub fn empty() -> Self { Self { pages: std::array::from_fn(|_| Vec::new()), slots: &[], prepared: 0, length: 0, steps: 0 } }
    /// 📏️ Quotes the minimum capacity for one not-yet-admitted page.
    pub const fn page_birth_bytes() -> usize { CHILD_RESTORE_SCOPED_PAGE_ROWS * std::mem::size_of::<ScopedChildRow<'a>>() }
    /// 📏️ Quotes the page header and admitted-page cursor writes.
    pub const fn page_birth_copy_bytes() -> usize { std::mem::size_of::<Vec<ScopedChildRow<'a>>>() + std::mem::size_of::<usize>() }
    /// 📏️ Quotes moving and emptying the page header plus the release cursor.
    pub const fn page_release_copy_bytes() -> usize { 2 * std::mem::size_of::<Vec<ScopedChildRow<'a>>>() + std::mem::size_of::<usize>() }
    /// 📐️ Reports actual retained capacity, including any allocator rounding.
    pub fn retained_bytes(&self) -> usize { self.pages.iter().map(|page| page.capacity() * std::mem::size_of::<ScopedChildRow<'a>>()).sum() }
    /// 🏁️ Reports that every page has been admitted for bounded traversal.
    pub fn ready(&self) -> bool { self.prepared == CHILD_RESTORE_SCOPED_PAGE_COUNT }
    /// 🎟️ Reserves one page only when the caller has admitted its minimum capacity; returned bytes are the actual retained capacity.
    pub fn try_admit_page(&mut self, maximum_capacity_bytes: usize) -> Result<Option<usize>, std::collections::TryReserveError> {
        if self.ready() || maximum_capacity_bytes < Self::page_birth_bytes() { return Ok(None) }
        let page = &mut self.pages[self.prepared];
        page.try_reserve_exact(CHILD_RESTORE_SCOPED_PAGE_ROWS)?;
        let bytes = page.capacity() * std::mem::size_of::<ScopedChildRow<'a>>();
        self.prepared += 1;
        Ok(Some(bytes))
    }
    /// 📏️ Quotes the actual retained bytes of the last empty page for paid release.
    pub fn next_release_bytes(&self) -> Option<usize> {
        (self.prepared > 0 && self.length == 0 && self.slots.is_empty() && self.steps == 0).then(|| self.pages[self.prepared - 1].capacity() * std::mem::size_of::<ScopedChildRow<'a>>())
    }
    /// ♻️ Releases at most one empty page after its actual byte grant.
    pub fn release_page(&mut self, maximum_release_bytes: usize) -> Option<usize> {
        let bytes = self.next_release_bytes()?;
        if maximum_release_bytes < bytes { return None }
        self.prepared -= 1;
        drop(std::mem::take(&mut self.pages[self.prepared]));
        Some(bytes)
    }
    /// 🪢️ Visits the exact typed source within the retained page loan and clears every borrowed row before return.
    pub fn with_snapshot_scoped<S, R>(&mut self, snapshot: &'a S, copy_bytes: &mut usize, mut charge: impl FnMut(u64) -> bool, receive: impl FnOnce(&Self) -> R) -> Result<R, MeteredChildRestoreError>
    where S: semio_framework_schema_composition::ArtifactCompositionFields {
        *copy_bytes = 0;
        if !self.ready() || self.length != 0 || self.steps != 0 || !self.slots.is_empty() || self.pages.iter().any(|page| !page.is_empty()) { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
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
        let result = snapshot.visit_child_refs(&mut PagedMeteredChildVisitor { projection: self, charge: &mut charge, copy_bytes });
        let output = result.map(|()| receive(self));
        for page in &mut self.pages { page.clear() }
        self.length = 0;
        self.steps = 0;
        self.slots = &[];
        *copy_bytes += cleanup;
        output
    }
    /// 📍️ Borrows one completed typed source row while the scoped visitor is active.
    pub fn get(&self, index: usize) -> Option<(&'static str, ChildRefFields<'a>)> {
        if index >= self.length { return None }
        self.pages[index / CHILD_RESTORE_SCOPED_PAGE_ROWS].get(index % CHILD_RESTORE_SCOPED_PAGE_ROWS).copied()
    }
    /// 🧮️ Counts the typed source rows within the current loan.
    pub fn len(&self) -> usize { self.length }
    /// 🍃️ Reports whether the current typed source loan has no rows.
    pub fn is_empty(&self) -> bool { self.length == 0 }
    /// 🏁️ No row source or heap page remains.
    pub fn terminal_is_empty(&self) -> bool { self.prepared == 0 && self.length == 0 && self.steps == 0 && self.slots.is_empty() && self.pages.iter().all(Vec::is_empty) && self.retained_bytes() == 0 }
}

impl Drop for PagedChildRestoreProjection<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "paged projection requires paid page release") }
}

/// 🧵️ Borrows the admitted snapshot rows until each recipient accepts its original row.
pub struct ChildRestoreCursor<'p, 'a> {
    projection: &'p ChildRestoreProjection<'a>,
    index: usize,
}

impl<'p, 'a> ChildRestoreCursor<'p, 'a> {
    /// 📏️ Quotes the UTF-8 bytes a recipient must copy for the next exact row.
    pub fn next_copy_bytes(&self) -> Option<usize> {
        let (slot, fields) = self.projection.get(self.index)?;
        Some(slot.len() + fields.child_id.len() + fields.artifact_id.len() + fields.artifact_kind.len() + fields.standard.len() + fields.subset.len())
    }

    /// 📤️ Advances only after the recipient accepts; refusal leaves the same row borrowed.
    /// The recipient must admit its own capacity and retirement and leave no partial output on refusal.
    pub fn advance<E>(&mut self, maximum_copy_bytes: usize, receive: impl FnOnce(&'static str, semio_framework_schema_composition::ChildRefFields<'a>) -> Result<(), E>) -> Result<bool, E> {
        let Some(bytes) = self.next_copy_bytes() else { return Ok(false) };
        if maximum_copy_bytes < bytes { return Ok(false) }
        let (slot, fields) = self.projection.get(self.index).expect("quoted projection row");
        receive(slot, fields)?;
        self.index += 1;
        Ok(true)
    }
}

impl<'a> ChildRestoreProjection<'a> {
    /// 📏️ Bounds initialization, visited counters, row writes and the final handoff.
    pub const fn metered_max_copy_bytes() -> usize {
        2 * std::mem::size_of::<Self>() + CHILD_RESTORE_MAXIMUM_VISIT_STEPS * std::mem::size_of::<usize>() + CHILD_RESTORE_MAXIMUM_REFERENCES * (std::mem::size_of::<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>() + std::mem::size_of::<usize>())
    }

    /// ⏱️ Reports the exact declared visitor steps already performed on this snapshot.
    pub fn visit_steps(&self) -> usize { self.steps }

    /// 📍️ Resumes within this exact projection, including its completed position.
    pub fn cursor_at(&self, index: usize) -> Option<ChildRestoreCursor<'_, 'a>> {
        (index <= self.length).then_some(ChildRestoreCursor { projection: self, index })
    }

    /// 🪢️ Holds a borrowed cursor over this projection without cloning its source.
    pub fn cursor(&self) -> ChildRestoreCursor<'_, 'a> {
        ChildRestoreCursor { projection: self, index: 0 }
    }

    /// 🧺️ Creates an empty caller-owned recipient before a scoped typed source loan.
    pub const fn empty_recipient() -> Self {
        Self { slots: &[], rows: [None; CHILD_RESTORE_MAXIMUM_REFERENCES], length: 0, steps: 0 }
    }

    /// 🏁️ Confirms the scoped recipient holds no borrowed source rows or slot authority.
    pub fn recipient_is_empty(&self) -> bool { self.slots.is_empty() && self.length == 0 && self.steps == 0 && self.rows.iter().all(Option::is_none) }

    /// 🪢️ Borrows one typed source into an existing recipient and clears every borrowed row before returning.
    /// The caller admits the recipient and the maximum copy quote before entry; a denied cleanup quote does no mutation.
    pub fn with_snapshot_scoped<S, R>(&mut self, snapshot: &'a S, copy_bytes: &mut usize, mut charge: impl FnMut(u64) -> bool, receive: impl FnOnce(&Self) -> R) -> Result<R, MeteredChildRestoreError>
    where S: semio_framework_schema_composition::ArtifactCompositionFields {
        *copy_bytes = 0;
        if self.length != 0 || self.steps != 0 || !self.slots.is_empty() { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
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
        let cleanup = CHILD_RESTORE_MAXIMUM_REFERENCES * std::mem::size_of::<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>() + std::mem::size_of::<&'static [semio_framework_schema_composition::ChildSlotSpec]>() + 2 * std::mem::size_of::<usize>();
        if !charge(cleanup as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        self.slots = slots;
        *copy_bytes += std::mem::size_of_val(&self.slots);
        let result = snapshot.visit_child_refs(&mut MeteredChildVisitor { projection: self, charge: &mut charge, copy_bytes });
        let output = result.map(|()| receive(self));
        let rows = self.length;
        self.rows[..rows].fill(None);
        self.length = 0;
        self.steps = 0;
        self.slots = &[];
        *copy_bytes += rows * std::mem::size_of::<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>() + std::mem::size_of_val(&self.slots) + 2 * std::mem::size_of::<usize>();
        output
    }

    /// 🔎️ Visits actual typed snapshot fields without cloning handles, leases or child content.
    pub fn from_snapshot<S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S) -> Result<Self, ChildRestoreProjectionError> {
        let slots = S::child_slots();
        if slots.len() > CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit) }
        for (index, slot) in slots.iter().enumerate() {
            if slot.name.is_empty() || slot.name.len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES || slot.selection.id().len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES
                || !match slot.selection { semio_framework_schema_composition::ChildSlotSelection::ArtifactKind(kind) => semio_framework_artifact_reference_borrow::is_canonical_artifact_kind(kind), semio_framework_schema_composition::ChildSlotSelection::Capability(capability) => semio_framework_schema_composition::is_canonical_child_capability(capability) }
                || slots[..index].iter().any(|prior| prior.name == slot.name)
            { return Err(ChildRestoreProjectionError::InvalidSlot) }
        }
        let mut projection = Self { slots, rows: [None; CHILD_RESTORE_MAXIMUM_REFERENCES], length: 0, steps: 0 };
        snapshot.visit_child_refs(&mut projection)?;
        Ok(projection)
    }

    /// 🎟️ Charges each bounded slot and source visitor step before doing the corresponding work.
    /// A denied traversal returns no projection; the borrowed source is unchanged and can be retried.
    pub fn from_snapshot_metered<S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S, copy_bytes: &mut usize, mut charge: impl FnMut(u64) -> bool) -> Result<Self, MeteredChildRestoreError> {
        *copy_bytes = 0;
        let slots = S::child_slots();
        if slots.len() > CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit.into()) }
        if !charge(std::mem::size_of::<Self>() as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        for (index, slot) in slots.iter().enumerate() {
            let name = slot.name.len().min(CHILD_RESTORE_MAXIMUM_FIELD_BYTES);
            let selection = slot.selection.id().len().min(CHILD_RESTORE_MAXIMUM_FIELD_BYTES);
            let work = 1 + name * (index + 1) + selection;
            if !charge(work as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
            if slot.name.is_empty() || slot.name.len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES || slot.selection.id().len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES
                || !match slot.selection { semio_framework_schema_composition::ChildSlotSelection::ArtifactKind(kind) => semio_framework_artifact_reference_borrow::is_canonical_artifact_kind(kind), semio_framework_schema_composition::ChildSlotSelection::Capability(capability) => semio_framework_schema_composition::is_canonical_child_capability(capability) }
                || slots[..index].iter().any(|prior| prior.name == slot.name)
            { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
        }
        let mut projection = Self { slots, rows: [None; CHILD_RESTORE_MAXIMUM_REFERENCES], length: 0, steps: 0 };
        *copy_bytes += std::mem::size_of::<Self>();
        snapshot.visit_child_refs(&mut MeteredChildVisitor { projection: &mut projection, charge: &mut charge, copy_bytes })?;
        *copy_bytes += std::mem::size_of::<Self>();
        Ok(projection)
    }

    /// 🧮️ Number of exact child references carried by this loaded parent.
    pub fn len(&self) -> usize {
        self.length
    }

    /// 🍃️ Whether this projection has no populated child fields.
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// 🌿️ Reads one admitted typed child row without copying handles or payload owners.
    pub fn get(&self, index: usize) -> Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)> {
        self.rows.get(index).copied().flatten()
    }

    /// 🪪️ Checks one member against the actual loaded parent, without treating it as a full batch.
    pub fn admits_member(&self, slot: &str, expected: semio_framework_artifact_reference_borrow::BorrowedArtifactRef<'_>) -> bool {
        self.rows[..self.length]
            .iter()
            .flatten()
            .any(|(name, fields)| *name == slot && fields.artifact_id == expected.artifact_id && fields.artifact_kind == expected.artifact_kind && fields.standard == expected.standard && fields.subset == expected.subset)
    }

    /// ⚖️ Admits exactly one unordered complete set: no omission, substitution or duplicate.
    pub fn admit_complete<'b>(&self, incoming: impl IntoIterator<Item = (&'b str, semio_framework_schema_composition::ChildRefFields<'b>)>) -> Result<(), ChildRestoreProjectionError> {
        let mut seen = [false; CHILD_RESTORE_MAXIMUM_REFERENCES];
        let mut count = 0;
        for (slot, fields) in incoming {
            if count == CHILD_RESTORE_MAXIMUM_REFERENCES {
                return Err(ChildRestoreProjectionError::ReferenceLimit);
            }
            let index = self.rows[..self.length].iter().position(|entry| entry.as_ref().is_some_and(|(name, expected)| *name == slot && *expected == fields)).ok_or(ChildRestoreProjectionError::IncompleteSet)?;
            if seen[index] {
                return Err(ChildRestoreProjectionError::DuplicateChild);
            }
            seen[index] = true;
            count += 1;
        }
        if count != self.length {
            return Err(ChildRestoreProjectionError::IncompleteSet);
        }
        Ok(())
    }
}

fn validate_child_row<'a>(slots: &[semio_framework_schema_composition::ChildSlotSpec], prior: impl Iterator<Item = (&'static str, ChildRefFields<'a>)>, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), ChildRestoreProjectionError> {
    let spec = slots.iter().find(|spec| spec.name == slot).ok_or(ChildRestoreProjectionError::InvalidSlot)?;
    if !spec.selection.accepts_kind(fields.artifact_kind) || !semio_framework_artifact_reference_borrow::is_canonical_artifact_kind(fields.artifact_kind) || [fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset].iter().any(|field| field.is_empty() || field.len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES) { return Err(ChildRestoreProjectionError::InvalidReference) }
    for (name, previous) in prior {
        if previous.child_id == fields.child_id || previous.artifact_id == fields.artifact_id { return Err(ChildRestoreProjectionError::DuplicateChild) }
        if name == slot && !spec.many { return Err(ChildRestoreProjectionError::SingularSlot) }
    }
    Ok(())
}

impl<'a> semio_framework_schema_composition::ChildRefVisitor<'a> for ChildRestoreProjection<'a> {
    type Error = ChildRestoreProjectionError;
    fn step(&mut self) -> Result<(), Self::Error> {
        if self.steps == CHILD_RESTORE_MAXIMUM_VISIT_STEPS { return Err(Self::Error::TraversalLimit) }
        self.steps += 1;
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), Self::Error> {
        if self.length == CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(Self::Error::ReferenceLimit) }
        validate_child_row(self.slots, self.rows[..self.length].iter().flatten().copied(), slot, fields)?;
        self.rows[self.length] = Some((slot, fields));
        self.length += 1;
        Ok(())
    }
}


struct PagedMeteredChildVisitor<'p, 'a, F> { projection: &'p mut PagedChildRestoreProjection<'a>, charge: &'p mut F, copy_bytes: &'p mut usize }
impl<'a, F: FnMut(u64) -> bool> semio_framework_schema_composition::ChildRefVisitor<'a> for PagedMeteredChildVisitor<'_, 'a, F> {
    type Error = MeteredChildRestoreError;
    fn step(&mut self) -> Result<(), Self::Error> {
        if !(self.charge)(1) { return Err(MeteredChildRestoreError::WorkDenied) }
        if self.projection.steps == CHILD_RESTORE_MAXIMUM_VISIT_STEPS { return Err(ChildRestoreProjectionError::TraversalLimit.into()) }
        self.projection.steps += 1;
        *self.copy_bytes += std::mem::size_of::<usize>();
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), Self::Error> {
        let count = self.projection.length;
        let work = 1 + CHILD_RESTORE_MAXIMUM_FIELD_BYTES * (2 * self.projection.slots.len() + 2 * count + 10);
        if !(self.charge)(work as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        if count == CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit.into()) }
        validate_child_row(self.projection.slots, self.projection.pages.iter().flat_map(|page| page.iter().copied()), slot, fields)?;
        self.projection.pages[count / CHILD_RESTORE_SCOPED_PAGE_ROWS].push((slot, fields));
        self.projection.length += 1;
        *self.copy_bytes += std::mem::size_of::<ScopedChildRow<'a>>() + 2 * std::mem::size_of::<usize>();
        Ok(())
    }
}

struct MeteredChildVisitor<'p, 'a, F> { projection: &'p mut ChildRestoreProjection<'a>, charge: &'p mut F, copy_bytes: &'p mut usize }
impl<'a, F: FnMut(u64) -> bool> semio_framework_schema_composition::ChildRefVisitor<'a> for MeteredChildVisitor<'_, 'a, F> {
    type Error = MeteredChildRestoreError;
    fn step(&mut self) -> Result<(), Self::Error> {
        if !(self.charge)(1) { return Err(MeteredChildRestoreError::WorkDenied) }
        semio_framework_schema_composition::ChildRefVisitor::step(self.projection).map_err(MeteredChildRestoreError::from)?;
        *self.copy_bytes += std::mem::size_of::<usize>();
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: semio_framework_schema_composition::ChildRefFields<'a>) -> Result<(), Self::Error> {
        let work = 1 + CHILD_RESTORE_MAXIMUM_FIELD_BYTES * (2 * self.projection.slots.len() + 2 * self.projection.length + 10);
        if !(self.charge)(work as u64) { return Err(MeteredChildRestoreError::WorkDenied) }
        if self.projection.length == CHILD_RESTORE_MAXIMUM_REFERENCES { return Err(ChildRestoreProjectionError::ReferenceLimit.into()) }
        if !self.projection.slots.iter().any(|candidate| candidate.name == slot) { return Err(ChildRestoreProjectionError::InvalidSlot.into()) }
        if [fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset].iter().any(|field| field.len() > CHILD_RESTORE_MAXIMUM_FIELD_BYTES) {
            return Err(ChildRestoreProjectionError::InvalidReference.into());
        }
        semio_framework_schema_composition::ChildRefVisitor::child(self.projection, slot, fields).map_err(MeteredChildRestoreError::from)?;
        *self.copy_bytes += std::mem::size_of::<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>() + std::mem::size_of::<usize>();
        Ok(())
    }
}
