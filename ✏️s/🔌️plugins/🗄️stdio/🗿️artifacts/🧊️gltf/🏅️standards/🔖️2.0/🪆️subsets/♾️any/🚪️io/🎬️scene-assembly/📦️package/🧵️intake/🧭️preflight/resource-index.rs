//! 🔎️ Reuses the archive index for paid lookup of one normalized sidecar path.
use super::{Files, SourcePackage, StableSource, invalid, perform};
use super::super::super::PackageSnapshotInput;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

impl SourcePackage {
    /// 📍️ Resolves the same immutable normalized path until its original member ordinal is settled.
    pub(in super::super) fn find_resource(
        &mut self, source: &StableSource<Files>, archive: usize, key: &[u8], cx: &mut StepContext<'_>,
    ) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(None); }
        if !self.wire.resource_lookup.empty() { return Err(invalid("a typed buffer lookup owns the archive index").into()); }
        if self.root.released_winner().flatten().is_none() {
            return Err(invalid("package root was not selected").into());
        }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(None); }
        let snapshot = self.retirement.original_mut().ok_or_else(|| invalid("snapshot source is absent"))?;
        let mut selected = None;
        perform(cx, |effect| probe(snapshot, key, &mut selected, effect))?;
        Ok(selected)
    }

    /// ♻️ Returns a partial resource lookup before retiring its package.
    pub(in super::super) fn close_resource_lookup(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(snapshot) = self.retirement.original_mut().filter(|snapshot| snapshot.is_usable() && snapshot.lookup_started()) else { return Ok(false); };
        if !cx.retirement_should_yield() {
            perform(cx, |effect| snapshot.cancel_lookup(effect))?;
        }
        Ok(true)
    }
}

/// 📌️ Resolves the exact immutable key and returns its ordinal with the original probe receipt.
pub(super) fn probe(
    snapshot: &mut PackageSnapshotInput, key: &[u8], selected: &mut Option<Option<usize>>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if !snapshot.lookup_started() { return snapshot.begin_lookup(key, effect); }
    if !snapshot.lookup_matches(key) { return Err(invalid("package resource path changed")); }
    if !snapshot.lookup_done() { return snapshot.advance_lookup(key, effect).map(Some); }
    let copy_bytes = std::mem::size_of::<Option<Option<usize>>>();
    let base = PackageSnapshotInput::finish_probe_demand();
    let demand = RetirementDemand { copy_bytes: base.copy_bytes + copy_bytes, ..base };
    if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
    let Some((progress, ordinal)) = snapshot.finish_lookup(effect)? else { return Ok(None); };
    if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
        return Err(invalid("package resource ordinal exceeded Work").with_retained_progress(progress));
    }
    *selected = Some(ordinal);
    Ok(Some(progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?))
}
