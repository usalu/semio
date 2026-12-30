//! 🧭️ Original-source-bound, bounded ZIP envelope preflight.
use super::{PackageIntake, PackageIntakeError, PackageIntakeStage};
use semio_framework_deflate::zip_archive::ZipDirectoryError;
use super::stable_source::StableSource;
use semio_framework_job::{admit_original_construction_settled, receive_original_retained_work, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

#[cfg(any(test, feature = "testing"))]
#[path = "root-wire.rs"]
mod root_wire;

#[cfg(any(test, feature = "testing"))]
#[path = "source-archive.rs"]
mod source_archive;
#[cfg(feature = "testing")]
pub use source_archive::{SourceArchive, SourceArchiveSet};

type Files = Vec<(String, Vec<u8>)>;

#[derive(Clone, Copy)]
struct Capture { binding: OriginalSourceBinding, epoch: u64, owner: usize, table: usize, count: usize, ordinal: usize, bytes: usize, length: usize, accepted_bytes: usize, accepted_files: usize }
struct Cursor {
    binding: OriginalSourceBinding, epoch: u64, owner: usize, table: usize, count: usize,
    ordinal: usize, bytes: usize, length: usize, intake: PackageIntake, path: Vec<u8>, closing: bool, faulted: bool, confirmed: bool,
}

/// 🧷️ The construction and one preflight cursor retain custody until their paid close.
#[derive(Default)]
pub struct SourcePreflight { capture: Option<Capture>, admission: OriginalConstructionAdmission, cursor: Option<Cursor> }

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn refusal(error: PackageIntakeError, progress: RetainedCloneProgress) -> ValueError {
    let limited = matches!(error, PackageIntakeError::TooLarge | PackageIntakeError::TooManyFiles | PackageIntakeError::Directory(ZipDirectoryError::TooLarge | ZipDirectoryError::TooManyEntries));
    let kind = if limited { ValueRefusalKind::OwnershipLimit } else { ValueRefusalKind::InvalidValue };
    let message = match error {
        _ if limited => "archive envelope exceeds the package limit",
        PackageIntakeError::Duplicate => "duplicate package path",
        PackageIntakeError::Path(_) => "archive package path is unsafe",
        _ => "archive envelope is invalid",
    };
    ValueError::literal(kind, message).with_retained_progress(progress)
}
fn collection_refusal(error: super::PackageCollectionError, prefix: RetainedCloneProgress) -> ValueError {
    match error {
        super::PackageCollectionError::Intake(error) => refusal(error, prefix),
        super::PackageCollectionError::Value(error) => { let progress = prefix.saturating_add(error.retained_progress()); error.with_retained_progress(progress) },
    }
}
fn grant(demand: RetirementDemand, items: usize, work: u64, cx: &StepContext<'_>) -> bool {
    let g = cx.retained_grant();
    g.maximum_items >= items && g.maximum_copy_bytes >= demand.copy_bytes && g.maximum_capacity_bytes >= demand.capacity_bytes
        && g.maximum_release_bytes >= demand.release_bytes && g.maximum_depth >= demand.depth && cx.fuel_remaining() >= work
}

impl SourcePreflight {
    /// 🎟️ Admits the fixed cursor only under the settled original construction Source.
    pub fn admit(&mut self, source: &StableSource<Files>, ordinal: usize, accepted_bytes: usize, accepted_files: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        if !source.owns(cx) { return Err(invalid("archive source owner changed").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        let bytes = &files.get(ordinal).ok_or_else(|| invalid("archive ordinal is absent"))?.1;
        let owner = source as *const _ as usize; let table = files.as_ptr() as usize; let count = files.len();
        let pointer = bytes.as_ptr() as usize; let length = bytes.len(); let binding = OriginalSourceBinding::borrow(cx);
        let incoming = Capture { binding, epoch, owner, table, count, ordinal, bytes: pointer, length, accepted_bytes, accepted_files };
        if let Some(capture) = self.capture {
            capture.validate(source, ordinal, cx)?;
            if capture.table != table || capture.count != count || capture.bytes != pointer || capture.length != length || capture.accepted_bytes != accepted_bytes || capture.accepted_files != accepted_files {
                return Err(invalid("archive original bytes changed before settlement").into());
            }
        } else {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Capture>>(), depth: 1, ..Default::default() };
            if !grant(demand, 1, 1, cx) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); self.capture = Some(incoming);
        }
        if let Some(cursor) = &self.cursor { cursor.validate(source, ordinal, files, cx)?; }
        let copy = size_of::<Cursor>() + size_of::<Option<Cursor>>();
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 };
        admit_original_construction_settled(cx, &mut self.admission, &mut self.cursor, demand, 64, |scope, _| {
            let mut work = 0;
            let result = (|| {
                scope.checkpoint()?;
                if scope.remaining_work_units()? < 64 { return Err(invalid("archive constructor lacks original Work")); }
                work = 64;
                let intake = PackageIntake::new(length, accepted_bytes, accepted_files).map_err(|error| refusal(error, Default::default()))?;
                Ok((Cursor { binding, epoch, owner, table, count, ordinal, bytes: pointer, length, intake, path: Vec::new(), closing: false, faulted: false, confirmed: false },
                    RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
            })();
            RetainedWorkOutcome { result, work }
        })
    }

    /// ⏩️ Advances at most one directory byte on the same settled source.
    pub fn advance(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() { return Ok(false); }
        let cursor = self.cursor.as_mut().ok_or_else(|| invalid("archive preflight is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if cursor.closing || cursor.faulted { return Err(invalid("archive preflight is closing or refused").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let epoch_changed = epoch != cursor.epoch;
        let Some(q) = cursor.intake.next_directory_budget(0) else {
            if !cursor.confirmed { return Err(invalid("archive preflight demand is absent").into()); }
            if epoch_changed {
                let demand = RetirementDemand { copy_bytes: size_of::<u64>(), depth: 1, ..Default::default() };
                if !grant(demand, 1, 1, cx) { return Ok(false); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1); cursor.epoch = epoch;
            }
            return Ok(true);
        };
        let extra = size_of::<bool>() * 2 + if epoch_changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: q.copy_bytes.checked_add(extra).ok_or_else(|| invalid("archive preflight copy overflow"))?, depth: 1, ..Default::default() };
        let work = (q.work as u64).checked_add(1).ok_or_else(|| invalid("archive preflight work overflow"))?;
        let items = q.items.checked_add(1).ok_or_else(|| invalid("archive preflight item overflow"))?;
        if !grant(demand, items, work + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        cursor.validate(source, ordinal, files, cx)?;
        let bytes = &files[ordinal].1;
        let loan = cx.retained_grant(); let binding = cursor.binding;
        let Some((result, performed)) = cx.with_original_source_effect(loan, |cx, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < items || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            Ok(Some((|| {
            if !effect.performed(1)? { return Err(invalid("archive metadata exceeded original Work")); }
            let mut can_continue = || !cx.should_yield() && !cx.is_cancelled() && binding.matches(cx) && cx.original_source_epoch() == Some(epoch);
            let (step, outcome) = cursor.intake.directory_step(bytes, q, &mut can_continue);
            let mut progress = RetainedCloneProgress { copied_items: step.items + 1, copied_bytes: step.copy_bytes + extra, ..Default::default() };
            if !effect.performed(step.work as u64)? { return Err(invalid("archive scan exceeded original Work").with_retained_progress(progress)); }
            if epoch_changed { cursor.epoch = epoch; }
            match outcome {
                Ok(()) => Ok(RetainedCloneStep::Progress(progress)),
                Err(error) => { cursor.faulted = true; progress.copied_items = progress.copied_items.max(1); Err(refusal(error, progress)) }
            }
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        let posted = receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed });
        if let Err(error) = posted { cursor.faulted = true; return Err(error); }
        if cursor.intake.stage() == PackageIntakeStage::Restart { cursor.confirmed = true; }
        Ok(cursor.confirmed)
    }

    /// 🧭️ Advances the same preflight cursor to its first normalized candidate.
    pub fn advance_candidate(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() { return Ok(false); }
        let cursor = self.cursor.as_mut().ok_or_else(|| invalid("archive preflight is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if !cursor.confirmed || cursor.closing || cursor.faulted { return Err(invalid("archive candidate is unavailable").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        if cursor.intake.stage() == PackageIntakeStage::AwaitAdmission {
            let Some(files) = source.source(cx)? else { return Ok(false); };
            cursor.validate(source, ordinal, files, cx)?;
            return Ok(true);
        }
        if cursor.intake.stage() == PackageIntakeStage::Done { return Ok(false); }
        let stage = cursor.intake.stage();
        let allocating = stage == PackageIntakeStage::Path && cursor.path.capacity() == 0;
        let (copy, capacity, work, items) = if allocating {
            (2 * size_of::<Vec<u8>>(), u16::MAX as usize, 1, 1)
        } else if stage == PackageIntakeStage::Restart {
            let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("archive restart demand is absent"))?;
            (q.copy_bytes, 0, q.work as u64, q.items)
        } else if stage == PackageIntakeStage::Directory {
            let q = cursor.intake.next_directory_budget(0).ok_or_else(|| invalid("archive directory demand is absent"))?;
            (q.copy_bytes, 0, q.work as u64, q.items)
        } else if stage == PackageIntakeStage::Path {
            let q = cursor.intake.next_path_budget(0).ok_or_else(|| invalid("archive path demand is absent"))?;
            let grow = usize::from(cursor.path.len() < u16::MAX as usize);
            (q.copy_bytes + grow, 0, q.work as u64 + grow as u64, q.items + grow)
        } else { return Err(invalid("archive candidate stage is invalid").into()); };
        let epoch_changed = epoch != cursor.epoch;
        let demand = RetirementDemand { copy_bytes: copy.checked_add(if epoch_changed { size_of::<u64>() } else { 0 }).ok_or_else(|| invalid("archive candidate copy overflow"))?, capacity_bytes: capacity, depth: 1, ..Default::default() };
        let work = work + u64::from(epoch_changed); let items = items + usize::from(epoch_changed);
        if !grant(demand, items, work + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        cursor.validate(source, ordinal, files, cx)?;
        let bytes = &files[ordinal].1; let binding = cursor.binding; let loan = cx.retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(loan, |cx, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < items || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            Ok(Some((|| {
                let mut progress = RetainedCloneProgress::default();
                if epoch_changed {
                    if !effect.performed(1)? { return Err(invalid("archive candidate epoch exceeded Work")); }
                    cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += size_of::<u64>();
                }
                if allocating {
                    if effect.actual().is_some() { return Err(invalid("archive path allocation marker is occupied").with_retained_progress(progress)); }
                    if !effect.performed(1)? { return Err(invalid("archive path allocation exceeded Work").with_retained_progress(progress)); }
                    *effect.actual() = Some(0);
                    let result = cursor.path.try_reserve_exact(u16::MAX as usize);
                    let allocated = cursor.path.capacity(); *effect.actual() = Some(allocated);
                    progress.copied_items += 1; progress.copied_bytes += copy; progress.retained_capacity_bytes += allocated;
                    if result.is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "archive path allocation failed").with_retained_progress(progress)); }
                    if allocated > effect.grant().maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "archive path allocation exceeded grant").with_retained_progress(progress)); }
                } else if stage == PackageIntakeStage::Restart {
                    let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("archive restart demand changed"))?;
                    if !effect.performed(q.work as u64)? { return Err(invalid("archive restart exceeded Work").with_retained_progress(progress)); }
                    let (step, outcome) = cursor.intake.restart(q); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                    if let Err(error) = outcome { return Err(refusal(error, progress)); }
                } else if stage == PackageIntakeStage::Directory {
                    let q = cursor.intake.next_directory_budget(0).ok_or_else(|| invalid("archive directory demand changed"))?;
                    let mut ongoing = || !cx.should_yield() && !cx.is_cancelled() && binding.matches(cx) && cx.original_source_epoch() == Some(epoch);
                    let (step, outcome) = cursor.intake.directory_step(bytes, q, &mut ongoing); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                    if !effect.performed(step.work as u64)? { return Err(invalid("archive directory exceeded Work").with_retained_progress(progress)); }
                    if let Err(error) = outcome { return Err(refusal(error, progress)); }
                } else {
                    if cursor.path.len() < u16::MAX as usize {
                        if !effect.performed(1)? { return Err(invalid("archive path growth exceeded Work").with_retained_progress(progress)); }
                        cursor.path.push(0); progress.copied_items += 1; progress.copied_bytes += 1;
                    }
                    let q = cursor.intake.next_path_budget(0).ok_or_else(|| invalid("archive path demand changed"))?;
                    let mut ongoing = || !cx.should_yield() && !cx.is_cancelled() && binding.matches(cx) && cx.original_source_epoch() == Some(epoch);
                    let (step, outcome) = cursor.intake.path_step(bytes, &mut cursor.path, q, &mut ongoing); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                    if !effect.performed(step.work as u64)? { return Err(invalid("archive path exceeded Work").with_retained_progress(progress)); }
                    if let Err(error) = outcome { return Err(refusal(error, progress)); }
                    if step.required_capacity.is_some() && cursor.path.len() == u16::MAX as usize { return Err(invalid("archive normalized path exceeds ZIP name limit").with_retained_progress(progress)); }
                }
                Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed }) { cursor.faulted = true; return Err(error); }
        Ok(cursor.intake.stage() == PackageIntakeStage::AwaitAdmission)
    }

    /// 📦️ Borrows settled file and declared-byte totals under the same live Source.
    pub fn total(&self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<(usize, usize)>, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() { return Ok(None); }
        let Some(cursor) = &self.cursor else { return Ok(None); };
        cursor.validate_owner(source, ordinal, cx)?;
        if !cursor.confirmed || cursor.closing || cursor.faulted || cx.is_cancelled() || cx.should_yield() || cx.original_source_epoch() != Some(cursor.epoch) { return Ok(None); }
        let demand = RetirementDemand { copy_bytes: size_of::<(usize, usize)>(), depth: 1, ..Default::default() };
        if !grant(demand, 1, 1, cx) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1); Ok(Some((cursor.intake.archive_file_count(), cursor.intake.archive_raw_bytes())))
    }

    /// ♻️ Returns constructor and fixed cursor custody under the original Source even after cancellation.
    pub fn close(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(capture) = self.capture { capture.validate(source, ordinal, cx)?; }
        if !self.admission.terminal_is_empty() { self.admission.close_step(cx)?; return Ok(false); }
        let Some(cursor) = self.cursor.as_mut() else {
            if self.capture.is_none() { return Ok(true); }
            if cx.retirement_should_yield() { return Ok(false); }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Capture>>(), depth: 1, ..Default::default() };
            if !grant(demand, 1, 1, cx) { return Ok(false); }
            let loan = cx.retained_grant();
            let Some((result, performed)) = cx.with_original_source_effect(loan, |_, effect| {
                if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < 1 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("archive capture release exceeded original Work")); }
                Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
            })? else { return Ok(false); };
            let Some(step) = result? else { return Ok(false); };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work: performed })?;
            self.capture = None; return Ok(true);
        };
        cursor.validate_owner(source, ordinal, cx)?;
        if cx.retirement_should_yield() { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let epoch_changed = epoch != cursor.epoch;
        let (base, units, items, finish) = if !cursor.closing {
            (RetirementDemand { copy_bytes: size_of::<PackageIntakeStage>() + 1, depth: 1, ..Default::default() }, 1, 1, false)
        } else if let Some(q) = cursor.intake.next_close_demand() {
            (RetirementDemand { copy_bytes: q.copy_bytes, release_bytes: q.release_bytes, depth: 1, ..Default::default() }, q.work, q.items, false)
        } else if cursor.intake.terminal_is_empty() {
            (RetirementDemand { copy_bytes: size_of::<Option<Cursor>>() + size_of::<u64>(), release_bytes: cursor.path.capacity(), depth: 1, ..Default::default() }, 2, 2, true)
        } else { return Err(invalid("archive close demand is absent").into()); };
        let extra = if epoch_changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| invalid("archive close copy overflow"))?, ..base };
        let work = units.checked_add(u64::from(epoch_changed)).ok_or_else(|| invalid("archive close work overflow"))?;
        let items = items + usize::from(epoch_changed);
        if !grant(demand, items, work, cx) { return Ok(false); }
        let loan = cx.retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < items || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            Ok(Some((|| {
            let mut progress = RetainedCloneProgress::default();
            if epoch_changed {
                if !effect.performed(1)? { return Err(invalid("archive close epoch exceeded original Work")); }
                cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += extra;
            }
            if !cursor.closing {
                if !effect.performed(1)? { return Err(invalid("archive close start exceeded original Work").with_retained_progress(progress)); }
                cursor.intake.begin_close(); cursor.closing = true;
                progress.copied_items += 1; progress.copied_bytes += base.copy_bytes;
            } else if !finish {
                let q = cursor.intake.next_close_demand().ok_or_else(|| invalid("archive close demand changed"))?;
                let step = cursor.intake.close_step(q).map_err(|_| invalid("archive close refused").with_retained_progress(progress))?;
                progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes; progress.released_bytes += step.released_bytes;
                if !effect.performed(step.work)? { return Err(invalid("archive close exceeded original Work").with_retained_progress(progress)); }
            } else {
                if !effect.performed(2)? { return Err(invalid("archive close transfer exceeded original Work").with_retained_progress(progress)); }
                progress.copied_items += 2; progress.copied_bytes += base.copy_bytes; progress.released_bytes += cursor.path.capacity();
                cursor.path = Vec::new();
            }
            Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
        if finish {
            let epoch = cursor.epoch;
            self.capture.as_mut().ok_or_else(|| invalid("archive capture disappeared"))?.epoch = epoch;
            self.cursor = None;
        }
        Ok(false)
    }

    /// 📏️ Quotes the next close frontier, allowing one paid newer epoch.
    pub fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        let epoch = size_of::<u64>();
        if let Some(cursor) = &self.cursor {
            let base = if !cursor.closing {
                RetirementDemand { copy_bytes: size_of::<PackageIntakeStage>() + 1, depth: 1, ..Default::default() }
            } else if let Some(q) = cursor.intake.next_close_demand() {
                RetirementDemand { copy_bytes: q.copy_bytes, release_bytes: q.release_bytes, depth: 1, ..Default::default() }
            } else if cursor.intake.terminal_is_empty() {
                RetirementDemand { copy_bytes: size_of::<Option<Cursor>>() + size_of::<u64>(), release_bytes: cursor.path.capacity(), depth: 1, ..Default::default() }
            } else { return Err(invalid("archive close demand is absent")); };
            return Ok(RetirementDemand { copy_bytes: base.copy_bytes.checked_add(epoch).ok_or_else(|| invalid("archive close demand overflow"))?, ..base });
        }
        Ok(if self.capture.is_some() { RetirementDemand { copy_bytes: size_of::<Option<Capture>>(), depth: 1, ..Default::default() } } else { Default::default() })
    }

    /// 🎟️ Reports that the cursor's original construction has settled.
    pub fn admitted(&self) -> bool { self.admission.terminal_is_empty() && self.cursor.is_some() }

    /// ✅️ Reports only the settled envelope phase, not a complete import.
    pub fn confirmed(&self) -> bool {
        self.admission.terminal_is_empty() && self.cursor.as_ref().is_some_and(|cursor| cursor.confirmed && !cursor.closing && !cursor.faulted)
    }

    pub fn empty(&self) -> bool { self.capture.is_none() && self.admission.terminal_is_empty() && self.cursor.is_none() }
}

/// 📦️ A single original package owns both its prior indexed members and archive envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArchiveContinuation { Pending, Candidate, Complete }

pub(crate) struct SourcePackage {
    admission: OriginalConstructionAdmission,
    capture: Option<Capture>,
    collection: Option<super::PackageCollection>,
    envelope: SourcePreflight,
    ledger_bound: bool,
    decision: Option<super::PackagePathAdmission>,
    reserved: bool,
    handed_off: bool,
    member: semio_framework_value::retirement::controlled::ControlledRetirement<super::PackageMemberBytes>,
    staged: semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::paged::PagedBytes<{1 << 30}>>,
    body_issued: bool, body_adopted: bool, committed: bool, continuing: bool, archive_finished: bool,
    buffer: [u8; 128], filled: usize, flushed: usize,
    retirement: semio_framework_value::retirement::controlled::ControlledRetirement<super::PackageSnapshotInput>,
    #[cfg(any(test, feature = "testing"))]
    root: super::super::root_policy::selector::PackageRootSelection,
    #[cfg(any(test, feature = "testing"))]
    wire: root_wire::WireRead,
}
impl Default for SourcePackage {
    fn default() -> Self { Self { admission: Default::default(), capture: None, collection: None, envelope: Default::default(), ledger_bound: false, decision: None, reserved: false, handed_off: false, member: semio_framework_value::retirement::controlled::ControlledRetirement::empty(), staged: semio_framework_value::retirement::controlled::ControlledRetirement::empty(), body_issued: false, body_adopted: false, committed: false, continuing: false, archive_finished: false, buffer: [0; 128], filled: 0, flushed: 0, retirement: semio_framework_value::retirement::controlled::ControlledRetirement::empty(),
        #[cfg(any(test, feature = "testing"))]
        root: Default::default(),
        #[cfg(any(test, feature = "testing"))]
        wire: Default::default(),
    } }
}
impl SourcePackage {
    fn admit(&mut self, source: &StableSource<Files>, ordinal: usize, original: &mut Option<super::PackageCollection>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(capture) = self.capture { capture.validate(source, ordinal, cx)?; }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        let bytes = &files.get(ordinal).ok_or_else(|| invalid("package archive ordinal is absent"))?.1;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if !source.owns(cx) { return Err(invalid("package source owner changed").into()); }
        if let Some(capture) = self.capture {
            if capture.table != files.as_ptr() as usize || capture.count != files.len() || capture.bytes != bytes.as_ptr() as usize || capture.length != bytes.len() { return Err(invalid("package archive bytes changed").into()); }
        } else {
            original.as_ref().ok_or_else(|| invalid("original package collection is absent"))?;
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Capture>>(), depth: 1, ..Default::default() };
            if !grant(demand, 1, 1, cx) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
            self.capture = Some(Capture { binding: OriginalSourceBinding::borrow(cx), epoch, owner: source as *const _ as usize, table: files.as_ptr() as usize, count: files.len(), ordinal, bytes: bytes.as_ptr() as usize, length: bytes.len(), accepted_bytes: 0, accepted_files: 0 });
        }
        let copy = size_of::<super::PackageCollection>() + size_of::<Option<super::PackageCollection>>();
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: 0, release_bytes: 0, depth: 1 };
        admit_original_construction_settled(cx, &mut self.admission, &mut self.collection, demand, 1, |_, _| {
            let result = original.take().ok_or_else(|| invalid("original package collection vanished"));
            RetainedWorkOutcome { result: result.map(|collection| (collection, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })), work: 1 }
        })
    }
    fn preflight(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        if !self.admission.terminal_is_empty() { return Ok(false); }
        let collection = self.collection.as_ref().ok_or_else(|| invalid("package collection is absent"))?;
        if !self.ledger_bound {
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !grant(demand, 1, 1, cx) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
            let capture = self.capture.as_mut().ok_or_else(|| invalid("package capture is absent"))?;
            capture.accepted_files = collection.files(); capture.accepted_bytes = collection.bytes(); self.ledger_bound = true;
            return Ok(false);
        }
        if collection.files() != capture.accepted_files || collection.bytes() != capture.accepted_bytes { return Err(invalid("package ledger changed before archive admission").into()); }
        if !self.envelope.admitted() { return self.envelope.admit(source, ordinal, collection.bytes(), collection.files(), cx).map(|_| false); }
        self.envelope.advance(source, ordinal, cx)
    }
    fn candidate(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        if !self.envelope.confirmed() { return Err(invalid("archive envelope is not confirmed").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.envelope.cursor.as_ref().is_some_and(|cursor| cursor.intake.stage() == PackageIntakeStage::Local) {
            let Some(files) = source.source(cx)? else { return Ok(false); };
            self.envelope.cursor.as_ref().ok_or_else(|| invalid("archive cursor is absent"))?.validate(source, ordinal, files, cx)?; return Ok(true);
        }
        if self.envelope.cursor.as_ref().is_none_or(|cursor| cursor.intake.stage() != PackageIntakeStage::AwaitAdmission) {
            self.envelope.advance_candidate(source, ordinal, cx)?; return Ok(false);
        }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let collection = self.collection.as_mut().ok_or_else(|| invalid("package collection is absent"))?;
        let cursor = self.envelope.cursor.as_mut().ok_or_else(|| invalid("archive cursor is absent"))?;
        let (action, base, units, count, extra) = if self.decision.is_none() && !collection.path_started() {
            (0, super::PackageCollection::begin_path_demand(), 1, 1, 0)
        } else if self.decision.is_none() && !collection.path_done() {
            let (demand, work) = collection.path_demand()?.ok_or_else(|| invalid("package path demand is absent"))?;
            (1, demand, work, 1, 0)
        } else if self.decision.is_none() {
            (2, super::PackageSnapshotInput::finish_probe_demand(), 1, 1, size_of::<Option<super::PackagePathAdmission>>())
        } else if self.decision == Some(super::PackagePathAdmission::Unique) && !self.reserved {
            (3, super::PackageCollection::member_transition_demand(), 1, 1, size_of::<bool>())
        } else {
            let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("package admission demand is absent"))?;
            (4, RetirementDemand { copy_bytes: q.copy_bytes, depth: 1, ..Default::default() }, q.work as u64, q.items, 0)
        };
        let additional = usize::from(extra != 0);
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let changed = epoch != cursor.epoch; let epoch_copy = if changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).and_then(|copy| copy.checked_add(epoch_copy)).ok_or_else(|| invalid("package candidate copy overflow"))?, ..base };
        let units = units + additional as u64 + u64::from(changed); let count = count + additional + usize::from(changed);
        if !grant(demand, count, units + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?;
        let len = cursor.intake.path_len().ok_or_else(|| invalid("normalized candidate is absent"))?;
        let key = cursor.path.get(..len).ok_or_else(|| invalid("normalized candidate changed"))?;
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < count || effect.remaining_work_units()? < units || !effect.funds(demand, units)? { return Ok(None); }
            Ok(Some((|| {
                let mut progress = RetainedCloneProgress::default();
                if changed {
                    if !effect.performed(1)? { return Err(invalid("package candidate epoch exceeded Work")); }
                    cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += epoch_copy;
                }
                if additional != 0 {
                    if !effect.performed(1)? { return Err(invalid("package candidate frame exceeded Work")); }
                    progress.copied_items += 1; progress.copied_bytes += extra;
                }
                match action {
                    0 => { let Some(step) = collection.begin_path(key, effect).map_err(|error| collection_refusal(error, progress))? else { return Err(invalid("funded package path begin was denied").with_retained_progress(progress)); }; progress.copied_items += step.copied_items; progress.copied_bytes += step.copied_bytes; },
                    1 => { let step = collection.advance_path(key, effect).map_err(|error| collection_refusal(error, progress))?; progress.copied_items += step.copied_items; progress.copied_bytes += step.copied_bytes; progress.retained_capacity_bytes += step.retained_capacity_bytes; progress.released_bytes += step.released_bytes; },
                    2 => { let Some((step, found)) = collection.finish_path(effect).map_err(|error| collection_refusal(error, progress))? else { return Err(invalid("funded package path finish was denied").with_retained_progress(progress)); }; self.decision = Some(if found.is_some() { super::PackagePathAdmission::Duplicate } else { super::PackagePathAdmission::Unique }); progress.copied_items += step.copied_items; progress.copied_bytes += step.copied_bytes; },
                    3 => { let Some(step) = collection.begin_member(cursor.intake.member_raw_bytes(), effect).map_err(|error| collection_refusal(error, progress))? else { return Err(invalid("funded package member reservation was denied").with_retained_progress(progress)); }; self.reserved = true; progress.copied_items += step.copied_items; progress.copied_bytes += step.copied_bytes; },
                    _ => { let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("package admission demand changed"))?; if !effect.performed(q.work as u64)? { return Err(invalid("package admission exceeded Work").with_retained_progress(progress)); } let (step, outcome) = cursor.intake.admit_path(self.decision.ok_or_else(|| invalid("package path decision is absent"))?, q); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes; if let Err(error) = outcome { return Err(refusal(error, progress)); } },
                }
                Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work }) { cursor.faulted = true; return Err(error); }
        Ok(cursor.intake.stage() == PackageIntakeStage::Local)
    }
    fn local(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        let cursor = self.envelope.cursor.as_mut().ok_or_else(|| invalid("archive cursor is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if cursor.closing || cursor.faulted { return Err(invalid("archive local validation is unavailable").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let stage = cursor.intake.stage();
        if stage == PackageIntakeStage::Decode { return Ok(true); }
        let (base, units, count) = if stage == PackageIntakeStage::Local {
            let q = cursor.intake.next_local_budget(0).ok_or_else(|| invalid("local ZIP demand is absent"))?;
            (RetirementDemand { copy_bytes: q.copy_bytes, depth: 1, ..Default::default() }, q.work as u64, q.items)
        } else if stage == PackageIntakeStage::DecoderAdmission {
            let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("decoder admission demand is absent"))?;
            (RetirementDemand { copy_bytes: q.copy_bytes, depth: 1, ..Default::default() }, q.work as u64, q.items)
        } else { return Err(invalid("archive local stage is invalid").into()); };
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let changed = epoch != cursor.epoch; let extra = if changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| invalid("local ZIP copy overflow"))?, ..base };
        let units = units + u64::from(changed); let count = count + usize::from(changed);
        if !grant(demand, count, units + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?;
        let bytes = &files[ordinal].1; let binding = cursor.binding; let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |cx, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < count || effect.remaining_work_units()? < units || !effect.funds(demand, units)? { return Ok(None); }
            Ok(Some((|| {
                let mut progress = RetainedCloneProgress::default();
                if changed {
                    if !effect.performed(1)? { return Err(invalid("local ZIP epoch exceeded Work")); }
                    cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += extra;
                }
                if stage == PackageIntakeStage::Local {
                    let q = cursor.intake.next_local_budget(0).ok_or_else(|| invalid("local ZIP demand changed"))?;
                    let mut ongoing = || !cx.should_yield() && !cx.is_cancelled() && binding.matches(cx) && cx.original_source_epoch() == Some(epoch);
                    let (step, outcome) = cursor.intake.local_step(bytes, q, &mut ongoing); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                    if !effect.performed(step.work as u64)? { return Err(invalid("local ZIP exceeded Work").with_retained_progress(progress)); }
                    if let Err(error) = outcome { return Err(refusal(error, progress)); }
                } else {
                    let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("decoder admission demand changed"))?;
                    if !effect.performed(q.work as u64)? { return Err(invalid("decoder admission exceeded Work").with_retained_progress(progress)); }
                    let (step, outcome) = cursor.intake.admit_decoder(q); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                    if let Err(error) = outcome { return Err(refusal(error, progress)); }
                }
                Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work }) { cursor.faulted = true; return Err(error); }
        Ok(cursor.intake.stage() == PackageIntakeStage::Decode)
    }
    fn verify_member(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        let cursor = self.envelope.cursor.as_mut().ok_or_else(|| invalid("archive cursor is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if cursor.closing || cursor.faulted { return Err(invalid("archive verification is unavailable").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let stage = cursor.intake.stage();
        if stage == PackageIntakeStage::MemberReady {
            if self.flushed != self.filled || !self.member.original().is_some_and(super::PackageMemberBytes::is_complete) { return Err(invalid("verified member output is incomplete").into()); }
            return Ok(true);
        }
        if !matches!(stage, PackageIntakeStage::Decode | PackageIntakeStage::CloseEntry) { return Err(invalid("archive verification stage is invalid").into()); }
        let member = self.member.original();
        let (action, base, units, count) = if member.is_none() {
            (0, RetirementDemand { copy_bytes: 2 * size_of::<super::PackageMemberBytes>() + size_of::<Option<super::PackageMemberBytes>>(), depth: 1, ..Default::default() }, 1, 1)
        } else if self.flushed != self.filled && member.unwrap().bytes().reserved_byte_slots() == 0 {
            let (demand, work) = member.unwrap().next_append_demand()?.ok_or_else(|| invalid("member page demand is absent"))?;
            (1, demand, work, 1)
        } else if self.flushed != self.filled {
            let (count, demand, work) = member.unwrap().next_span_demand(self.filled - self.flushed)?.ok_or_else(|| invalid("member span demand is absent"))?;
            (2, RetirementDemand { copy_bytes: demand.copy_bytes.checked_add(size_of::<usize>()).ok_or_else(|| invalid("member span copy overflow"))?, ..demand }, work + 1, count + 1)
        } else if stage == PackageIntakeStage::CloseEntry {
            let q = cursor.intake.next_close_demand().ok_or_else(|| invalid("member decoder close demand is absent"))?;
            (3, RetirementDemand { copy_bytes: q.copy_bytes, release_bytes: q.release_bytes, depth: 1, ..Default::default() }, q.work, q.items)
        } else if let Some((demand, work)) = cursor.intake.history_funding_demand() {
            (4, demand, work, 1)
        } else {
            let range = cursor.intake.data_range().ok_or_else(|| invalid("member decoder range is absent"))?;
            let start = range.start.checked_add(cursor.intake.compressed_read().ok_or_else(|| invalid("member decoder offset is absent"))?).ok_or_else(|| invalid("member decoder offset overflow"))?;
            let q = cursor.intake.next_decode_budget(start < range.end, true, 0, 0).ok_or_else(|| invalid("member decoder demand is absent"))?;
            (5, RetirementDemand { copy_bytes: q.copy_bytes.checked_add(2 * size_of::<usize>()).ok_or_else(|| invalid("member decoder copy overflow"))?, depth: 1, ..Default::default() }, q.work + 1, q.actions + 1)
        };
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let changed = epoch != cursor.epoch; let extra = if changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| invalid("verification copy overflow"))?, ..base };
        let units = units + u64::from(changed); let count = count + usize::from(changed);
        if !grant(demand, count, units + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?;
        let bytes = &files[ordinal].1; let binding = cursor.binding; let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |cx, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < count || effect.remaining_work_units()? < units || !effect.funds(demand, units)? { return Ok(None); }
            Ok(Some((|| {
                let mut progress = RetainedCloneProgress::default();
                if changed {
                    if !effect.performed(1)? { return Err(invalid("verification epoch exceeded Work")); }
                    cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += extra;
                }
                match action {
                    0 => {
                        if !effect.performed(1)? { return Err(invalid("member preparation exceeded Work").with_retained_progress(progress)); }
                        let member = super::PackageMemberBytes::new(cursor.intake.member_raw_bytes()).map_err(|error| refusal(error, progress))?;
                        *self.member.original_slot_mut().ok_or_else(|| invalid("member owner is closing").with_retained_progress(progress))? = Some(member);
                        progress.copied_items += 1; progress.copied_bytes += base.copy_bytes;
                    },
                    1 => {
                        let member = self.member.original_mut().ok_or_else(|| invalid("member owner is absent"))?;
                        let step = member.reserve(effect).map_err(|error| { let receipt = progress.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })?;
                        progress = progress.checked_add(step)?;
                    },
                    2 => {
                        if !effect.performed(1)? { return Err(invalid("member span frame exceeded Work").with_retained_progress(progress)); }
                        progress.copied_items += 1; progress.copied_bytes += size_of::<usize>();
                        let member = self.member.original_mut().ok_or_else(|| invalid("member owner is absent").with_retained_progress(progress))?;
                        let turn = member.append_span(&self.buffer[self.flushed..self.filled], effect).map_err(|error| refusal(error, progress))?;
                        let Some((count, step)) = turn.result.map_err(|error| { let receipt = progress.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })? else { return Err(invalid("funded member span was denied").with_retained_progress(progress)); };
                        self.flushed += count; progress = progress.checked_add(step)?;
                    },
                    3 => {
                        let q = cursor.intake.next_close_demand().ok_or_else(|| invalid("member decoder close demand changed"))?;
                        let step = cursor.intake.close_step(q).map_err(|error| refusal(error, progress))?;
                        progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes; progress.released_bytes += step.released_bytes;
                        if !effect.performed(step.work)? { return Err(invalid("member decoder close exceeded Work").with_retained_progress(progress)); }
                    },
                    4 => {
                        let turn = cursor.intake.reserve_history_funded(effect);
                        let step = turn.result.map_err(|error| match error {
                            semio_framework_deflate::RetainedInflateFundedError::Work(error) => { let receipt = progress.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) },
                            semio_framework_deflate::RetainedInflateFundedError::Allocation { error, progress: allocation } => ValueError::literal(error.kind, error.reason).with_retained_progress(progress.saturating_add(allocation)),
                        })?;
                        progress = progress.checked_add(step)?;
                    },
                    _ => {
                        let range = cursor.intake.data_range().ok_or_else(|| invalid("member decoder range changed").with_retained_progress(progress))?;
                        let start = range.start.checked_add(cursor.intake.compressed_read().ok_or_else(|| invalid("member decoder offset changed"))?).ok_or_else(|| invalid("member decoder offset overflow"))?;
                        let q = cursor.intake.next_decode_budget(start < range.end, true, 0, 0).ok_or_else(|| invalid("member decoder demand changed"))?;
                        let input = bytes.get(start..range.end).ok_or_else(|| invalid("member source range changed"))?;
                        if !effect.performed(1)? { return Err(invalid("member decoder frame exceeded Work").with_retained_progress(progress)); }
                        progress.copied_items += 1; progress.copied_bytes += 2 * size_of::<usize>();
                        let mut ongoing = || !cx.should_yield() && !cx.is_cancelled() && binding.matches(cx) && cx.original_source_epoch() == Some(epoch);
                        let (step, outcome) = cursor.intake.decode_step(input, true, &mut self.buffer, q, &mut ongoing); self.filled = step.written; self.flushed = 0;
                        progress.copied_items += step.actions; progress.copied_bytes += step.copy_bytes;
                        if !effect.performed(step.work)? { return Err(invalid("member decoder exceeded Work").with_retained_progress(progress)); }
                        if let Err(error) = outcome { return Err(refusal(error, progress)); }
                    },
                }
                Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work }) { cursor.faulted = true; return Err(error); }
        if cursor.intake.stage() == PackageIntakeStage::MemberReady && (self.flushed != self.filled || !self.member.original().is_some_and(super::PackageMemberBytes::is_complete)) { return Err(invalid("verified member output is incomplete").into()); }
        Ok(cursor.intake.stage() == PackageIntakeStage::MemberReady)
    }
    fn commit_verified(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        let cursor = self.envelope.cursor.as_mut().ok_or_else(|| invalid("archive cursor is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if cursor.closing || cursor.faulted || cursor.intake.stage() != PackageIntakeStage::MemberReady { return Err(invalid("verified member is unavailable").into()); }
        if self.committed {
            let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?; return Ok(true);
        }
        let collection = self.collection.as_mut().ok_or_else(|| invalid("package collection is absent"))?;
        let (action, base, units, count) = if !self.body_issued {
            let member = self.member.original().ok_or_else(|| invalid("verified body is absent"))?;
            if self.flushed != self.filled || !member.is_complete() { return Err(invalid("verified body is incomplete").into()); }
            (0, member.handoff_demand().ok_or_else(|| invalid("verified body demand is absent"))?, 1, 1)
        } else if !self.body_adopted {
            if let Some((demand, work)) = collection.member_slot_demand()? { (1, demand, work, 1) }
            else { (2, collection.member_adoption_demand(self.staged.original_slot())?, 2, 1) }
        } else { (3, super::PackageCollection::member_transition_demand(), 1, 1) };
        let frame = usize::from(action != 1);
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let changed = epoch != cursor.epoch; let epoch_copy = if changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(frame * size_of::<bool>()).and_then(|copy| copy.checked_add(epoch_copy)).ok_or_else(|| invalid("verified transfer copy overflow"))?, ..base };
        let units = units + frame as u64 + u64::from(changed); let count = count + frame + usize::from(changed);
        if !grant(demand, count, units + 1, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?;
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < count || effect.remaining_work_units()? < units || !effect.funds(demand, units)? { return Ok(None); }
            Ok(Some((|| {
                let mut progress = RetainedCloneProgress::default();
                if changed {
                    if !effect.performed(1)? { return Err(invalid("verified transfer epoch exceeded Work")); }
                    cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += epoch_copy;
                }
                if frame != 0 {
                    if !effect.performed(1)? { return Err(invalid("verified transfer frame exceeded Work")); }
                    progress.copied_items += 1; progress.copied_bytes += size_of::<bool>();
                }
                match action {
                    0 => {
                        let output = self.staged.original_slot_mut().ok_or_else(|| invalid("verified body receiver is closing").with_retained_progress(progress))?;
                        let member = self.member.original_mut().ok_or_else(|| invalid("verified body disappeared").with_retained_progress(progress))?;
                        let Some(step) = member.handoff(output, effect).map_err(|error| { let receipt = progress.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })? else { return Err(invalid("funded verified handoff was denied").with_retained_progress(progress)); };
                        self.body_issued = true; progress = progress.checked_add(step)?;
                    },
                    1 => {
                        let step = collection.reserve_member_slot(effect).map_err(|error| collection_refusal(error, progress))?;
                        progress = progress.checked_add(step)?;
                    },
                    2 => {
                        let body = self.staged.original_slot_mut().ok_or_else(|| invalid("verified body receiver is closing").with_retained_progress(progress))?;
                        let Some(step) = collection.adopt_verified_member(body, effect).map_err(|error| collection_refusal(error, progress))? else { return Err(invalid("funded verified adoption was denied").with_retained_progress(progress)); };
                        self.body_adopted = true; progress = progress.checked_add(step)?;
                    },
                    _ => {
                        let Some(step) = collection.commit_member(effect).map_err(|error| collection_refusal(error, progress))? else { return Err(invalid("funded verified commit was denied").with_retained_progress(progress)); };
                        self.committed = true; progress = progress.checked_add(step)?;
                    },
                }
                Ok(RetainedCloneStep::Progress(progress))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work }) { cursor.faulted = true; return Err(error); }
        Ok(self.committed)
    }
    fn next_archive(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<ArchiveContinuation, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(ArchiveContinuation::Pending); }
        if self.committed {
            if !self.member.terminal_is_empty() { super::stable_source::retirement_step(&mut self.member, cx)?; return Ok(ArchiveContinuation::Pending); }
            let cursor = self.envelope.cursor.as_mut().ok_or_else(|| invalid("archive cursor is absent"))?;
            cursor.validate_owner(source, ordinal, cx)?;
            if cursor.closing || cursor.faulted { return Err(invalid("archive continuation is unavailable").into()); }
            let stage = cursor.intake.stage();
            if stage == PackageIntakeStage::MemberReady {
                let q = cursor.intake.next_transition_demand().ok_or_else(|| invalid("archive acknowledgement demand is absent"))?;
                let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
                let changed = epoch != cursor.epoch; let extra = if changed { size_of::<u64>() } else { 0 };
                let demand = RetirementDemand { copy_bytes: q.copy_bytes.checked_add(extra).ok_or_else(|| invalid("archive acknowledgement overflow"))?, depth: 1, ..Default::default() };
                let work = q.work as u64 + u64::from(changed); let items = q.items + usize::from(changed);
                if !grant(demand, items, work + 1, cx) { return Ok(ArchiveContinuation::Pending); }
                let Some(files) = source.source(cx)? else { return Ok(ArchiveContinuation::Pending); }; cursor.validate(source, ordinal, files, cx)?;
                let loan = cx.retained_grant();
                let Some((result, performed)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
                    if effect.grant().maximum_items < items || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
                    Ok(Some((|| {
                        let mut progress = RetainedCloneProgress::default();
                        if changed {
                            if !effect.performed(1)? { return Err(invalid("archive acknowledgement epoch exceeded Work")); }
                            cursor.epoch = epoch; progress.copied_items += 1; progress.copied_bytes += extra;
                        }
                        if !effect.performed(q.work as u64)? { return Err(invalid("archive acknowledgement exceeded Work").with_retained_progress(progress)); }
                        let (step, outcome) = cursor.intake.acknowledge_member(q); progress.copied_items += step.items; progress.copied_bytes += step.copy_bytes;
                        if let Err(error) = outcome { return Err(refusal(error, progress)); }
                        Ok(RetainedCloneStep::Progress(progress))
                    })()))
                })? else { return Ok(ArchiveContinuation::Pending); };
                let Some(result) = result? else { return Ok(ArchiveContinuation::Pending); };
                if let Err(error) = receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed }) { cursor.faulted = true; return Err(error); }
                return Ok(ArchiveContinuation::Pending);
            }
            if !matches!(stage, PackageIntakeStage::Directory | PackageIntakeStage::Done) { return Err(invalid("archive acknowledgement stage changed").into()); }
            let copy = size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<super::PackageMemberBytes>>() + size_of::<Option<super::PackagePathAdmission>>() + 6 * size_of::<bool>() + 2 * size_of::<usize>();
            let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
            if !grant(demand, 1, 2, cx) { return Ok(ArchiveContinuation::Pending); }
            let Some(files) = source.source(cx)? else { return Ok(ArchiveContinuation::Pending); }; cursor.validate(source, ordinal, files, cx)?;
            let loan = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<RetainedCloneStep>, ValueError> {
                if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("archive member reset exceeded Work")); }
                self.member = semio_framework_value::retirement::controlled::ControlledRetirement::empty();
                self.decision = None; self.reserved = false; self.body_issued = false; self.body_adopted = false; self.committed = false; self.continuing = true; self.filled = 0; self.flushed = 0;
                Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
            })? else { return Ok(ArchiveContinuation::Pending); };
            let Some(step) = result? else { return Ok(ArchiveContinuation::Pending); };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work })?;
            return Ok(ArchiveContinuation::Pending);
        }
        if !self.continuing { return Err(invalid("archive member has not been committed").into()); }
        let cursor = self.envelope.cursor.as_ref().ok_or_else(|| invalid("archive cursor is absent"))?; cursor.validate_owner(source, ordinal, cx)?;
        if cursor.intake.stage() == PackageIntakeStage::Done {
            return Ok(if self.complete_archive(source, ordinal, cx)? { ArchiveContinuation::Complete } else { ArchiveContinuation::Pending });
        }
        if self.candidate(source, ordinal, cx)? { Ok(ArchiveContinuation::Candidate) } else { Ok(ArchiveContinuation::Pending) }
    }

    fn complete_archive(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.archive_finished { return Ok(true); }
        let cursor = self.envelope.cursor.as_ref().ok_or_else(|| invalid("archive cursor is absent"))?;
        cursor.validate_owner(source, ordinal, cx)?;
        if cursor.intake.stage() != PackageIntakeStage::Done { return Err(invalid("archive completion preceded its central directory").into()); }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        if !grant(demand, 1, 2, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); }; cursor.validate(source, ordinal, files, cx)?;
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<RetainedCloneStep>, ValueError> {
            if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("archive completion exceeded Work")); }
            self.archive_finished = true;
            Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })? else { return Ok(false); };
        let Some(step) = result? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work })?;
        Ok(true)
    }

    fn handoff_snapshot(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, ordinal, cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let epoch_changed = epoch != capture.epoch;
        if epoch_changed && !grant(RetirementDemand { copy_bytes: size_of::<u64>(), depth: 1, ..Default::default() }, 1, 2, cx) { return Ok(false); }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        let bytes = &files.get(ordinal).ok_or_else(|| invalid("snapshot archive ordinal is absent"))?.1;
        if capture.table != files.as_ptr() as usize || capture.count != files.len() || capture.bytes != bytes.as_ptr() as usize || capture.length != bytes.len() { return Err(invalid("snapshot archive source changed").into()); }
        if epoch_changed {
            let demand = RetirementDemand { copy_bytes: size_of::<u64>(), depth: 1, ..Default::default() }; let loan = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<RetainedCloneStep>, ValueError> {
                if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("snapshot epoch exceeded Work")); }
                self.capture.as_mut().ok_or_else(|| invalid("package source disappeared"))?.epoch = epoch;
                Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
            })? else { return Ok(false); };
            let Some(step) = result? else { return Ok(false); };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work })?; return Ok(false);
        }
        if !self.archive_finished || self.committed || !self.member.terminal_is_empty() || !self.staged.terminal_is_empty() { return Err(invalid("archive snapshot is not complete").into()); }
        if !self.envelope.empty() { self.envelope.close(source, ordinal, cx)?; return Ok(false); }
        if self.handed_off { return Ok(self.retirement.original().is_some_and(super::PackageSnapshotInput::is_usable)); }
        let base = super::PackageCollection::handoff_demand(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(|| invalid("snapshot handoff copy overflow"))?, ..base };
        if !grant(demand, 2, 2, cx) { return Ok(false); }
        let collection = self.collection.as_mut().ok_or_else(|| invalid("package collection is absent"))?;
        let output = self.retirement.original_slot_mut().ok_or_else(|| invalid("snapshot receiver is closing"))?;
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<RetainedCloneStep, ValueError>>, ValueError> {
            if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
            Ok(Some((|| {
                if !effect.performed(1)? { return Err(invalid("snapshot handoff frame exceeded Work")); }
                let prefix = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
                let Some(step) = collection.handoff(true, output, effect).map_err(|error| collection_refusal(error, prefix))? else { return Err(invalid("funded snapshot handoff was denied").with_retained_progress(prefix)); };
                self.handed_off = true; Ok(RetainedCloneStep::Progress(prefix.checked_add(step)?))
            })()))
        })? else { return Ok(false); };
        let Some(result) = result? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.handed_off)
    }
    #[cfg(any(test, feature = "testing"))]
    fn select_root(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        self.root_turn(source, ordinal, false, cx)
    }

    #[cfg(any(test, feature = "testing"))]
    fn root_turn(&mut self, source: &StableSource<Files>, ordinal: usize, closing: bool, cx: &mut StepContext<'_>) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        let capture = self.capture.ok_or_else(|| invalid("package source is absent"))?;
        capture.validate(source, ordinal, cx)?;
        if !self.handed_off || !self.archive_finished || !self.envelope.empty() { return Err(invalid("snapshot source is not settled").into()); }
        if let Some(winner) = self.root.released_winner() { return Ok(Some(winner)); }
        let stopping = closing || cx.is_cancelled();
        if stopping {
            if cx.retirement_should_yield() || self.root.awaiting_input() { return Ok(None); }
        } else {
            if cx.should_yield() { return Ok(None); }
            if !capture.check_bytes(source, ordinal, cx)? { return Ok(None); }
        }
        let cancel = stopping && self.root.needs_cancel();
        if !cancel {
            if let Some(scratch) = self.root.scratch_retirement() {
                super::stable_source::retirement_step(scratch, cx)?;
                return Ok(None);
            }
        }
        let slot = self.retirement.original_slot_mut().ok_or_else(|| invalid("snapshot owner is closing"))?;
        let root = &mut self.root;
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<_, semio_framework_value::OriginalRetirementFailure> {
            if cancel { return Ok(root.cancel(effect)?.map(|progress| (progress, None))); }
            if root.awaiting_input() { return Ok(root.receive(slot, effect)?.map(|progress| (progress, None))); }
            if root.ready() { return Ok(root.take(slot, effect)?.map(|(progress, winner)| (progress, Some(winner)))); }
            Ok(root.step(effect)?.map(|progress| (progress, None)))
        })? else { return Ok(None); };
        let mut winner = None;
        let result = result.map(|turn| {
            let progress = turn.map_or_else(RetainedCloneProgress::default, |(progress, selected)| {
                winner = selected;
                progress
            });
            RetainedCloneStep::Progress(progress)
        });
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(winner)
    }
    pub(crate) fn lend_member<'a>(&'a self, source: &'a StableSource<Files>, archive: usize, member: usize, length: usize, cx: &mut StepContext<'_>) -> Result<Option<BoundPackageRange<'a>>, OriginalTurnFailure> {
        let mut capture = self.capture.ok_or_else(|| invalid("package source is absent"))?; capture.validate(source, archive, cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        if !self.archive_finished || !self.handed_off || !self.envelope.empty() { return Err(invalid("snapshot source is not settled").into()); }
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        if !snapshot.is_usable() { return Err(invalid("snapshot source is not usable").into()); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let demand = RetirementDemand { copy_bytes: size_of::<BoundPackageRange<'a>>() + size_of::<Option<BoundPackageRange<'a>>>(), depth: 1, ..Default::default() };
        if !grant(demand, 1, 2, cx) { return Ok(None); }
        let Some(files) = source.source(cx)? else { return Ok(None); };
        let bytes = &files.get(archive).ok_or_else(|| invalid("archive ordinal disappeared"))?.1;
        if capture.table != files.as_ptr() as usize || capture.count != files.len() || capture.bytes != bytes.as_ptr() as usize || capture.length != bytes.len() { return Err(invalid("archive source changed").into()); }
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<RetainedCloneStep>, ValueError> {
            if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("member range birth exceeded Work")); }
            Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })? else { return Ok(None); };
        let Some(step) = result? else { return Ok(None); };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work })?;
        capture.epoch = epoch;
        let range = super::super::range_read::PackageMemberRange::new(snapshot, member, 0..length, 4096)?;
        Ok(Some(BoundPackageRange { range, capture, source, archive, peeked: None }))
    }
    #[cfg(any(test, feature = "testing"))]
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        if !self.envelope.empty() { return self.envelope.close_demands(); }
        if !self.staged.terminal_is_empty() { return self.staged.selected_demand(body); }
        if !self.member.terminal_is_empty() { return self.member.selected_demand(body); }
        if self.collection.is_some() && !self.handed_off {
            let base = super::PackageCollection::handoff_demand();
            return Ok(RetirementDemand { copy_bytes: base.copy_bytes + size_of::<bool>(), ..base });
        }
        if self.root.has_input() { return self.root.close_demands(body); }
        if self.handed_off && !self.wire.is_closing() { return self.wire.close_frontier(body); }
        if let Some(snapshot) = self.retirement.original().filter(|snapshot| snapshot.is_usable()) {
            if snapshot.lookup_started() { return Ok(super::PackageSnapshotInput::cancel_lookup_demand()); }
        }
        if let Some(demand) = self.wire.resource_close_demand()? { return Ok(demand); }
        if self.retirement.original().is_some_and(|snapshot| snapshot.is_usable() && snapshot.name_started()) {
            return Ok(super::PackageSnapshotInput::name_frame_demand());
        }
        if !self.wire.empty() { return self.wire.close_frontier(body); }
        if !self.retirement.terminal_is_empty() { return self.retirement.selected_demand(body); }
        if self.collection.is_some() || self.capture.is_some() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<super::PackageCollection>>() + size_of::<Option<Capture>>(), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand::default())
    }

    fn close(&mut self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(capture) = self.capture { capture.validate(source, ordinal, cx)?; }
        if !self.admission.terminal_is_empty() { self.admission.close_step(cx)?; return Ok(false); }
        if !self.envelope.empty() { self.envelope.close(source, ordinal, cx)?; return Ok(false); }
        if !self.staged.terminal_is_empty() { super::stable_source::retirement_step(&mut self.staged, cx)?; return Ok(false); }
        if !self.member.terminal_is_empty() { super::stable_source::retirement_step(&mut self.member, cx)?; return Ok(false); }
        if let Some(collection) = &mut self.collection {
            if !self.handed_off {
                let base = super::PackageCollection::handoff_demand();
                let demand = RetirementDemand { copy_bytes: base.copy_bytes + size_of::<bool>(), ..base };
                if cx.retirement_should_yield() || !grant(demand, 2, 2, cx) { return Ok(false); }
                let output = self.retirement.original_slot_mut().ok_or_else(|| invalid("package retirement owner is closing"))?;
                let loan = cx.retained_grant();
                let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
                    if !effect.performed(1)? { return Err(invalid("package handoff frame exceeded Work")); }
                    let Some(mut progress) = collection.handoff(false, output, effect).map_err(|_| invalid("package retirement handoff failed"))? else { return Ok(None); };
                    self.handed_off = true; progress.copied_items += 1; progress.copied_bytes += size_of::<bool>(); Ok(Some(progress))
                })? else { return Ok(false); };
                let Some(progress) = result? else { return Ok(false); };
                receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
                return Ok(false);
            }
        }
        #[cfg(any(test, feature = "testing"))]
        if self.root.has_input() { self.root_turn(source, ordinal, true, cx)?; return Ok(false); }
        #[cfg(any(test, feature = "testing"))]
        if self.handed_off && !self.wire.is_closing() { self.wire.begin_close(cx)?; return Ok(false); }
        #[cfg(any(test, feature = "testing"))]
        if self.close_resource_lookup(cx)? { return Ok(false); }
        #[cfg(any(test, feature = "testing"))]
        if self.close_resource_owner(cx)? { return Ok(false); }
        #[cfg(any(test, feature = "testing"))]
        if self.close_root_directory(cx)? { return Ok(false); }
        #[cfg(any(test, feature = "testing"))]
        if !self.wire.empty() { self.wire.close(cx)?; return Ok(false); }
        if !self.retirement.terminal_is_empty() { super::stable_source::retirement_step(&mut self.retirement, cx)?; return Ok(false); }
        if self.collection.is_some() || self.capture.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<super::PackageCollection>>() + size_of::<Option<Capture>>(), depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || !grant(demand, 1, 1, cx) { return Ok(false); }
            let loan = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| {
                if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("package owner close exceeded Work")); }
                Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
            })? else { return Ok(false); };
            let Some(step) = result? else { return Ok(false); };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(step), work })?;
            self.collection = None; self.capture = None;
        }
        Ok(true)
    }
    fn empty(&self) -> bool {
        #[cfg(any(test, feature = "testing"))]
        if !self.wire.empty() { return false; }
        self.admission.terminal_is_empty() && self.capture.is_none() && self.collection.is_none() && self.envelope.empty() && self.staged.terminal_is_empty() && self.member.terminal_is_empty() && self.retirement.terminal_is_empty() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OriginalJsonPeek { Pending, End, Byte(u8) }
impl OriginalJsonPeek { pub(crate) fn is_container(self) -> bool { matches!(self, Self::Byte(b'{' | b'[')) } }
pub(crate) struct BoundPackageRange<'a> {
    range: super::super::range_read::PackageMemberRange<'a>, capture: Capture,
    source: &'a StableSource<Files>, archive: usize, peeked: Option<u8>,
}
impl<'a> BoundPackageRange<'a> {
    pub(crate) fn is_done(&self) -> bool { self.range.is_done() }
    fn perform<T>(&mut self, cx: &mut StepContext<'_>, base: RetirementDemand, units: u64, items: usize, closing: bool,
        run: impl FnOnce(&mut super::super::range_read::PackageMemberRange<'a>, &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, T)>, ValueError>) -> Result<Option<T>, OriginalTurnFailure> {
        self.capture.validate(self.source, self.archive, cx)?;
        if if closing { cx.retirement_should_yield() } else { cx.is_cancelled() || cx.should_yield() } { return Ok(None); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        let changed = epoch != self.capture.epoch; let extra = if changed { size_of::<u64>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| invalid("bound member read copy overflow"))?, ..base };
        let units = units + u64::from(changed); let items = items + usize::from(changed); let source_cost = u64::from(!closing);
        if !grant(demand, items, units + source_cost, cx) { return Ok(None); }
        if !closing {
            let Some(files) = self.source.source(cx)? else { return Ok(None); };
            let bytes = &files.get(self.archive).ok_or_else(|| invalid("archive ordinal disappeared"))?.1;
            if self.capture.table != files.as_ptr() as usize || self.capture.count != files.len() || self.capture.bytes != bytes.as_ptr() as usize || self.capture.length != bytes.len() { return Err(invalid("archive source changed").into()); }
        }
        let loan = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(loan, |_, effect| -> Result<Option<Result<(RetainedCloneProgress, T), ValueError>>, ValueError> {
            if effect.grant().maximum_items < items || effect.remaining_work_units()? < units || !effect.funds(demand, units)? { return Ok(None); }
            Ok(Some((|| {
                let mut prefix = RetainedCloneProgress::default();
                if changed {
                    if !effect.performed(1)? { return Err(invalid("bound member epoch exceeded Work")); }
                    self.capture.epoch = epoch; prefix.copied_items += 1; prefix.copied_bytes += extra;
                }
                let Some((progress, value)) = run(&mut self.range, effect).map_err(|error| { let receipt = prefix.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })? else {
                    if changed { return Err(invalid("funded member action was denied").with_retained_progress(prefix)); }
                    return Err(invalid("funded member action was denied"));
                };
                Ok((prefix.checked_add(progress)?, value))
            })()))
        })? else { return Ok(None); };
        let Some(result) = result? else { return Ok(None); };
        match result {
            Ok((progress, value)) => { receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: Ok(RetainedCloneStep::Progress(progress)), work })?; Ok(Some(value)) },
            Err(error) => { receive_original_retained_work(cx, RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Err(error), work })?; Ok(None) },
        }
    }
    pub(crate) fn prepare(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let (demand, work) = self.range.next_demand()?.ok_or_else(|| invalid("member prepare demand is absent"))?;
        Ok(self.perform(cx, demand, work, 2, false, |range, effect| Ok(range.prepare(effect)?.map(|progress| (progress, ()))))?.is_some())
    }
    pub(crate) fn peek_json(&mut self, cx: &mut StepContext<'_>) -> Result<OriginalJsonPeek, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(OriginalJsonPeek::Pending); }
        if let Some(byte) = self.peeked {
            let demand = RetirementDemand { copy_bytes: size_of::<u8>(), depth: 1, ..Default::default() };
            return Ok(match self.perform(cx, demand, 1, 1, false, |_, effect| {
                if !effect.performed(1)? { return Err(invalid("cached JSON peek exceeded Work")); }
                Ok(Some((RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, byte)))
            })? { Some(byte) => OriginalJsonPeek::Byte(byte), None => OriginalJsonPeek::Pending });
        }
        if self.range.is_done() {
            let demand = RetirementDemand { copy_bytes: size_of::<OriginalJsonPeek>(), depth: 1, ..Default::default() };
            return Ok(if self.perform(cx, demand, 1, 1, false, |_, effect| {
                if !effect.performed(1)? { return Err(invalid("JSON EOF peek exceeded Work")); }
                Ok(Some((RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, ())))
            })?.is_some() { OriginalJsonPeek::End } else { OriginalJsonPeek::Pending });
        }
        let (base, work) = self.range.next_demand()?.ok_or_else(|| invalid("JSON peek demand is absent"))?;
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(size_of::<Option<u8>>()).ok_or_else(|| invalid("JSON peek copy overflow"))?, ..base };
        let observed = self.perform(cx, demand, work + 2, 3, false, |range, effect| {
            if !effect.performed(1)? { return Err(invalid("JSON peek frame exceeded Work")); }
            let prefix = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<u8>>(), ..Default::default() };
            let Some((progress, span)) = range.next_span(effect).map_err(|error| { let receipt = prefix.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })? else { return Err(invalid("funded JSON span was denied").with_retained_progress(prefix)); };
            let progress = prefix.checked_add(progress)?;
            if !effect.performed(1)? { return Err(invalid("JSON peek byte exceeded Work").with_retained_progress(progress)); }
            let byte = *span.first().ok_or_else(|| invalid("JSON peek span is empty").with_retained_progress(progress))?;
            Ok(Some((progress, byte)))
        })?;
        Ok(match observed { Some(byte) => { self.peeked = Some(byte); OriginalJsonPeek::Byte(byte) }, None => OriginalJsonPeek::Pending })
    }
    pub(crate) fn next_span(&mut self, cx: &mut StepContext<'_>) -> Result<Option<&'a [u8]>, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let (demand, work) = self.range.next_demand()?.ok_or_else(|| invalid("member span demand is absent"))?;
        self.perform(cx, demand, work, 2, false, |range, effect| range.next_span(effect))
    }
    pub(crate) fn consume(&mut self, count: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let (base, work) = self.range.consume_demand(count)?;
        let clear = self.peeked.is_some(); let extra = if clear { size_of::<Option<u8>>() } else { 0 };
        let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| invalid("JSON peek reset copy overflow"))?, ..base };
        let complete = self.perform(cx, demand, work + u64::from(clear), 2 + usize::from(clear), false, |range, effect| {
            let mut prefix = RetainedCloneProgress::default();
            if clear {
                if !effect.performed(1)? { return Err(invalid("JSON peek reset exceeded Work")); }
                prefix.copied_items = 1; prefix.copied_bytes = extra;
            }
            let Some(progress) = range.consume(count, effect).map_err(|error| { let receipt = prefix.saturating_add(error.retained_progress()); error.with_retained_progress(receipt) })? else {
                return Err(invalid("funded member consume was denied").with_retained_progress(prefix));
            };
            Ok(Some((prefix.checked_add(progress)?, ())))
        })?.is_some();
        if complete && clear { self.peeked = None; }
        Ok(complete)
    }
    pub(crate) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.range.is_closed() { return Ok(true); }
        let demand = super::super::range_read::PackageMemberRange::close_demand();
        Ok(self.perform(cx, demand, 1, 1, true, |range, effect| Ok(range.close(effect)?.map(|progress| (progress, ()))))?.is_some())
    }
}

