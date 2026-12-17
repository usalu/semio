//! 🪪️ One original-source-bound row retained across raster offer turns.
use super::*;
use semio_framework_value::{RetainedAllocationEffect, SharedUtf8, retirement::controlled::ControlledRetirement};
use std::{mem::size_of, ops::Range};

/// 🧾️ The stage of one paid row, including a foreign issuer that must wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MountedRasterRowState { Vacant, Building, Ready, Closing, Occupied }

/// 🪪️ The exact roster row and its shared source lease live until funded retirement.
pub struct OwnedMountedRasterRow {
    issuer: OriginalSourceTurnIssuerIdentity,
    source: ControlledRetirement<SharedUtf8>,
    generation: u64,
    index: usize,
    range: Range<usize>,
    host_len: usize,
    layer_len: usize,
    copied: usize,
    bytes: [u8; RASTER_UPLOAD_KEY_BYTE_CAPACITY],
    pub status: Option<PendingRasterDecodeStatus>,
    outstanding: bool,
    mime: Option<RasterDecodeMime>,
    settled: bool,
    closing: bool,
}
impl OwnedMountedRasterRow {
    fn identity(&self, issuer: OriginalSourceTurnIssuerIdentity, source: &SharedUtf8, generation: u64, index: usize, range: &Range<usize>, host: &str, layer: &str) -> bool {
        if self.issuer != issuer || self.generation != generation || self.index != index || &self.range != range || self.host_len != host.len() || self.layer_len != layer.len() { return false; }
        if let Some(held) = self.source.original() { if !held.same_allocation(source) { return false; } }
        let first = self.copied.min(self.host_len);
        if self.bytes[..first] != host.as_bytes()[..first] { return false; }
        let second = self.copied.saturating_sub(self.host_len);
        self.bytes[self.host_len..self.host_len + second] == layer.as_bytes()[..second]
    }
    pub fn source(&self) -> Option<&SharedUtf8> { self.source.original() }
    pub fn generation(&self) -> u64 { self.generation }
    pub fn index(&self) -> usize { self.index }
    pub fn range(&self) -> Range<usize> { self.range.clone() }
    pub fn host(&self) -> Option<&str> { if self.copied != self.host_len + self.layer_len { return None; } std::str::from_utf8(&self.bytes[..self.host_len]).ok() }
    pub fn layer(&self) -> Option<&str> { if self.copied != self.host_len + self.layer_len { return None; } std::str::from_utf8(&self.bytes[self.host_len..self.copied]).ok() }
    fn ready(&self) -> bool { self.source.original().is_some() && self.copied == self.host_len + self.layer_len }
    /// 🎫️ Parks the row before polling its original child offer.
    pub fn begin_offer(&mut self, mime: RasterDecodeMime, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.outstanding || self.mime.is_some() || self.settled || !self.ready() || self.status.is_some() || row_issuer(effect)? != self.issuer { return Err(ValueError::invariant("mounted raster offer is not ready")); }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>() + size_of::<Option<RasterDecodeMime>>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        self.outstanding = true; self.mime = Some(mime);
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// ✅️ Releases the parked offer only after its child installed a terminal poll status.
    pub fn finish_offer(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.outstanding || !self.settled || row_issuer(effect)? != self.issuer { return Err(ValueError::invariant("mounted raster offer has no settled status")); }
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<bool>() + size_of::<Option<RasterDecodeMime>>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        self.outstanding = false; self.settled = false; self.mime = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub fn offer_outstanding(&self) -> bool { self.outstanding }
    /// 📏️ Quotes the same child offer and the terminal witness installed with its completed poll.
    pub fn offer_demand(&self, surface: &PendingRasterSurface, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.outstanding || self.settled || !self.ready() || self.status.is_some() { return Err(ValueError::invariant("mounted raster offer is not polling")); }
        let source = self.source().ok_or_else(|| ValueError::invariant("mounted raster source lease missing"))?;
        let host = self.host().ok_or_else(|| ValueError::invariant("mounted raster host incomplete"))?;
        let layer = self.layer().ok_or_else(|| ValueError::invariant("mounted raster layer incomplete"))?;
        let mime = self.mime.ok_or_else(|| ValueError::invariant("mounted raster MIME missing"))?;
        let terminal = size_of::<bool>(); let status = size_of::<Option<PendingRasterDecodeStatus>>();
        let (mut demand, work) = surface.next_canvas_raster_demand(host, layer, source, &self.range, mime, self.generation, body.saturating_sub(terminal + status))?;
        demand.copy_bytes = demand.copy_bytes.checked_add(terminal + status).ok_or_else(|| ValueError::invariant("mounted raster offer demand overflow"))?;
        demand.depth = demand.depth.max(1);
        Ok((demand, work.saturating_add(2)))
    }
    /// ▶️ Polls the same child and records completion only with its original receipt.
    pub fn poll_offer(&mut self, surface: &mut PendingRasterSurface, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::{OriginalRetirementFailure, RetainedWorkPoll};
        let result = (|| -> Result<Option<semio_framework_value::OriginalRetirementPoll>, ValueError> {
            if row_issuer(effect)? != self.issuer { return Err(ValueError::invariant("mounted raster offer issuer changed")); }
            let (demand, work) = self.offer_demand(surface, effect.grant().maximum_copy_bytes)?;
            if !effect.funds(demand, work)? { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let mut grant = effect.grant(); grant.maximum_copy_bytes = grant.maximum_copy_bytes.saturating_sub(size_of::<bool>());
            let Self { source, generation, range, host_len, layer_len, bytes, status, mime, .. } = self;
            let mime = mime.ok_or_else(|| ValueError::invariant("mounted raster MIME missing"))?;
            let source = source.original().ok_or_else(|| ValueError::invariant("mounted raster source lease missing"))?;
            let host = std::str::from_utf8(&bytes[..*host_len]).map_err(|_| ValueError::invariant("mounted raster host encoding"))?;
            let layer = std::str::from_utf8(&bytes[*host_len..*host_len + *layer_len]).map_err(|_| ValueError::invariant("mounted raster layer encoding"))?;
            Ok(Some(surface.offer_canvas_raster_poll(host, layer, source, range.clone(), mime, *generation, status, &mut effect.nested(grant))))
        })();
        match result {
            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(OriginalRetirementFailure::from(error)), work: effect.performed_work() }),
            Ok(None) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: effect.performed_work() }),
            Ok(Some(RetainedWorkPoll::Pending { work })) => RetainedWorkPoll::Pending { work: work.saturating_add(1) },
            Ok(Some(RetainedWorkPoll::Complete(mut turn))) => {
                self.settled = true; turn.work = turn.work.saturating_add(1);
                turn.result = turn.result.map(|step| { let mut progress = step.progress(); progress.copied_items = progress.copied_items.max(1); progress.copied_bytes = progress.copied_bytes.saturating_add(size_of::<bool>()); match step { RetainedCloneStep::Complete(_) => RetainedCloneStep::Complete(progress), RetainedCloneStep::Progress(_) => RetainedCloneStep::Progress(progress) } }).map_err(|failure| { let mut progress = failure.retained_progress(); progress.copied_items = progress.copied_items.max(1); progress.copied_bytes = progress.copied_bytes.saturating_add(size_of::<bool>()); failure.with_retained_progress(progress) });
                RetainedWorkPoll::Complete(turn)
            }
        }
    }

    /// 📤️ Takes a settled status under its own original paid transfer.
    pub fn take_status(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PendingRasterDecodeStatus, RetainedCloneProgress)>, ValueError> {
        if self.outstanding || row_issuer(effect)? != self.issuer { return Err(ValueError::invariant("mounted raster offer is not settled")); }
        if self.status.is_none() { return Ok(None); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<PendingRasterDecodeStatus>>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
        Ok(Some((self.status.take().unwrap(), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }


}

fn row_issuer(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| ValueError::invariant("mounted raster row requires original source issuer"))
}
fn turn_issuer(cx: &StepContext<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    cx.original_source_turn_identity().map(|turn| turn.issuer()).ok_or_else(|| ValueError::invariant("mounted raster row requires original source issuer"))
}
fn valid(source: &SharedUtf8, host: &str, layer: &str, range: &Range<usize>) -> bool {
    source.has_owner() && range.start < range.end && source.as_str().get(range.clone()).is_some() && host.len().checked_add(layer.len()).is_some_and(|length| length <= RASTER_UPLOAD_KEY_BYTE_CAPACITY)
}
/// ⛽️ Quotes the bounded identity validation needed for a row of these lengths.
pub fn mounted_raster_row_work(host: &str, layer: &str) -> u64 { host.len().saturating_add(layer.len()).saturating_add(1) as u64 }
/// 📏️ Quotes the next row construction action under the retained thread-local owner.
pub fn mounted_raster_row_stage_demand() -> (RetirementDemand, u64) {
    PENDING_RASTER_ROW.with(|cell| {
        let owner = cell.borrow();
        match owner.as_ref() {
            None => (RetirementDemand { copy_bytes: size_of::<Option<OwnedMountedRasterRow>>(), depth: 1, ..Default::default() }, 2),
            Some(row) if !row.ready() => (RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }, row.copied as u64 + 2),
            Some(row) => (RetirementDemand { depth: 1, ..Default::default() }, row.copied as u64 + 1),
        }
    })
}
/// 🔭️ Describes the retained row without replacing another original issuer's custody.
pub fn mounted_raster_row_state(cx: &StepContext<'_>) -> Result<MountedRasterRowState, ValueError> {
    let issuer = turn_issuer(cx)?;
    Ok(PENDING_RASTER_ROW.with(|cell| match cell.borrow().as_ref() {
        None => MountedRasterRowState::Vacant,
        Some(row) if row.issuer != issuer => MountedRasterRowState::Occupied,
        Some(row) if row.closing => MountedRasterRowState::Closing,
        Some(row) if row.ready() => MountedRasterRowState::Ready,
        Some(_) => MountedRasterRowState::Building,
    }))
}
/// 🌱️ Copies bounded identity bytes per paid turn and retains the actual source lease.
pub fn stage_mounted_raster_row(host: &str, layer: &str, source: &SharedUtf8, generation: u64, index: usize, range: Range<usize>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(MountedRasterRowState, RetainedCloneProgress), ValueError> {
    if !valid(source, host, layer, &range) { return Err(ValueError::invariant("invalid mounted raster row")); }
    let issuer = row_issuer(effect)?;
    PENDING_RASTER_ROW.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(row) = slot.as_ref() {
            if row.issuer != issuer { return Ok((MountedRasterRowState::Occupied, Default::default())); }
            if row.closing { return Err(ValueError::invariant("mounted raster row is closing")); }
        }
        let (demand, work) = match slot.as_ref() {
            None => (RetirementDemand { copy_bytes: size_of::<Option<OwnedMountedRasterRow>>(), depth: 1, ..Default::default() }, 1),
            Some(row) if row.source.original().is_none() => (SharedUtf8::lease_demand(), 1),
            Some(row) if !row.ready() => (RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }, row.copied as u64 + 2),
            Some(row) => (RetirementDemand { depth: 1, ..Default::default() }, row.copied as u64 + 1),
        };
        if !effect.funds(demand, work)? { return Ok((MountedRasterRowState::Building, Default::default())); }
        if slot.is_none() {
            if !effect.performed(1)? { return Ok((MountedRasterRowState::Building, Default::default())); }
            let (lease, mut progress) = source.admit_clone(effect).result?;
            *slot = Some(OwnedMountedRasterRow { issuer, source: ControlledRetirement::retain(lease), generation, index, range, host_len: host.len(), layer_len: layer.len(), copied: 0, bytes: [0; RASTER_UPLOAD_KEY_BYTE_CAPACITY], status: None, outstanding: false, mime: None, settled: false, closing: false });
            progress.copied_bytes = demand.copy_bytes;
            return Ok((if slot.as_ref().unwrap().ready() { MountedRasterRowState::Ready } else { MountedRasterRowState::Building }, progress));
        }
        let row = slot.as_mut().unwrap();
        let total = row.host_len + row.layer_len;
        let available_work = effect.remaining_work_units()?.saturating_sub(row.copied as u64 + 1);
        let count = (total - row.copied).min(effect.grant().maximum_copy_bytes).min(available_work.min(usize::MAX as u64) as usize);
        let actual_work = row.copied as u64 + count as u64 + 1;
        if !effect.performed(actual_work)? { return Ok((MountedRasterRowState::Building, Default::default())); }
        if !row.identity(issuer, source, generation, index, &range, host, layer) { return Err(ValueError::invariant("mounted raster row identity changed")); }
        if row.ready() { return Ok((MountedRasterRowState::Ready, Default::default())); }
        let start = row.copied; let end = start + count;
        let host_end = end.min(row.host_len);
        if start < host_end { row.bytes[start..host_end].copy_from_slice(&host.as_bytes()[start..host_end]); }
        if end > row.host_len { let from = start.max(row.host_len); row.bytes[from..end].copy_from_slice(&layer.as_bytes()[from - row.host_len..end - row.host_len]); }
        row.copied = end;
        Ok((if row.ready() { MountedRasterRowState::Ready } else { MountedRasterRowState::Building }, RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() }))
    })
}
/// 🤝️ Lends the exact completed row only to its original issuer and original source.
pub fn with_mounted_raster_row<T>(cx: &StepContext<'_>, source: &SharedUtf8, generation: u64, index: usize, range: &Range<usize>, host: &str, layer: &str, effect: &mut RetainedAllocationEffect<'_>, body: impl FnOnce(&mut OwnedMountedRasterRow) -> T) -> Result<Option<T>, ValueError> {
    let issuer = turn_issuer(cx)?;
    if row_issuer(effect)? != issuer { return Err(ValueError::invariant("mounted raster row issuer changed")); }
    PENDING_RASTER_ROW.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(row) = slot.as_mut() else { return Ok(None) };
        if row.issuer != issuer { return Ok(None); }
        if row.closing { return Err(ValueError::invariant("mounted raster row is closing")); }
        let work = mounted_raster_row_work(host, layer);
        if !effect.funds(RetirementDemand { depth: 1, ..Default::default() }, work)? || !effect.performed(work)? { return Ok(None); }
        if !row.identity(issuer, source, generation, index, range, host, layer) { return Err(ValueError::invariant("mounted raster row identity changed")); }
        Ok(if row.ready() { Some(body(row)) } else { None })
    })
}
/// ♻️ Retires only the current issuer's row under the caller's original close authority.
pub fn close_owned_mounted_raster_row(cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let issuer = turn_issuer(cx)?;
    close_row(cx, Some(issuer))
}
pub(super) fn close_any_mounted_raster_row(cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> { close_row(cx, None) }
fn close_row(cx: &mut StepContext<'_>, issuer: Option<OriginalSourceTurnIssuerIdentity>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    PENDING_RASTER_ROW.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(row) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
        if issuer.is_some_and(|issuer| issuer != row.issuer) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        if row.outstanding { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        if !row.closing {
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }, 1, |_| {
                row.closing = true;
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() })), work: 1 }
            });
        }
        if !row.source.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = row.source.next_demand(body)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| row.source.step(body, effect));
        }
        let bytes = size_of::<Option<OwnedMountedRasterRow>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value_source_turn::OriginalSourceTurnIssuer;
    #[test]
    fn identity_binds_issuer_generation_range_and_copied_prefix() {
        let cases: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("row-identity.json")).unwrap();
        let issuer = OriginalSourceTurnIssuer::new(); let foreign = OriginalSourceTurnIssuer::new();
        let source = SharedUtf8::from("data"); let foreign_source = SharedUtf8::from("data"); let mut bytes = [0; RASTER_UPLOAD_KEY_BYTE_CAPACITY]; bytes[..3].copy_from_slice(b"hos");
        let mut row = OwnedMountedRasterRow { issuer: issuer.identity(), source: ControlledRetirement::retain(source.clone()), generation: 7, index: 2, range: 0..4, host_len: 4, layer_len: 5, copied: 3, bytes, status: None, outstanding: false, settled: false, closing: false };
        for case in cases.as_array().unwrap() {
            let id = if case["issuer"] == "same" { issuer.identity() } else { foreign.identity() };
            let range = case["start"].as_u64().unwrap() as usize..case["end"].as_u64().unwrap() as usize;
            let selected = if case["source"] == "same" { &source } else { &foreign_source };
            assert_eq!(row.identity(id, selected, case["generation"].as_u64().unwrap(), case["index"].as_u64().unwrap() as usize, &range, case["host"].as_str().unwrap(), case["layer"].as_str().unwrap()), case["same"].as_bool().unwrap(), "{}", case["name"]);
        }
        assert!(!row.ready());
        let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        for _ in 0..100 { if row.source.terminal_is_empty() { break; } semio_framework_value::effect_fixture::settled(semio_framework_value::effect_fixture::with_effect(grant, 1_000_000, &mut None, |effect| row.source.step(4096, effect))).result.unwrap(); }
        assert!(row.source.terminal_is_empty());
    }
}
