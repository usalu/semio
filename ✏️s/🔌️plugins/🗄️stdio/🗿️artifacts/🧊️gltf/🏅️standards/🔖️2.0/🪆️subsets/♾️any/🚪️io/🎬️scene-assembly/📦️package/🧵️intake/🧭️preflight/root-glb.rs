//! 📏️ Binds the scanned GLB layout to the archive's original selected member.
use super::{Files, SourcePackage, StableSource, invalid, perform};
use super::super::super::super::glb_layout::root_layout::{PackageGlbRootLayout, RootLayoutError, SelectedGlbRanges};
use crate::standards::v2_0::subsets::any::io::import::GlbChunkRanges;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;
use std::ops::Range;

#[derive(Default)]
pub(super) struct RootGlb {
    scan: Option<PackageGlbRootLayout>,
    selected: Option<SelectedGlbRanges>,
}

fn frame(
    effect: &mut RetainedAllocationEffect<'_>, bytes: usize,
) -> Result<Option<RetainedCloneProgress>, ValueError> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
    if !effect.performed(1)? { return Err(invalid("package GLB layout exceeded Work")); }
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
}

impl RootGlb {
    pub(super) fn empty(&self) -> bool {
        self.scan.as_ref().is_none_or(PackageGlbRootLayout::is_closed) && self.selected.is_none()
    }

    pub(super) fn bin_payload(&self, ordinal: usize, byte_length: usize) -> Result<Range<usize>, ValueError> {
        let bin = self.selected.as_ref().filter(|selected| selected.ordinal == ordinal)
            .and_then(|selected| selected.ranges.bin.as_ref())
            .ok_or_else(|| invalid("package GLB BIN range was not checked"))?;
        let end = bin.start.checked_add(byte_length).ok_or_else(|| invalid("package GLB BIN extent overflow"))?;
        let padding = bin.end.checked_sub(end).ok_or_else(|| invalid("package GLB BIN is shorter than its buffer"))?;
        if padding > 3 {
            return Err(invalid("package GLB BIN padding exceeds three bytes"));
        }
        Ok(bin.start..end)
    }

    pub(super) fn check_wire(&self, ordinal: usize, range: &Range<usize>) -> Result<(), ValueError> {
        if self.scan.is_none() { return Ok(()); }
        match &self.selected {
            Some(selected) if selected.ordinal == ordinal && selected.ranges.json == *range => Ok(()),
            _ => Err(invalid("package GLB wire differs from the checked JSON range")),
        }
    }

    pub(super) fn close_demands(&self) -> RetirementDemand {
        if let Some(demand) = self.scan.as_ref().and_then(PackageGlbRootLayout::close_demand) { return demand.0; }
        RetirementDemand { copy_bytes: size_of::<Option<SelectedGlbRanges>>(), depth: 1, ..Default::default() }
    }

    pub(super) fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if let Some(scan) = self.scan.as_mut().filter(|scan| !scan.is_closed()) {
            return scan.close(effect);
        }
        let Some(progress) = frame(effect, size_of::<Option<SelectedGlbRanges>>())? else { return Ok(None); };
        self.selected = None;
        Ok(Some(progress))
    }
}

impl SourcePackage {
    /// 🧩️ Advances the original selected GLB scanner and publishes its exact JSON and optional BIN ranges.
    pub(in super::super) fn root_glb_layout(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<GlbChunkRanges>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(None); }
        let ordinal = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package wire epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(None); }
        let snapshot = self.retirement.original().filter(|snapshot| snapshot.is_usable())
            .ok_or_else(|| invalid("snapshot source is not usable"))?;
        let wire_started = self.wire.copy.is_some();
        let layout = &mut self.wire.glb;
        let mut output = None;
        perform(cx, |effect| {
            if let Some(selected) = &layout.selected {
                if selected.ordinal != ordinal { return Err(invalid("package GLB root member changed")); }
                let Some(progress) = frame(effect, size_of::<Option<GlbChunkRanges>>())? else { return Ok(None); };
                output = Some(GlbChunkRanges { json: selected.ranges.json.clone(), bin: selected.ranges.bin.clone(), opaque_count: selected.ranges.opaque_count });
                return Ok(Some(progress));
            }
            if wire_started { return Err(invalid("package GLB scan must precede wire admission")); }
            if let Some(scan) = &mut layout.scan {
                if scan.ready() { return scan.take(&mut layout.selected, effect); }
                return scan.advance(snapshot, effect).map_err(|error| match error {
                    RootLayoutError::Source(error) => error,
                    RootLayoutError::Layout(_, progress) => ValueError::literal(
                        ValueRefusalKind::InvalidValue, "the archived GLB container is invalid",
                    ).with_retained_progress(progress),
                });
            }
            let Some((scan, progress)) = PackageGlbRootLayout::start(ordinal, 4096, effect)? else { return Ok(None); };
            layout.scan = Some(scan);
            Ok(Some(progress))
        })?;
        Ok(output)
    }
}
