//! 🏠️ Commit host: the fixed host slot operations of one retained Map publication. See [`super`].

use super::*;

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedMapCommitHostV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub fn phase(&self) -> Option<DurableOwnedThreeStoreCommitPhaseV1> {
        self.operation.as_ref().and_then(DurableOwnedMapCommitOperationV1::phase)
    }

    pub fn capture_snapshot(&self) -> Result<DurableOwnedThreeStoreSnapshotV1<ParentP, DrawingP, ValueP>, DurableOwnedGroupDecisionError> {
        self.operation.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?.capture_snapshot()
    }

    pub fn cancel(&mut self) -> bool {
        self.operation.as_mut().is_some_and(DurableOwnedMapCommitOperationV1::cancel)
    }

    pub fn acknowledge(&mut self) -> bool {
        self.operation.as_mut().is_some_and(DurableOwnedMapCommitOperationV1::acknowledge_retained)
    }

    /// 📏️ Quotes the paid acknowledgement and resident original receipt destination.
    pub fn acknowledgement_handoff_demand() -> semio_framework_value::RetirementDemand {
        DurableOwnedThreeStoreCommitV1::<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>::acknowledgement_handoff_demand()
    }

    /// ✅️ Acknowledges the exact capability and writes its original receipt before settlement.
    pub fn acknowledge_handoff_into(&mut self, handoff: &mut Option<DurableOwnedGroupJournalReceiptHandoffV1>, output: &mut Option<DurableOwnedGroupJournalReceiptV1>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        let Some(coordinator) = self.operation.as_mut().and_then(|operation| operation.coordinator.as_mut()) else { return Ok(None); };
        coordinator.acknowledge_handoff_into(handoff, output, effect)
    }

    /// 📏️ Quotes the exact original acknowledgement receipt move and retained stamp.
    pub fn acknowledgement_receipt_handoff_demand() -> semio_framework_value::RetirementDemand {
        DurableOwnedThreeStoreCommitV1::<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>::acknowledgement_receipt_handoff_demand()
    }

    /// ⏱️ Quotes original identity reservation and receipt transfer.
    pub fn acknowledgement_receipt_handoff_work() -> u64 { 2 }

    /// 👁️ Borrows the host's exact original acknowledgement receipt.
    pub fn acknowledgement_receipt(&self) -> Option<&DurableOwnedGroupJournalReceiptV1> {
        self.operation.as_ref()?.coordinator.as_ref()?.acknowledgement_receipt()
    }

    /// 🧾️ Transfers the original receipt to an empty resident caller slot under the original effect.
    pub fn take_acknowledgement_receipt_into(&mut self, output: &mut Option<DurableOwnedGroupJournalReceiptHandoffV1>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        let Some(coordinator) = self.operation.as_mut().and_then(|operation| operation.coordinator.as_mut()) else { return Ok(None); };
        coordinator.take_acknowledgement_receipt_into(output, effect)
    }

    pub fn advance(&mut self, grant: semio_os_store_one_item::ArtifactStoreOneItemGrant, receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedGroupDecisionError> {
        self.operation.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?.advance(grant, receiving)
    }

    pub fn take_terminal_owners(&mut self) -> Option<DurableOwnedMapCommitOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        let owners = self.operation.as_mut()?.take_terminal_owners()?;
        drop(self.operation.take().expect("terminal Map host retains its empty operation slot"));
        Some(owners)
    }

    /// 📏️ Quotes the inline transfer of the four original terminal owners into a resident slot.
    pub fn terminal_owners_handoff_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<DurableOwnedMapCommitOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>() + size_of::<Option<DurableOwnedMapCommitOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>>(), depth: 1, ..Default::default() }
    }

    /// 🧳️ Writes all exact terminal owners before the original Construction post can settle.
    pub fn take_terminal_owners_into(
        &mut self,
        output: &mut Option<DurableOwnedMapCommitOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if output.is_some() { return Err(semio_framework_value::ValueError::invariant("terminal Map host output remains occupied")); }
        let Some(operation) = self.operation.as_ref() else { return Ok(None); };
        if !operation.coordinator.as_ref().is_some_and(DurableOwnedThreeStoreCommitV1::terminal_is_empty) || operation.parent.is_none() || operation.drawing.is_none() || operation.value.is_none() || operation.sink.is_none() { return Ok(None); }
        let demand = Self::terminal_owners_handoff_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        *output = Some(self.take_terminal_owners().ok_or_else(|| semio_framework_value::ValueError::invariant("terminal Map host changed during funded handoff"))?);
        Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.operation.is_none()
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> Drop for DurableOwnedMapCommitHostV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    fn drop(&mut self) {
        assert!(std::thread::panicking() || (self.operation.is_none()), "retained Map host reached Drop before exact terminal owner handoff");
    }
}
