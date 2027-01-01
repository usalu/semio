//! 📥️ A fixed caller-owned copy paid by the real originating shard recipient.
use super::*;

/// 🧳️ Holds one bounded copy and its exact original Source binding.
pub(crate) struct OriginRangeCopy {
    root: RetainedTurnInput,
    input: RetainedTurnInput,
    sequence: u64,
    stamp: RangeStamp,
    bytes: [u8; RANGE_SOURCE_BYTES],
    offset: usize,
    progress: RetainedCloneProgress,
    work: u64,
    failed: bool,
}

impl OriginRangeCopy {
    /// 📄️ Borrows only a completely copied, successfully recorded local destination.
    pub(super) fn bytes(&self) -> Option<&[u8; RANGE_SOURCE_BYTES]> {
        (!self.failed && self.offset == RANGE_SOURCE_BYTES).then_some(&self.bytes)
    }
    /// 📏️ Reads the next offset of the bounded destination.
    pub(super) fn copied_len(&self) -> usize { self.offset }
}

/// 🧾️ Actual Source-recipient work for the local destination, with no pool acceptance.
pub(crate) struct OriginRangeCopyReceipt { root: RetainedTurnInput, input: RetainedTurnInput, sequence: u64, stamp: RangeStamp, progress: RetainedCloneProgress, work: u64, complete: bool }
impl OriginRangeCopyReceipt {
    /// 📊️ Reads the conserved local physical and work deltas.
    pub(super) fn amounts(&self) -> (RetainedCloneProgress, u64) { (self.progress, self.work) }
    /// ✅️ Distinguishes a completed local copy from cleanup after refusal or cancellation.
    pub(super) fn is_complete(&self) -> bool { self.complete }
}

impl OriginalShardEvent {
    /// 📥️ Incorporates only a complete local copy receipt from this exact held Source.
    pub(crate) fn record_origin_copy(&mut self, receipt: &OriginRangeCopyReceipt, packet: &mut super::super::super::ShardOutcome) -> Result<(), ValueError> {
        let capture = self.range.as_mut().ok_or_else(|| mesh_refusal("originating range capture is absent"))?;
        if !receipt.complete || capture.local_copy_recorded || self.input.issued_input() != Some(&receipt.root) || capture.phase != RangePhase::Sent || capture.input != receipt.input || capture.sequence != receipt.sequence || capture.stamp != receipt.stamp { return Err(mesh_refusal("originating range copy receipt belongs to a different Source")); }
        let super::super::super::ShardOutcome::OriginalRange { input, retained_policy, work_fuel, deadline_us, receiving_sequence, source_spent, source_work_units_spent, bytes, .. } = packet else { return Err(mesh_refusal("originating range packet differs")); };
        if *input != capture.input || *receiving_sequence != capture.sequence || *source_spent != capture.spent || *source_work_units_spent != capture.work || *deadline_us != capture.deadline_us || *bytes != capture.bytes { return Err(mesh_refusal("originating range packet no longer matches its Source")); }
        let spent = capture.spent.checked_add(receipt.progress)?;
        let work = capture.work.checked_add(receipt.work).ok_or_else(|| mesh_refusal("originating range copy receipt work overflow"))?;
        let mut policy = mesh_remaining(capture.policy, spent)?;
        policy.maximum_items = policy.maximum_items.checked_sub(1).ok_or_else(|| mesh_refusal("originating range item reserve is absent"))?;
        policy.maximum_copy_bytes = policy.maximum_copy_bytes.checked_sub(std::mem::size_of::<Option<RangeCapture>>()).ok_or_else(|| mesh_refusal("originating range copy reserve is absent"))?;
        let fuel = capture.fuel.checked_sub(work).and_then(|remaining| remaining.checked_sub(1)).ok_or_else(|| mesh_refusal("originating range work reserve is absent"))?;
        capture.spent = spent; capture.work = work; capture.local_copy_recorded = true;
        *source_spent = spent; *source_work_units_spent = work; *retained_policy = policy; *work_fuel = fuel;
        Ok(())
    }
}

