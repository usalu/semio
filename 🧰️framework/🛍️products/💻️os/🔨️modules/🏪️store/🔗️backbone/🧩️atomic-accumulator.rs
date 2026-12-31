//! 🧺️ Retains rows from one sealed edit while validating its provenance.

use super::reference_cursor::ReferenceCursor;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use semio_framework_value_paged_list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};
use semio_os_spr::{MutationEnvelope, StoredReference, atomic_group::{AtomicSealedSourceIdentity, VerifiedAtomicBackbone, is_atomic_backbone_tool, reborrowed_payload::ReborrowedAtomicPayload}, causal::{HistoryFoldIndex, HistoryFoldIndexInsert}};
use std::mem::size_of;

const MAXIMUM_ROWS: usize = 8192;
const MAXIMUM_ID: usize = 256;
/// 📚️ Immutable staged rows retained until their group owner retires.
pub type StagedAtomicRows = PagedList<MutationEnvelope, MAXIMUM_ROWS>;
type Rows = StagedAtomicRows;
type Index = HistoryFoldIndex<usize, ()>;
type Insert = HistoryFoldIndexInsert<usize, ()>;

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }

/// 🪪️ Exact host catalog operation whose immutable group owns its source.
#[derive(semio_framework_value::RetireOwned)]
pub struct AtomicCatalogOrigin {
    pub actor_generation: u64,
    pub plugin: String,
    pub instance: u32,
    pub pick: String,
    pub operation: u64,
    pub operation_generation: u64,
}

/// 🧺️ Owns its decoder and every staged row until complete verification or paid retirement.
pub struct AtomicGroupAccumulator {
    source: AtomicSealedSourceIdentity,
    binding: [u8; 32],
    origin: Option<AtomicCatalogOrigin>,
    document: [u8; MAXIMUM_ID],
    document_len: usize,
    actor: [u8; MAXIMUM_ID],
    actor_len: usize,
    schema: [u8; MAXIMUM_ID],
    schema_len: usize,
    payload: Option<ReborrowedAtomicPayload>,
    rows: Option<Rows>,
    index: Option<Index>,
    candidate: Option<MutationEnvelope>,
    reference: ReferenceCursor,
    header_checked: bool,
    insertion: Option<Insert>,
    insertion_ready: bool,
    complete: bool,
    closing: bool,
    retiring_origin: Option<ControlledRetirement<AtomicCatalogOrigin>>,
    retiring_candidate: Option<ControlledRetirement<MutationEnvelope>>,
    retiring_rows: Option<ControlledRetirement<Rows>>,
    retiring_index: Option<ControlledRetirement<Index>>,
}

impl AtomicGroupAccumulator {
    /// 🎟️ Takes the decoder only after paying for exact host binding and fixed-size authority.
    pub fn admit(payload: &mut Option<ReborrowedAtomicPayload>, origin: &mut Option<AtomicCatalogOrigin>, source: &VerifiedAtomicBackbone<'_>, binding: [u8; 32], document: &str, actor: &str, schema: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if payload.is_none() || [document, actor, schema].iter().any(|text| text.is_empty() || text.len() > MAXIMUM_ID) || origin.as_ref().is_some_and(|scope| scope.plugin.is_empty() || scope.pick.is_empty() || scope.plugin.capacity().checked_add(scope.pick.capacity()).is_none_or(|bytes| bytes > super::ATOMIC_MAILBOX_SCOPE_MAXIMUM_BYTES)) { return Err(invalid("invalid atomic host scope")); }
        let bytes = document.len() + actor.len() + schema.len();
        let demand = RetirementDemand { copy_bytes: size_of::<Self>() + bytes, depth: 1, ..Default::default() };
        let work = 1 + bytes as u64;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
        let mut document_bytes = [0; MAXIMUM_ID]; document_bytes[..document.len()].copy_from_slice(document.as_bytes());
        let mut actor_bytes = [0; MAXIMUM_ID]; actor_bytes[..actor.len()].copy_from_slice(actor.as_bytes());
        let mut schema_bytes = [0; MAXIMUM_ID]; schema_bytes[..schema.len()].copy_from_slice(schema.as_bytes());
        let owner = Self { source: source.sealed_identity(), binding, origin: origin.take(), document: document_bytes, document_len: document.len(), actor: actor_bytes, actor_len: actor.len(), schema: schema_bytes, schema_len: schema.len(), payload: payload.take(), rows: Some(Rows::default()), index: Some(Index::new()), candidate: None, reference: ReferenceCursor::default(), header_checked: false, insertion: None, insertion_ready: false, complete: false, closing: false, retiring_origin: None, retiring_candidate: None, retiring_rows: None, retiring_index: None };
        Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// ✅️ Borrows a complete staged group only after every row and end marker was checked.
    pub fn rows(&self) -> Option<&Rows> { if self.complete && !self.closing { self.rows.as_ref() } else { None } }
    pub fn edit_id_bytes(&self) -> Option<&[u8]> { if self.complete && !self.closing { self.payload.as_ref().map(ReborrowedAtomicPayload::edit_id_bytes) } else { None } }

    /// 📋️ Borrows the exact completed owner while its staged references are enumerated.
    pub fn references(&self) -> Option<AtomicGroupReferences<'_>> {
        self.rows().map(|_| AtomicGroupReferences { owner: self, row: 0, token: ReferenceCursor::default(), complete: false })
    }

