//! 📦️ Moves the selected archived GLB's declared buffer into its original receiving owner.
use super::{Files, PackageMemberRangeCopy, SourcePackage, StableSource, invalid, perform};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::retirement::controlled::ControlledRetirement;

impl SourcePackage {
    /// 🎟️ Admits a cursor from the verified BIN extent independently of any JSON wire allocation.
    pub(in super::super) fn begin_root_bin(
        &mut self, source: &StableSource<Files>, archive: usize, byte_length: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        if self.wire.bin.is_some() { return Err(invalid("package BIN copy was already admitted").into()); }
        let ordinal = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        let range = self.wire.glb.bin_payload(ordinal, byte_length)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        perform(cx, |effect| {
            let Some((copy, progress)) = PackageMemberRangeCopy::new(ordinal, range, 4096, effect)? else { return Ok(None); };
            self.wire.bin = Some(copy);
            Ok(Some(progress))
        })
    }

    /// 📥️ Advances bounded BIN copying, then moves its allocation into the exact receiving slot.
    pub(in super::super) fn advance_root_bin(
        &mut self, source: &StableSource<Files>, archive: usize, output: &mut ControlledRetirement<Vec<u8>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let copy = self.wire.bin.as_mut().ok_or_else(|| invalid("package BIN copy was not admitted"))?;
        let slot = output.original_slot_mut().ok_or_else(|| invalid("package BIN receiver is closing"))?;
        if slot.is_some() { return Err(invalid("package BIN receiver is occupied").into()); }
        if copy.terminal_is_empty() { return Err(invalid("package BIN was already transferred").into()); }
        if copy.ready() {
            return perform(cx, |effect| copy.handoff_buffer(slot, effect));
        }
        perform(cx, |effect| copy.advance(snapshot, effect))?;
        Ok(false)
    }
}
