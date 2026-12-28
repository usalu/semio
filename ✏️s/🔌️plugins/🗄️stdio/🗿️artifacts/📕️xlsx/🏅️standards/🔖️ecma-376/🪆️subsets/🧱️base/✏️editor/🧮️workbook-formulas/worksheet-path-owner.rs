//! 🧭 Original-bound, opaque custody of one normalized worksheet relationship path.
use super::{sheet_target::WorksheetPathScan, workbook_source::{WorkbookEntryAuthority, WorkbookSource, WorkbookSourceIdentity}, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use std::{mem::size_of, sync::atomic::{AtomicU64, Ordering}};

static PATH_ADMISSIONS: AtomicU64 = AtomicU64::new(1);
fn next_admission(counter: &AtomicU64) -> Result<WorksheetPathIdentity, ValueError> {
    counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).map(WorksheetPathIdentity).map_err(|_| fault())
}
/// 🪪 Names one paid path-owner admission without granting source authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetPathIdentity(u64);
/// 🚦 One bounded path transition or the ready, authenticated path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetPathStep { Waiting, Progress, Ready }

/// 🔒 Owns path bytes privately and reborrows the original workbook entry on every turn.
pub struct WorksheetPathOwner<'a> {
    authority: WorkbookEntryAuthority<'a>,
    binding: OriginalSourceBinding,
    source: WorkbookSourceIdentity,
    lease: (usize, u16, u64),
    snapshot: usize,
    identity: WorksheetPathIdentity,
    scan: WorksheetPathScan,
    bytes: Vec<u8>,
    initialized: bool,
    ready: bool,
    settled: bool,
    failed: bool,
    retired: bool,
}
impl Drop for WorksheetPathOwner<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired && self.bytes.capacity() == 0, "worksheet path requires original retirement"); }
}
impl<'a> WorksheetPathOwner<'a> {
    /// 📏 Quotes custody and retirement of the path frame.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Copies an authenticated entry witness without retaining a source or read borrow.
    pub fn receive(authority: &WorkbookEntryAuthority<'a>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || !authority.matches(source, cx)? || !source.matches_read(read, cx)? { return Err(fault().into()); }
        let source_id = source.admission_identity(cx)?; let lease = read.lease().ok_or_else(fault)?; let snapshot = std::ptr::from_ref(read.snapshot()) as usize;
        let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand, 0, 0);
            if !binding.matches(cx) || source.admission_identity(cx).map_err(|e| e.with_retained_progress(mark))? != source_id || read.lease() != Some(lease) || std::ptr::from_ref(read.snapshot()) as usize != snapshot
                || !authority.matches(source, cx).map_err(|e| e.with_retained_progress(mark))? || !source.matches_read(read, cx).map_err(|e| e.with_retained_progress(mark))? { return Err(fault().with_retained_progress(mark)); }
            let identity = next_admission(&PATH_ADMISSIONS).map_err(|e| e.with_retained_progress(mark))?;
            *output = Some(Self { authority: *authority, binding, source: source_id, lease, snapshot, identity, scan: WorksheetPathScan::default(), bytes: Vec::new(), initialized: false, ready: false, settled: false, failed: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || self.failed || !self.binding.matches(cx) || read.lease() != Some(self.lease) || std::ptr::from_ref(read.snapshot()) as usize != self.snapshot || source.admission_identity(cx)? != self.source
            || !self.authority.matches(source, cx)? || !source.matches_read(read, cx)? { return Err(fault()); }
        Ok(())
    }
    fn requirement(&self, source: &WorkbookSource<'a>, cx: &StepContext<'_>) -> Result<Option<usize>, ValueError> {
        let snapshot = source.current(cx)?; let owner = source.workbook_path(cx)?.ok_or_else(fault)?; self.scan.required(snapshot, owner)
    }
    /// 📐 Quotes the next relationship byte, allocation, zero-fill chunk or normalized path byte.
    pub fn demand(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        self.current(source, read, cx)?;
        if self.ready { return Ok((RetirementDemand::default(), 0)); }
        if let Some(need) = self.requirement(source, cx)? {
            if need == 0 { return Err(fault()); }
            if !self.initialized { return Ok((RetirementDemand { capacity_bytes: need, ..fixed(2 * size_of::<Vec<u8>>() + size_of::<bool>()) }, 1)); }
            if self.bytes.len() < need {
                let available = cx.retained_grant().maximum_copy_bytes.saturating_sub(size_of::<usize>());
                let count = (need - self.bytes.len()).min(64).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX)).min(available).max(1);
                return Ok((fixed(size_of::<usize>() + count), count as u64));
            }
        }
        Ok((fixed(2 * size_of::<WorksheetPathScan>() + size_of::<bool>() + 1), 1))
    }
    /// ⏭️ Advances the shared relationship resolver without exposing mutable path bytes.
    pub fn advance(&mut self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<WorksheetPathStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.current(source, read, cx)?;
        if self.ready { return Ok(WorksheetPathStep::Ready); }
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(WorksheetPathStep::Waiting); }
        let (demand, work_needed) = self.demand(source, read, cx)?;
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? || cx.fuel_remaining() < work_needed { return Ok(WorksheetPathStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(work_needed)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false; let mut mark = progress(demand, 0, 0);
            if !self.binding.matches(cx) || read.lease() != Some(self.lease) || std::ptr::from_ref(read.snapshot()) as usize != self.snapshot || source.admission_identity(cx).map_err(|e| e.with_retained_progress(mark))? != self.source
                || !self.authority.matches(source, cx).map_err(|e| e.with_retained_progress(mark))? || !source.matches_read(read, cx).map_err(|e| e.with_retained_progress(mark))? { return Err(fault().with_retained_progress(mark)); }
            let snapshot = source.current(cx).map_err(|e| e.with_retained_progress(mark))?;
            let owner = source.workbook_path(cx).map_err(|e| e.with_retained_progress(mark))?.ok_or_else(|| fault().with_retained_progress(mark))?;
            if let Some(need) = self.scan.required(snapshot, owner).map_err(|e| e.with_retained_progress(mark))? {
                if !self.initialized {
                    if effect.actual().is_some() { return Err(fault().with_retained_progress(mark)); }
                    *effect.actual() = Some(0); let ok = self.bytes.try_reserve_exact(need).is_ok(); let actual = self.bytes.capacity(); *effect.actual() = Some(actual); mark.retained_capacity_bytes = actual;
                    if !ok || actual < need || actual > effect.grant().maximum_capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet path allocation refused").with_retained_progress(mark)); }
                    self.initialized = true;
                } else if self.bytes.len() < need {
                    let count = usize::try_from(work_needed).map_err(|_| fault().with_retained_progress(mark))?;
                    self.bytes.resize(self.bytes.len() + count, 0);
                } else {
                    let (_, _, id) = source.entry(cx).map_err(|e| e.with_retained_progress(mark))?.ok_or_else(|| fault().with_retained_progress(mark))?;
                    self.ready = self.scan.advance(snapshot, owner, id, &mut self.bytes).map_err(|e| e.with_retained_progress(mark))?;
                }
            } else {
                let (_, _, id) = source.entry(cx).map_err(|e| e.with_retained_progress(mark))?.ok_or_else(|| fault().with_retained_progress(mark))?;
                self.ready = self.scan.advance(snapshot, owner, id, &mut self.bytes).map_err(|e| e.with_retained_progress(mark))?;
            }
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(WorksheetPathStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; self.settled = true;
        Ok(if self.ready { WorksheetPathStep::Ready } else { WorksheetPathStep::Progress })
    }
    /// 🪪 Borrows the admission identity only while the original source is current.
    pub fn identity(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<WorksheetPathIdentity, ValueError> { self.current(source, read, cx)?; Ok(self.identity) }
    pub(super) fn retirement_identity(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<WorksheetPathIdentity, ValueError> {
        if !cx.original_retirement_active() { self.current(source, read, cx)?; return Ok(self.identity); }
        if !self.binding.matches(cx) || source.retirement_admission_identity(cx)? != self.source || read.lease() != Some(self.lease) { return Err(fault()); }
        self.authority.retirement_read(cx)?; read.scratch_issuer(cx)?; if std::ptr::from_ref(read.snapshot()) as usize != self.snapshot { return Err(fault()); } Ok(self.identity)
    }
    /// 📍 Lends the normalized path without exposing writable storage.
    pub fn path<'q>(&'q self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<&'q [u8]>, ValueError> {
        self.current(source, read, cx)?; if !self.ready { return Ok(None); }
        let range = self.scan.range(self.bytes.len()).ok_or_else(fault)?; Ok(Some(&self.bytes[range]))
    }
    /// 📏 Quotes release of the original path allocation and owner frame.
    pub fn close_demand(&self) -> RetirementDemand { RetirementDemand { release_bytes: self.bytes.capacity(), ..Self::birth_demand() } }
    /// ♻️ Returns the opaque bytes on their original issuer, even after source staleness.
    pub fn close(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, source, read, cx, false) }
    pub(super) fn finish(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, source, read, cx, true) }
    fn close_inner(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>, normal: bool) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; let Some(value) = output.as_ref() else { return Ok(true); };
        if normal { value.current(source, read, cx)?; if !value.ready { return Err(fault().into()); } }
        if (!normal && !cx.original_retirement_active()) || value.retirement_identity(source, read, cx)? != value.identity { return Err(fault().into()); } let demand = value.close_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand, 0, 0); let value = output.as_mut().expect("path owner checked");
            if value.retirement_identity(source, read, cx).map_err(|e| e.with_retained_progress(mark))? != value.identity { return Err(fault().with_retained_progress(mark)); }
            value.bytes = Vec::new(); value.retired = true; *output = None; Ok(RetainedCloneStep::Complete(progress(demand, 0, demand.release_bytes)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand, capacity: usize, released: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, released_bytes: released, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("worksheet path source, custody or identity changed") }

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::RelationshipTargetCursor;

    #[test]
    fn identity_is_unique_and_never_wraps() {
        let counter = AtomicU64::new(1);
        assert_ne!(next_admission(&counter).unwrap(), next_admission(&counter).unwrap());
        let exhausted = AtomicU64::new(u64::MAX);
        assert!(next_admission(&exhausted).is_err());
        assert_eq!(exhausted.load(Ordering::Relaxed), u64::MAX);
    }

    #[test]
    fn normalized_paths_match_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/worksheet-path-custody.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let owner = case["owner"].as_str().unwrap().as_bytes();
            let target = case["target"].as_str().unwrap();
            let mut path = vec![0; RelationshipTargetCursor::required_capacity(owner, target)];
            let mut cursor = RelationshipTargetCursor::default();
            let mut complete = false;
            for _ in 0..100_000 { let mut grant = 1; if cursor.advance(owner, target, &mut path, &mut grant) { complete = true; break; } }
            assert!(complete);
            let range = cursor.result_range(path.len()).unwrap();
            assert_eq!(&path[range], case["expected"].as_str().unwrap().as_bytes());
        }
    }
}
