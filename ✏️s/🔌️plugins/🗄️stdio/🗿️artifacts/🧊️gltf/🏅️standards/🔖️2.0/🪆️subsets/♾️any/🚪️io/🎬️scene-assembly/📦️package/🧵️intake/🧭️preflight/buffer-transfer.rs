//! 📦️ Delivers one resolved original sidecar directly to its controlled buffer owner.
use super::{Files, ResourceSlot, PackageMemberRangeCopy, SourcePackage, StableSource, invalid, perform, perform_with_grant};
use super::super::super::PackageSnapshotInput;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[derive(Default)]
pub(super) struct BufferTransfer {
    copy: Option<PackageMemberRangeCopy>,
    length: usize,
}

fn budget_refusal() -> ValueError {
    ValueError::literal(ValueRefusalKind::OwnershipLimit, "the archived buffer exceeds the remaining resource limit")
}

impl BufferTransfer {
    pub(super) fn empty(&self) -> bool { self.copy.as_ref().is_none_or(PackageMemberRangeCopy::terminal_is_empty) }

    pub(super) fn handed_off(&self) -> bool { self.copy.as_ref().is_some_and(PackageMemberRangeCopy::terminal_is_empty) }

    fn begin(
        &mut self, snapshot: &PackageSnapshotInput, member: usize, limit: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (lookup, traversal) = snapshot.member_demand(member)?;
        let (birth, birth_work) = PackageMemberRangeCopy::birth_demand();
        let metadata = std::mem::size_of::<usize>();
        let demand = RetirementDemand { copy_bytes: lookup.copy_bytes + birth.copy_bytes + metadata, ..lookup };
        if effect.grant().maximum_items < 3 || !effect.funds(demand, traversal + birth_work + 1)? { return Ok(None); }
        let Some((progress, body)) = snapshot.member(member, effect)? else { return Ok(None); };
        let length = body.len();
        if length > limit { return Err(budget_refusal().with_retained_progress(progress)); }
        if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
            return Err(invalid("archived buffer extent exceeded Work").with_retained_progress(progress));
        }
        let Some((copy, born)) = PackageMemberRangeCopy::new(member, 0..length, 4096, effect)
            .map_err(|error| {
                let receipt = progress.saturating_add(error.retained_progress());
                error.with_retained_progress(receipt)
            })?
        else { return Ok(Some(progress)); };
        self.copy = Some(copy);
        self.length = length;
        progress.checked_add(born)?.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() }).map(Some)
    }

    pub(super) fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        self.copy.as_ref().ok_or_else(|| invalid("archived buffer copy is absent"))?.next_close_demand()
    }

    pub(super) fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let copy = self.copy.as_mut().ok_or_else(|| invalid("archived buffer copy is absent"))?;
        if copy.is_closing() { copy.close(effect) } else { copy.begin_close(effect) }
    }
}

impl SourcePackage {
    /// 🫴️ Copies the confirmed original member within capacity, then transfers its allocation.
    pub(in super::super) fn advance_original_buffer(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        limit: usize, output: &mut ControlledRetirement<Vec<u8>>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        let member = self.wire.resource_lookup.confirmed(document, ResourceSlot::Buffer(ordinal))?
            .ok_or_else(|| invalid("the resolved archive member is absent"))?;
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let transfer = &mut self.wire.resource_lookup.transfer;
        let slot = output.original_slot_mut().ok_or_else(|| invalid("archived buffer receiver is closing"))?;
        if slot.is_some() { return Err(invalid("archived buffer receiver is occupied").into()); }
        if transfer.handed_off() { return Err(invalid("archived buffer was already transferred").into()); }
        let Some(copy) = transfer.copy.as_mut() else {
            perform(cx, |effect| transfer.begin(snapshot, member, limit, effect))?;
            return Ok(false);
        };
        if transfer.length > limit { return Err(budget_refusal().into()); }
        if copy.ready() { return perform(cx, |effect| copy.handoff_buffer(slot, effect)); }
        let mut grant = cx.retained_grant();
        grant.maximum_capacity_bytes = grant.maximum_capacity_bytes.min(limit);
        perform_with_grant(cx, grant, |effect| copy.advance(snapshot, effect))?;
        Ok(false)
    }

}