impl OriginRangeRecipient<'_> {
    /// 📏️ Quotes the complete bounded local copy, including destination birth and close.
    pub(crate) fn full_copy_is_funded(&self) -> Result<bool, ValueError> {
        let copy_bytes = std::mem::size_of::<Option<OriginRangeCopy>>().checked_mul(2).and_then(|bytes| bytes.checked_add(std::mem::size_of::<Option<OriginRangeCopyReceipt>>())).and_then(|bytes| bytes.checked_add(RANGE_SOURCE_BYTES)).ok_or_else(|| mesh_refusal("originating range copy quote overflow"))?;
        let progress = RetainedCloneProgress { copied_items: 6, copied_bytes: copy_bytes, ..Default::default() };
        Ok(progress.fits(self.remaining_grant()?) && self.remaining_fuel()? >= 317)
    }

    /// 🌱️ Publishes one fixed destination only after the actual issued recipient can fund it.
    pub(crate) fn begin_copy(&mut self, output: &mut Option<OriginRangeCopy>) -> Result<bool, ValueError> {
        if output.is_some() { return Err(mesh_refusal("originating range copy slot is occupied")); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<OriginRangeCopy>>(), ..Default::default() };
        let work = 1;
        if !progress.fits(self.remaining_grant()?) || self.remaining_fuel()? < work { return Ok(false); }
        *output = Some(OriginRangeCopy { root: *self.original_input(), input: self.input, sequence: self.sequence, stamp: self.stamp, bytes: [0; RANGE_SOURCE_BYTES], offset: 0, progress, work, failed: false });
        if let Err(error) = self.recipient.record_receipt(progress, work) {
            output.as_mut().expect("born copy remains resident").failed = true;
            return Err(error);
        }
        Ok(true)
    }

    /// ♻️ Returns a paid local copy receipt while retiring the fixed destination.
    pub(crate) fn close_copy(&mut self, output: &mut Option<OriginRangeCopy>, returned: &mut Option<OriginRangeCopyReceipt>) -> Result<bool, ValueError> {
        if returned.is_some() { return Err(mesh_refusal("originating range copy receipt slot is occupied")); }
        let Some(copy) = output.as_ref() else { return Err(mesh_refusal("originating range copy slot is empty")) };
        if copy.root != *self.original_input() || copy.input != self.input || copy.sequence != self.sequence || copy.stamp != self.stamp { return Err(mesh_refusal("originating range copy belongs to a different Source")); }
        let bytes = std::mem::size_of::<Option<OriginRangeCopy>>().checked_add(std::mem::size_of::<Option<OriginRangeCopyReceipt>>()).ok_or_else(|| mesh_refusal("originating range close extent overflow"))?;
        let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() };
        let work = 1;
        if !progress.fits(self.remaining_grant()?) || self.remaining_fuel()? < work { return Ok(false); }
        let total = copy.progress.checked_add(progress)?;
        let total_work = copy.work.checked_add(work).ok_or_else(|| mesh_refusal("originating range close work overflow"))?;
        let copy = output.take().expect("checked resident copy");
        let complete = !copy.failed && copy.offset == RANGE_SOURCE_BYTES;
        *returned = Some(OriginRangeCopyReceipt { root: copy.root, input: copy.input, sequence: copy.sequence, stamp: copy.stamp, progress: total, work: total_work, complete });
        if let Err(error) = self.recipient.record_receipt(progress, work) {
            returned.take();
            *output = Some(copy);
            output.as_mut().expect("returned copy remains resident").failed = true;
            return Err(error);
        }
        drop(copy);
        Ok(true)
    }

    /// 👣️ Copies one at-most-64-byte segment directly from the still-borrowed original Effect.
    pub(crate) fn copy_step(&mut self, output: &mut OriginRangeCopy) -> Result<bool, ValueError> {
        if output.failed { return Err(mesh_refusal("originating range copy has a retained receipt failure")); }
        if output.root != *self.original_input() || output.input != self.input || output.sequence != self.sequence || output.stamp != self.stamp { return Err(mesh_refusal("originating range copy belongs to a different Source")); }
        let source = RangeSource::from_effect(self.effect)?;
        if source.stamp() != output.stamp { return Err(mesh_refusal("originating range Effect changed during copy")); }
        if output.offset == RANGE_SOURCE_BYTES { return Ok(true); }
        let count = (RANGE_SOURCE_BYTES - output.offset).min(64);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() };
        let count_work = u64::try_from(count).map_err(|_| mesh_refusal("originating range copy work overflow"))?;
        let work = count_work.checked_mul(2).and_then(|value| value.checked_add(1)).ok_or_else(|| mesh_refusal("originating range copy work overflow"))?;
        if !progress.fits(self.remaining_grant()?) || self.remaining_fuel()? < work { return Ok(false); }
        for index in output.offset..output.offset + count {
            if source.byte(index) != self.expected[index] {
                let spent = u64::try_from(index - output.offset + 1).unwrap_or(u64::MAX);
                output.work = output.work.checked_add(spent).ok_or_else(|| mesh_refusal("originating range copy receipt overflow"))?;
                output.failed = true;
                self.recipient.record_receipt(Default::default(), spent)?;
                return Err(mesh_refusal("originating range Effect no longer matches its sent packet"));
            }
        }
        let next_progress = output.progress.checked_add(progress)?;
        let next_work = output.work.checked_add(work).ok_or_else(|| mesh_refusal("originating range copy receipt overflow"))?;
        for index in output.offset..output.offset + count { output.bytes[index] = source.byte(index); }
        output.offset += count;
        output.progress = next_progress;
        output.work = next_work;
        if let Err(error) = self.recipient.record_receipt(progress, work) { output.failed = true; return Err(error); }
        Ok(output.offset == RANGE_SOURCE_BYTES)
    }
}
