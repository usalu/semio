//! 🧵️ Retains the selected archive member under the exact settled package owner.
use super::{Files, SourcePackage, StableSource, grant, invalid};
use super::super::super::range_read::copy::{PackageMemberRangeCopy, PackageMemberWire};
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use std::ops::Range;

#[path = "root-glb.rs"]
mod root_glb;
#[path = "root-format.rs"]
mod root_format;
use root_format::RootFormat;
#[path = "root-bin.rs"]
mod root_bin;
#[path = "resource-index.rs"]
mod resource_index;
#[path = "root-directory.rs"]
mod root_directory;
use root_directory::RootDirectory;
#[path = "resource-lookup.rs"]
mod resource_lookup;
#[path = "buffer-transfer.rs"]
mod buffer_transfer;
#[path = "image-transfer.rs"]
mod image_transfer;
use resource_lookup::ResourceLookup;
pub(super) use resource_lookup::ResourceSlot;
use root_glb::RootGlb;

#[derive(Default)]
pub(super) struct WireRead {
    copy: Option<PackageMemberRangeCopy>,
    bin: Option<PackageMemberRangeCopy>,
    output: Option<PackageMemberWire>,
    epoch: Option<u64>,
    glb: RootGlb,
    format: RootFormat,
    directory: RootDirectory,
    resource_lookup: ResourceLookup,
    closing: bool,
}
impl WireRead {
    pub(super) fn empty(&self) -> bool {
        self.copy.as_ref().is_none_or(PackageMemberRangeCopy::terminal_is_empty)
            && self.bin.as_ref().is_none_or(PackageMemberRangeCopy::terminal_is_empty)
            && self.output.as_ref().is_none_or(PackageMemberWire::terminal_is_empty)
            && self.glb.empty()
            && self.directory.empty()
            && self.resource_lookup.empty()
    }
    fn bind_epoch(&mut self, epoch: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.epoch == Some(epoch) { return Ok(true); }
        let copy_bytes = std::mem::size_of::<Option<u64>>();
        perform(cx, |effect| {
            let demand = semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("package wire epoch exceeded Work")); }
            self.epoch = Some(epoch);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
        })
    }

    pub(super) fn is_closing(&self) -> bool { self.closing }

    pub(super) fn begin_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Ok(true); }
        if cx.retirement_should_yield() { return Ok(false); }
        perform(cx, |effect| {
            let copy_bytes = std::mem::size_of::<bool>();
            let demand = semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("package wire close exceeded Work")); }
            self.closing = true;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
        })
    }

    pub(super) fn resource_close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if self.resource_lookup.empty() { Ok(None) } else { self.resource_lookup.close_demands().map(Some) }
    }

    pub(super) fn close_frontier(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() }); }
        if let Some(demand) = self.resource_close_demand()? { return Ok(demand); }
        if !self.directory.empty() { return self.directory.close_demands(body); }
        if let Some(copy) = self.bin.iter().chain(self.copy.iter()).find(|copy| !copy.terminal_is_empty()) {
            return copy.next_close_demand();
        }
        if let Some((demand, _)) = self.output.as_ref().and_then(PackageMemberWire::close_demand) { return Ok(demand); }
        Ok(if self.glb.empty() { RetirementDemand::default() } else { self.glb.close_demands() })
    }

    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.empty() { return Ok(true); }
        if cx.retirement_should_yield() { return Ok(false); }
        if !self.closing { self.begin_close(cx)?; return Ok(false); }
        perform(cx, |effect| {
            if let Some(copy) = self.bin.iter_mut().chain(self.copy.iter_mut()).find(|copy| !copy.terminal_is_empty()) {
                return if copy.is_closing() { copy.close(effect) } else { copy.begin_close(effect) };
            }
            if let Some(output) = self.output.as_mut().filter(|output| !output.terminal_is_empty()) {
                return output.close(effect);
            }
            self.glb.close(effect)
        })?;
        Ok(self.empty())
    }
}

fn perform(
    cx: &mut StepContext<'_>,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>,
) -> Result<bool, OriginalTurnFailure> {
    let loan = cx.retained_grant();
    perform_with_grant(cx, loan, run)
}

fn perform_with_grant(
    cx: &mut StepContext<'_>, loan: RetainedCloneGrant,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>,
) -> Result<bool, OriginalTurnFailure> {
    let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| run(effect))? else { return Ok(false); };
    let mut progressed = false;
    let result = result.map(|turn| {
        progressed = turn.is_some();
        RetainedCloneStep::Progress(turn.unwrap_or_default())
    });
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(progressed)
}

impl SourcePackage {
    fn wire_source_ready(&self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?;
        capture.validate(source, archive, cx)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch.is_some_and(|previous| epoch < previous) {
            return Err(invalid("package wire source epoch moved backwards").into());
        }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.wire.closing { return Err(invalid("package wire is closing").into()); }
        capture.check_bytes(source, archive, cx)
    }

    /// 📏️ Reads the selected original member's extent under the snapshot's lookup grant.
    pub(super) fn root_member_len(
        &self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<usize>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(None); }
        let member = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let (base, work) = snapshot.member_demand(member)?;
        let extra = std::mem::size_of::<Option<usize>>();
        let mut demand = base;
        demand.copy_bytes += extra;
        let mut length = None;
        perform(cx, |effect| {
            if effect.grant().maximum_items < 2 || !effect.funds(demand, work + 1)? { return Ok(None); }
            let Some((mut progress, bytes)) = snapshot.member(member, effect)? else { return Ok(None); };
            if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
                return Err(invalid("package root extent exceeded Work").with_retained_progress(progress));
            }
            length = Some(bytes.len());
            progress.copied_items += 1;
            progress.copied_bytes += extra;
            Ok(Some(progress))
        })?;
        Ok(length)
    }

    /// 🧾️ Starts one reader only after the selector returns the exact winning snapshot member.
    pub(super) fn begin_root_wire(
        &mut self, source: &StableSource<Files>, archive: usize, range: Range<usize>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        if self.wire.copy.is_some() { return Err(invalid("package root wire was already admitted").into()); }
        let member = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        self.wire.glb.check_wire(member, &range)?;
        if !self.retirement.original().is_some_and(|snapshot| snapshot.is_usable()) {
            return Err(invalid("snapshot source is not usable").into());
        }
        let (demand, units) = PackageMemberRangeCopy::birth_demand();
        if !grant(demand, 1, units, cx) { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        perform(cx, |effect| {
            let Some((copy, progress)) = PackageMemberRangeCopy::new(member, range, 4096, effect)? else { return Ok(None); };
            self.wire.copy = Some(copy);
            Ok(Some(progress))
        })
    }

    /// ⏭️ Advances the copy or its separately funded handoff without borrowing across turns.
    pub(super) fn advance_root_wire(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        if self.wire.output.is_some() { return Ok(true); }
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let copy = self.wire.copy.as_mut().ok_or_else(|| invalid("package root wire was not admitted"))?;
        let output = &mut self.wire.output;
        perform(cx, |effect| {
            if copy.ready() { copy.handoff(output, effect) } else { copy.advance(snapshot, effect) }
        })?;
        Ok(output.is_some())
    }

    /// 📖️ Borrows completed wire bytes only within their authenticated original source turn.
    pub(super) fn root_wire<'a>(
        &'a self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? || cx.fuel_remaining() == 0 { return Ok(None); }
        cx.consume_fuel(1);
        Ok(self.wire.output.as_ref().and_then(PackageMemberWire::bytes))
    }
}