impl Capture {
    #[cfg(any(test, feature = "testing"))]
    fn check_bytes(&self, source: &StableSource<Files>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(files) = source.source(cx)? else { return Ok(false); };
        let bytes = &files.get(ordinal).ok_or_else(|| invalid("archive ordinal disappeared"))?.1;
        if self.table != files.as_ptr() as usize || self.count != files.len() || self.bytes != bytes.as_ptr() as usize || self.length != bytes.len() {
            return Err(invalid("archive source changed").into());
        }
        Ok(true)
    }

    fn validate(&self, source: &StableSource<Files>, ordinal: usize, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        if !self.binding.matches(cx) || !source.owns(cx) || self.owner != source as *const _ as usize || self.ordinal != ordinal || epoch < self.epoch {
            return Err(invalid("archive source, ordinal or epoch changed before settlement"));
        }
        Ok(())
    }
}

impl Cursor {
    fn validate_owner(&self, source: &StableSource<Files>, ordinal: usize, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("archive source epoch is absent"))?;
        if !self.binding.matches(cx) || !source.owns(cx) || self.owner != source as *const _ as usize || self.ordinal != ordinal || epoch < self.epoch {
            return Err(invalid("archive source, ordinal or epoch changed"));
        }
        Ok(())
    }
    fn validate(&self, source: &StableSource<Files>, ordinal: usize, files: &Files, cx: &StepContext<'_>) -> Result<(), ValueError> {
        self.validate_owner(source, ordinal, cx)?;
        let bytes = &files.get(ordinal).ok_or_else(|| invalid("archive ordinal disappeared"))?.1;
        if self.table != files.as_ptr() as usize || self.count != files.len() || self.bytes != bytes.as_ptr() as usize || self.length != bytes.len() {
            return Err(invalid("archive original bytes changed"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
