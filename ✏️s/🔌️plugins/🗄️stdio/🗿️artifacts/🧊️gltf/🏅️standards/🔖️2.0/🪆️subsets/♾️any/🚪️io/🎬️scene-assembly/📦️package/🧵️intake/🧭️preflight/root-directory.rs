//! 📂️ Captures the selected document's original normalized directory for resource URI resolution.
use super::{Files, SourcePackage, StableSource, invalid, perform};
use super::super::super::{PackageSnapshotInput, stable_source::retirement_step};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::size_of;

pub(super) struct RootDirectory {
    bytes: ControlledRetirement<Vec<u8>>,
    prefix: usize,
    ready: bool,
    faulted: bool,
}

impl Default for RootDirectory {
    fn default() -> Self {
        Self { bytes: ControlledRetirement::empty(), prefix: 0, ready: false, faulted: false }
    }
}

impl RootDirectory {
    pub(super) fn empty(&self) -> bool { self.bytes.terminal_is_empty() }

    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.ready { return Ok(RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }); }
        self.bytes.selected_demand(body)
    }

    pub(super) fn selected(&self) -> Option<&[u8]> {
        if !self.ready { return None; }
        self.bytes.original()?.get(..self.prefix)
    }

    fn reserve(&mut self, length: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let copy_bytes = size_of::<Option<Vec<u8>>>() + size_of::<bool>();
        let demand = RetirementDemand { copy_bytes, capacity_bytes: length, depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(invalid("package directory allocation exceeded Work")); }
        let output = self.bytes.original_slot_mut().ok_or_else(|| invalid("package directory is closing"))?;
        let bytes = output.insert(Vec::new());
        let allocated = bytes.try_reserve_exact(length);
        let capacity = bytes.capacity();
        *effect.actual() = Some(capacity);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes: capacity, ..Default::default() };
        if allocated.is_err() || capacity > effect.grant().maximum_capacity_bytes {
            self.faulted = true;
            let kind = if allocated.is_err() { ValueRefusalKind::AllocationFailed } else { ValueRefusalKind::OwnershipLimit };
            return Err(ValueError::literal(kind, "package directory allocation was refused").with_retained_progress(progress));
        }
        Ok(Some(progress))
    }

    fn advance(
        &mut self, snapshot: &mut PackageSnapshotInput, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.faulted { return Err(invalid("package directory failed")); }
        if !snapshot.name_started() { return snapshot.begin_name(ordinal, effect); }
        let Some(length) = snapshot.name_length() else { return snapshot.advance_name(effect).map(|turn| turn.map(|(progress, _)| progress)); };
        if self.bytes.original().is_none() { return self.reserve(length, effect); }
        let complete = snapshot.name_done();
        let (base, units, copy) = if complete {
            (PackageSnapshotInput::name_frame_demand(), 1, size_of::<bool>())
        } else {
            let (base, units) = snapshot.name_demand()?.ok_or_else(|| invalid("package directory read has no demand"))?;
            (base, units, size_of::<usize>() + size_of::<u8>())
        };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes + copy, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, units + 1)? { return Ok(None); }
        let turn = if complete { snapshot.finish_name(effect)?.map(|progress| (progress, None)) }
            else { snapshot.advance_name(effect)? };
        let Some((progress, byte)) = turn else { return Ok(None); };
        let receipt = effect.performed(1);
        if !matches!(receipt, Ok(true)) {
            self.faulted = true;
            return Err(receipt.err().unwrap_or_else(|| invalid("package directory read exceeded Work")).with_retained_progress(progress));
        }
        if let Some(byte) = byte {
            let bytes = self.bytes.original_mut().ok_or_else(|| invalid("package directory bytes are absent"))?;
            if bytes.len() >= length || bytes.len() >= bytes.capacity() {
                self.faulted = true;
                return Err(invalid("package directory extent changed").with_retained_progress(progress));
            }
            if byte == b'/' { self.prefix = bytes.len(); }
            bytes.push(byte);
        }
        self.ready = complete;
        progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }).map(Some)
    }
}

impl SourcePackage {
    /// 🪪️ Captures the exact selected member name through the original index, one paid turn at a time.
    pub(in super::super) fn prepare_root_directory(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let ordinal = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        let directory = &mut self.wire.directory;
        if directory.ready { return Ok(true); }
        let snapshot = self.retirement.original_mut().ok_or_else(|| invalid("snapshot source is absent"))?;
        perform(cx, |effect| directory.advance(snapshot, ordinal, effect))?;
        Ok(directory.ready)
    }

    /// 📖️ Lends the original selected directory without a trailing slash while its owner is active.
    pub(in super::super) fn root_directory<'a>(
        &'a self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? || cx.fuel_remaining() == 0 { return Ok(None); }
        let directory = &self.wire.directory;
        if !directory.ready { return Ok(None); }
        let bytes = directory.bytes.original().ok_or_else(|| invalid("package directory is absent"))?;
        let prefix = bytes.get(..directory.prefix).ok_or_else(|| invalid("package directory extent is invalid"))?;
        cx.consume_fuel(1);
        Ok(Some(prefix))
    }

    /// ♻️ Returns any live name scan and retires the captured directory before its package.
    pub(in super::super) fn close_root_directory(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(snapshot) = self.retirement.original_mut().filter(|snapshot| snapshot.is_usable() && snapshot.name_started()) {
            if !cx.retirement_should_yield() { perform(cx, |effect| snapshot.cancel_name(effect))?; }
            return Ok(true);
        }
        let directory = &mut self.wire.directory;
        if directory.empty() { return Ok(false); }
        if directory.ready {
            perform(cx, |effect| {
                let copy_bytes = size_of::<bool>();
                let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("package directory close exceeded Work")); }
                directory.ready = false;
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
            })?;
            return Ok(true);
        }
        retirement_step(&mut directory.bytes, cx)?;
        Ok(true)
    }
}