    /// ⏭️ Advances one paid decode, reference, provenance or indexed-identity turn.
    pub fn step(&mut self, source: &VerifiedAtomicBackbone<'_>, binding: &[u8; 32], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closing || self.complete { return Err(invalid("atomic group is terminal")); }
        let base = size_of::<AtomicSealedSourceIdentity>() + size_of::<[u8; 32]>();
        let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_depth < 2 || grant.maximum_copy_bytes < base || !effect.performed(1)? { return Ok(None); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: base, ..Default::default() };
        if source.sealed_identity() != self.source || binding != &self.binding { return Err(invalid("atomic group binding changed").with_retained_progress(receipt)); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - base, maximum_depth: grant.maximum_depth - 1, ..grant };
        let result = self.step_inner(source, &mut effect.nested(child));
        match result {
            Ok(progress) => Ok(Some(receipt.checked_add(progress.unwrap_or_default())?)),
            Err(error) => { let progress = receipt.saturating_add(error.retained_progress()); Err(error.with_retained_progress(progress)) }
        }
    }

    fn step_inner(&mut self, source: &VerifiedAtomicBackbone<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.candidate.is_none() {
            let payload = self.payload.as_mut().ok_or_else(|| invalid("missing atomic decoder"))?;
            if payload.row_ready() { return payload.take_row(source, &mut self.candidate, effect); }
            if !payload.is_complete() { return payload.step(source, effect); }
            let rows = self.rows.as_ref().ok_or_else(|| invalid("missing atomic rows"))?;
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
            if rows.is_empty() { return Err(invalid("empty atomic group")); }
            self.complete = true;
            return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let row = self.candidate.as_ref().unwrap();
        if !self.header_checked {
            let text = row.mutation_id.0.len() + row.document_id.0.len() + row.actor.0.len() + row.diff.schema.0.len() +
                row.transaction.as_ref().map_or(0, |tx| tx.id.len() + tx.tool.len());
            let rows = self.rows.as_ref().unwrap();
            let first_work = if rows.is_empty() { 0 } else { rows.get_source_work_demand(0).map_err(ValueError::from)? };
            let first_depth = if rows.is_empty() { 0 } else { rows.next_get_depth_demand(0).map_err(ValueError::from)? };
            let demand = RetirementDemand { copy_bytes: size_of::<MutationEnvelope>() + size_of::<bool>() + text, depth: first_depth + 2, ..Default::default() };
            let work = 1 + first_work + 4 * text as u64;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let Some(tx) = row.transaction.as_ref() else { return Err(invalid("missing atomic transaction").with_retained_progress(receipt)); };
            let valid = !row.mutation_id.0.is_empty() && row.document_id.0.as_bytes() == &self.document[..self.document_len] &&
                row.actor.0.as_bytes() == &self.actor[..self.actor_len] && row.diff.schema.0.as_bytes() == &self.schema[..self.schema_len] &&
                !semio_os_spr::is_history_transition(row) && !tx.id.is_empty() && is_atomic_backbone_tool(&tx.tool) &&
                rows.first().is_none_or(|first| first.actor == row.actor && first.transaction.as_ref() == Some(tx));
            if !valid { return Err(invalid("atomic row provenance differs").with_retained_progress(receipt)); }
            self.header_checked = true;
            return Ok(Some(receipt));
        }
        if let Some(line) = row.references.as_deref() {
            if !self.reference.is_finished() { return self.reference.step(line, effect).map(|result| result.map(|(_, progress)| progress)); }
        }
        let rows = self.rows.as_mut().unwrap();
        if !rows.has_reserved_slot() {
            return match rows.reserve_one_funded(effect).result {
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(Some(progress)),
                Ok(PagedListReservationOutcome::Denied) => Ok(None),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                    Err(ValueError::from(error.refusal()).with_retained_progress(receipt))
                }
            };
        }
        if self.insertion.is_none() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Insert>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
            self.insertion = Some(Insert::new(rows.len(), ()));
            return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let insertion = self.insertion.as_mut().unwrap();
        let index = self.index.as_mut().unwrap();
        if !self.insertion_ready {
            let grant = effect.grant();
            let depth = rows.len().checked_sub(1).map(|i| rows.next_get_depth_demand(i)).transpose().map_err(ValueError::from)?.unwrap_or(0) + 2;
            if grant.maximum_depth < depth { return Ok(None); }
            let remaining = effect.remaining_work_units()?;
            let state_bytes = size_of::<bool>();
            let bytes = grant.maximum_copy_bytes.saturating_sub(state_bytes).min(2048).min(usize::try_from(remaining.saturating_sub(2)).unwrap_or(usize::MAX));
            if bytes == 0 || !effect.performed(2 + bytes as u64)? { return Ok(None); }
            let child = RetainedCloneGrant { maximum_copy_bytes: bytes, ..grant };
            let candidate_id = row.mutation_id.0.as_str();
            let len = rows.len();
            let (ready, mut receipt) = insertion.step_controlled(index, child, |left, right, position, grant| {
                let id = |ordinal: usize| -> Result<&str, ValueError> {
                    if ordinal == len { Ok(candidate_id) } else { rows.get(ordinal).map(|row| row.mutation_id.0.as_str()).ok_or_else(|| invalid("atomic identity index lost its row")) }
                };
                Insert::compare_original_text(id(*left)?, id(*right)?, position, grant)
            })?;
            receipt.copied_bytes += state_bytes;
            receipt.copied_items = receipt.copied_items.max(1);
            if ready && insertion.matching_slot().is_some() { return Err(invalid("duplicate atomic identity").with_retained_progress(receipt)); }
            self.insertion_ready = ready;
            return Ok(Some(receipt));
        }
        if !insertion.terminal_is_empty() {
            let demand = insertion.commit_copy_byte_demand(index)?;
            if effect.grant().maximum_copy_bytes < demand || effect.remaining_work_units()? < 1 + demand as u64 || !effect.performed(1 + demand as u64)? { return Ok(None); }
            let (slot, receipt) = insertion.commit_controlled(index, effect.grant(), |value| value)?;
            if slot.is_none() { return Ok(None); }
            return Ok(Some(receipt));
        }
        let state_bytes = size_of::<Option<Insert>>() + 2 * size_of::<bool>() + size_of::<ReferenceCursor>();
        let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_depth < 2 || grant.maximum_copy_bytes < state_bytes || !effect.performed(1)? { return Ok(None); }
        let state = RetainedCloneProgress { copied_items: 1, copied_bytes: state_bytes, ..Default::default() };
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - state_bytes, maximum_depth: grant.maximum_depth - 1, ..grant };
        let result = rows.push_reserved_effect(&mut self.candidate, &mut effect.nested(child));
        let progress = result.result.map_err(|error| { let receipt = state.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })?.progress();
        if self.candidate.is_none() { self.insertion = None; self.insertion_ready = false; self.header_checked = false; self.reference = ReferenceCursor::default(); }
        Ok(Some(state.checked_add(progress)?))
    }

    /// ♻️ Closes the decoder, pending row, identity index and rows in paid turns.
    pub fn close(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.closing = true;
        if let Some(payload) = self.payload.as_mut() { if !payload.terminal_is_empty() { return payload.close(body, effect); } }
        if let Some(owner) = self.retiring_origin.as_mut() { if !owner.terminal_is_empty() { return owner.step(body, effect); } }
        if let Some(owner) = self.retiring_candidate.as_mut() { if !owner.terminal_is_empty() { return owner.step(body, effect); } }
        if let Some(owner) = self.retiring_index.as_mut() { if !owner.terminal_is_empty() { return owner.step(body, effect); } }
        if let Some(owner) = self.retiring_rows.as_mut() { if !owner.terminal_is_empty() { return owner.step(body, effect); } }
        let result = self.close_next(effect).map(RetainedCloneStep::Progress).map_err(Into::into);
        RetirementPollExit::settle(effect, result)
    }

    fn close_next(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        if self.payload.is_some() { self.payload = None; }
        else if self.retiring_origin.is_some() { self.retiring_origin = None; }
        else if self.origin.is_some() { self.retiring_origin = self.origin.take().map(ControlledRetirement::retain); }
        else if self.retiring_candidate.is_some() { self.retiring_candidate = None; }
        else if self.candidate.is_some() { self.retiring_candidate = self.candidate.take().map(ControlledRetirement::retain); }
        else if self.insertion.is_some() { self.insertion = None; }
        else if self.retiring_index.is_some() { self.retiring_index = None; }
        else if self.index.is_some() { self.retiring_index = self.index.take().map(ControlledRetirement::retain); }
        else if self.retiring_rows.is_some() { self.retiring_rows = None; }
        else if self.rows.is_some() { self.retiring_rows = self.rows.take().map(ControlledRetirement::retain); }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn terminal_is_empty(&self) -> bool { self.payload.is_none() && self.origin.is_none() && self.retiring_origin.is_none() && self.candidate.is_none() && self.insertion.is_none() && self.index.is_none() && self.rows.is_none() && self.retiring_candidate.is_none() && self.retiring_index.is_none() && self.retiring_rows.is_none() }
}

