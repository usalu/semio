//! 🌳️ Source-bound canonical glTF document with selected buffer projections.
use crate::standards::v2_0::subsets::any::schema::snapshot_root::{GltfSnapshot, retained_uri::RetainedBufferList};
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfBufferView;
use super::retained_buffer_view::BufferViewNode;
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree as Tree, retained_alias, retained_alias_demand, retained_alias_work_demand};
use semio_framework_value::{PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedOwnedProjection}};
use std::mem::size_of;

fn refusal(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 🪟️ Completed source-bound view owners under one promoted primary.
#[derive(semio_framework_value::RetireOwned)]
pub struct RetainedViewList {
    source: (u64, usize, usize, usize),
    primary: usize,
    total: usize,
    items: PagedList<BufferViewNode, {usize::MAX}>,
}
impl RetainedViewList {
    /// 📥️ Binds a view list to the selected original snapshot and promoted buffer.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, primary: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        let snapshot = source.get();
        if primary == 0 || primary >= snapshot.document.buffers.len() || snapshot.buffers.get(primary).is_none_or(Vec::is_empty) { return Err(refusal("invalid glTF view permutation")); }
        Ok(Some((Self { source: source.reference_identity(), primary, total: snapshot.document.buffer_views.len(), items: PagedList::empty() }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
    pub fn next_ordinal(&self) -> Option<usize> { (self.items.len() < self.total).then_some(self.items.len()) }
    pub fn is_complete(&self) -> bool { self.items.len() == self.total }
    /// ⏭️ Reserves one page or moves one exact source-checked view per paid turn.
    pub fn append(&mut self, source: RetainedCloneRef<'_, GltfSnapshot>, ordinal: usize, input: &mut Option<BufferViewNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source.reference_identity() { return Err(refusal("glTF view list source changed")); }
        if self.next_ordinal() != Some(ordinal) { return Err(refusal("glTF view list ordinal changed")); }
        if input.is_none() { return Err(refusal("glTF view list donor is absent")); }
        if !self.items.has_reserved_slot() {
            return match self.items.reserve_one_funded(effect).result {
                Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
        }
        let projection = RetainedCloneRef::<GltfSnapshot>::projection_demand::<GltfBufferView>();
        let projection_work = RetainedCloneRef::<GltfSnapshot>::projection_work_demand(1)?;
        let placement_work = self.items.push_reserved_source_work_demand().map_err(ValueError::from)?;
        let mut demand = self.items.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(projection.copy_bytes).ok_or_else(|| refusal("glTF view append demand overflow"))?;
        demand.depth = demand.depth.max(projection.depth);
        let work = projection_work.checked_add(placement_work).ok_or_else(|| refusal("glTF view append work overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(projection_work)? { return Ok(Default::default()); }
        let turn = source.project_paid(ordinal, 1, projection_work, effect.grant(), |snapshot| {
            let result = snapshot.document.buffer_views.get(ordinal).ok_or_else(|| refusal("glTF view ordinal is absent"));
            RetainedWorkOutcome { result, work: 1 }
        });
        if turn.work != u128::from(projection_work) { return Err(refusal("glTF view projection work changed")); }
        let (view, projected) = turn.result?.ok_or_else(|| refusal("glTF view projection lost its grant"))?;
        if !input.as_ref().expect("checked donor").matches_selection(view, self.primary) { return Err(refusal("glTF view donor source or permutation changed")); }
        let mut progress = self.items.push_reserved_effect(input, effect).result?.progress();
        progress.copied_bytes = progress.copied_bytes.checked_add(projected.copied_bytes).expect("preflighted glTF view projection");
        Ok(progress)
    }
    fn matches_selection(&self, source: RetainedCloneRef<'_, GltfSnapshot>, primary: usize) -> bool {
        self.source == source.reference_identity() && self.primary == primary && self.is_complete()
    }
}
impl Tree for RetainedViewList {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> {
        if !self.is_complete() { return Err(refusal("glTF view list is incomplete")); }
        Ok(Node::Array(self.total))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> {
        if !self.is_complete() { return Err(refusal("glTF view list is incomplete")); }
        self.items.get(ordinal).map(|view| view as &dyn Tree).ok_or_else(|| refusal("glTF view ordinal is absent"))
    }
}

/// 🌳️ Canonical document borrowing all unmodified children from one original snapshot.
#[derive(semio_framework_value::RetireOwned)]
pub struct RetainedDocumentRoot {
    original: RetainedOwnedProjection<GltfSnapshot>,
    buffers: RetainedBufferList,
    views: Option<RetainedViewList>,
}
impl RetainedDocumentRoot {
    /// 📥️ Transfers only completed owners whose original source and selected permutation agree.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, glb: bool, primary: Option<usize>, buffers: &mut Option<RetainedBufferList>, views: &mut Option<RetainedViewList>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<Self>() - size_of::<RetainedOwnedProjection<GltfSnapshot>>();
        let donors = size_of::<Option<RetainedBufferList>>() + size_of::<Option<RetainedViewList>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).and_then(|v| v.checked_add(donors)).ok_or_else(|| refusal("glTF document demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < retained_alias_work_demand(source)?.saturating_add(1) { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        if !buffers.as_ref().is_some_and(|buffer| buffer.matches_selection(source, glb, primary)) { return Err(refusal("glTF document buffer owner changed")); }
        match (primary, views.as_ref()) {
            (None, None) => {}
            (Some(index), Some(views)) if glb && views.matches_selection(source, index) => {}
            _ => return Err(refusal("glTF document view owner changed")),
        }
        let Some((original, mut progress)) = retained_alias(source, effect)? else { return Ok(None); };
        progress.copied_bytes = progress.copied_bytes.checked_add(state + donors).expect("preflighted document owner");
        Ok(Some((Self { original, buffers: buffers.take().expect("checked buffer owner"), views: views.take() }, progress)))
    }
}
impl Tree for RetainedDocumentRoot {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> {
        let source = self.original.borrow()?;
        source.get().document.canonical_tree_node()
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> {
        let source = self.original.borrow()?;
        source.get().document.canonical_tree_key(ordinal)
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> {
        let source = self.original.borrow()?;
        let document = &source.get().document;
        match document.canonical_tree_key(ordinal)? {
            Text::Contiguous("buffers") => Ok(&self.buffers),
            Text::Contiguous("bufferViews") if self.views.is_some() => Ok(self.views.as_ref().expect("checked view owner")),
            Text::Contiguous(_) => document.canonical_tree_child(ordinal),
            _ => Err(refusal("glTF document canonical key is not contiguous")),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/document-root.rs"]
mod tests;
