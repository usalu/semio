//! 🧺️ Incrementally decodes staged causal rows by reborrowing the same sealed source.

use super::{AtomicSealedSourceIdentity, VerifiedAtomicBackbone, PREPARED_ATOMIC_EDIT_TAG};
use crate::binary::retained::RetainedCausalBatchReceiver;
use semio_framework_replication_wire_core::{OriginalWireSourceIdentity, RetainedWireByteSource};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

const MAX_ID: usize = super::super::DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES;
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

struct PayloadView<'s, 'a> { source: &'s VerifiedAtomicBackbone<'a>, start: usize }
impl RetainedWireByteSource for PayloadView<'_, '_> {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity {
        let source = self.source.original_source_identity();
        OriginalWireSourceIdentity { address: source.address, extent: source.extent - self.start, range_start: source.range_start + self.start, authority: source.authority }
    }
    fn byte_at(&self, index: usize) -> Option<u8> {
        if index >= self.original_source_identity().extent { return None; }
        RetainedWireByteSource::byte_at(self.source, self.start + index)
    }
}

/// 📥️ Holds a partially decoded batch; yielded rows are staged, never a verified group.
pub struct ReborrowedAtomicPayload {
    source: AtomicSealedSourceIdentity,
    start: usize,
    edit: [u8; MAX_ID],
    edit_len: usize,
    receiver: Option<RetainedCausalBatchReceiver>,
    retiring: Option<ControlledRetirement<RetainedCausalBatchReceiver>>,
}

impl ReborrowedAtomicPayload {
    /// 🎟️ Pays a bounded prefix scan and admits the exact sealed source identity.
    pub fn admit(source: &VerifiedAtomicBackbone<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>() + MAX_ID, depth: 1, ..Default::default() };
        let work = (MAX_ID as u64) * 2 + 16;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
        for (index, expected) in PREPARED_ATOMIC_EDIT_TAG.iter().enumerate() {
            if RetainedWireByteSource::byte_at(source, index) != Some(*expected) { return Err(invalid("foreign prepared atomic tag")); }
        }
        let mut position = PREPARED_ATOMIC_EDIT_TAG.len();
        let first = RetainedWireByteSource::byte_at(source, position).ok_or_else(|| invalid("missing atomic identity length"))?;
        position += 1;
        let mut length = usize::from(first & 127);
        if first & 128 != 0 {
            let second = RetainedWireByteSource::byte_at(source, position).ok_or_else(|| invalid("truncated atomic identity length"))?;
            position += 1;
            if second == 0 || second & 128 != 0 { return Err(invalid("noncanonical atomic identity length")); }
            length += usize::from(second) * 128;
        }
        if length == 0 || length > MAX_ID || position.checked_add(length).is_none_or(|end| end >= source.original_source_identity().extent) {
            return Err(invalid("atomic identity extent"));
        }
        let mut edit = [0; MAX_ID];
        for byte in &mut edit[..length] {
            *byte = RetainedWireByteSource::byte_at(source, position).ok_or_else(|| invalid("truncated atomic identity"))?;
            position += 1;
        }
        std::str::from_utf8(&edit[..length]).map_err(|_| invalid("atomic identity is not UTF-8"))?;
        let view = PayloadView { source, start: position };
        let receiver = RetainedCausalBatchReceiver::new(&view)?;
        let owner = Self { source: source.sealed_identity(), start: position, edit, edit_len: length, receiver: Some(receiver), retiring: None };
        Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    pub fn edit_id_bytes(&self) -> &[u8] { &self.edit[..self.edit_len] }
    pub fn is_complete(&self) -> bool { self.receiver.as_ref().is_some_and(RetainedCausalBatchReceiver::is_complete) }
    pub fn row_ready(&self) -> bool { self.receiver.as_ref().is_some_and(RetainedCausalBatchReceiver::row_ready) }

    /// ⏭️ Advances one paid field without publishing an incomplete edit.
    pub fn step(&mut self, source: &VerifiedAtomicBackbone<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.drive(source, None, effect)
    }

    /// 🫴️ Transfers one staged row only to the caller's retained group owner.
    pub fn take_row(&mut self, source: &VerifiedAtomicBackbone<'_>, row: &mut Option<crate::MutationEnvelope>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.drive(source, Some(row), effect)
    }

    fn drive(&mut self, source: &VerifiedAtomicBackbone<'_>, row: Option<&mut Option<crate::MutationEnvelope>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let grant = effect.grant();
        let identity_bytes = size_of::<AtomicSealedSourceIdentity>();
        if grant.maximum_items < 2 || grant.maximum_depth < 2 || grant.maximum_copy_bytes < identity_bytes { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let identity = RetainedCloneProgress { copied_items: 1, copied_bytes: identity_bytes, ..Default::default() };
        if source.sealed_identity() != self.source { return Err(invalid("atomic payload source changed").with_retained_progress(identity)); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - identity_bytes, maximum_depth: grant.maximum_depth - 1, ..grant };
        let receiver = self.receiver.as_mut().ok_or_else(|| invalid("atomic payload is closing").with_retained_progress(identity))?;
        let view = PayloadView { source, start: self.start };
        let remaining = effect.remaining_work_units().map_err(|error| error.with_retained_progress(identity))?;
        let base = if row.is_some() { 1 } else { receiver.next_turn_work() };
        let body = child.maximum_copy_bytes.min(usize::try_from(remaining.saturating_sub(base.saturating_add(12))).unwrap_or(usize::MAX));
        let demand = receiver.next_turn_demand(&view, body).map_err(|error| error.with_retained_progress(identity))?;
        let child = RetainedCloneGrant { maximum_copy_bytes: body, ..child };
        let work = base.saturating_add(12).saturating_add(demand.copy_bytes as u64);
        if !retained_clone_grant_admits(child, demand) || remaining < work || !effect.performed(work).map_err(|error| error.with_retained_progress(identity))? { return Ok(Some(identity)); }
        let child_result = if let Some(row) = row { receiver.take_row(&view, row, child, work) } else { receiver.step(&view, child, work) };
        let progress = child_result.map_err(|error| { let receipt = identity.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })?.unwrap_or_default();
        Ok(Some(identity.checked_add(progress)?))
    }

    pub fn terminal_is_empty(&self) -> bool { self.receiver.is_none() && self.retiring.is_none() }

    /// ♻️ Cancels and retires the actual partial row receiver under bounded turns.
    pub fn close(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if let Some(retiring) = self.retiring.as_mut() { if !retiring.terminal_is_empty() { return retiring.step(body, effect); } }
        let result = self.close_next(effect).map(RetainedCloneStep::Progress).map_err(Into::into);
        RetirementPollExit::settle(effect, result)
    }

    fn close_next(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<RetainedCausalBatchReceiver>>() + size_of::<Option<ControlledRetirement<RetainedCausalBatchReceiver>>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        if self.retiring.is_some() { self.retiring = None; }
        else {
            let mut receiver = self.receiver.take().expect("atomic receiver remains owned");
            receiver.cancel();
            match ControlledRetirement::new(receiver) { Ok(owner) => self.retiring = Some(owner), Err((error, original)) => { self.receiver = Some(original); return Err(error); } }
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

impl Drop for ReborrowedAtomicPayload {
    fn drop(&mut self) { assert!(self.terminal_is_empty() || std::thread::panicking(), "atomic staged row decoder still owns a receiver"); }
}