impl Drop for AtomicGroupAccumulator {
    fn drop(&mut self) { assert!(self.terminal_is_empty() || std::thread::panicking(), "atomic group still owns staged data"); }
}

/// 🔐️ One opaque reference loan minted from a completed group and its exact original operation.
pub struct AtomicGroupReference<'a> {
    owner: &'a AtomicGroupAccumulator,
    mutation_id: &'a str,
    reference: StoredReference,
}

impl AtomicGroupReference<'_> {
    pub fn origin(&self) -> Option<&AtomicCatalogOrigin> { self.owner.origin.as_ref() }
    pub fn reference(&self) -> StoredReference { self.reference }
    pub fn mutation_id(&self) -> &str { self.mutation_id }
    pub fn binding(&self) -> [u8; 32] { self.owner.binding }
    pub fn source_identity(&self) -> AtomicSealedSourceIdentity { self.owner.source }
    pub fn document(&self) -> &str { std::str::from_utf8(&self.owner.document[..self.owner.document_len]).expect("host document was valid UTF-8") }
    pub fn edit_id(&self) -> &[u8] { self.owner.edit_id_bytes().expect("group loan keeps its completed owner") }
}

/// 📋️ Enumerates one original row or reference token per paid turn.
pub struct AtomicGroupReferences<'a> {
    owner: &'a AtomicGroupAccumulator,
    row: usize,
    token: ReferenceCursor,
    complete: bool,
}

impl<'a> AtomicGroupReferences<'a> {
    pub fn is_complete(&self) -> bool { self.complete }

    /// 🫴️ Produces an opaque reference loan only from the retained completed group.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<AtomicGroupReference<'a>>, RetainedCloneProgress)>, ValueError> {
        if self.complete { return Ok(None); }
        let owner: &'a AtomicGroupAccumulator = self.owner;
        let rows = owner.rows.as_ref().ok_or_else(|| invalid("missing staged rows"))?;
        let grant = effect.grant();
        let base = size_of::<Self>() + size_of::<AtomicGroupReference<'_>>();
        if self.row >= rows.len() {
            let demand = RetirementDemand { copy_bytes: base, depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(None); }
            self.complete = true;
            return Ok(Some((None, RetainedCloneProgress { copied_items: 1, copied_bytes: base, ..Default::default() })));
        }
        let depth = rows.next_get_depth_demand(self.row).map_err(ValueError::from)? + 2;
        let work = rows.get_source_work_demand(self.row).map_err(ValueError::from)? + 1;
        let demand = RetirementDemand { copy_bytes: base, depth, ..Default::default() };
        if grant.maximum_items < 2 || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: base, ..Default::default() };
        let row = rows.get(self.row).ok_or_else(|| invalid("staged reference row changed").with_retained_progress(receipt))?;
        if let Some(line) = row.references.as_deref() {
            if !self.token.is_finished() {
                let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - base, maximum_depth: grant.maximum_depth - 1, ..grant };
                let result = self.token.step(line, &mut effect.nested(child));
                return match result {
                    Ok(Some((reference, progress))) => Ok(Some((Some(AtomicGroupReference { owner, mutation_id: row.mutation_id.0.as_str(), reference }), receipt.checked_add(progress)?))),
                    Ok(None) => Ok(Some((None, receipt))),
                    Err(error) => { let progress = receipt.saturating_add(error.retained_progress()); Err(error.with_retained_progress(progress)) }
                };
            }
        }
        self.row += 1;
        self.token = ReferenceCursor::default();
        Ok(Some((None, receipt)))
    }
}

#[cfg(test)]
#[path = "🧪️atomic-accumulator.rs"]
mod tests;
