//! 📤️ The original Puzzle snapshot supplies a bounded, paged JSON file.
use crate::Puzzle2dSnapshot;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveJobStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, OriginalJobReturnClaim, OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor, retained_alias, retained_alias_demand};
use semio_framework_value::{
    DslValue, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneBirthDemand, RetainedCloneSource, RetainedOwnedProjection},
    retirement::controlled::ControlledRetirement,
};
use semio_os_kernel::io::io_mechanism::{
    OwnedSerializerAdmission, OwnedSerializerFactory, OwnedSerializerFaultHandoff, OwnedSerializerJob, OwnedSerializerOutput, OwnedSerializerOutputHandoff, OwnedSerializerRefusal, OwnedSerializerRequest, OwnedSerializerStep,
};
use semio_os_kernel::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};
use std::mem::size_of;

use semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
trait JsonRoot: semio_framework_value::retirement::RetireOwned + Send + Sync + 'static {
    fn json_root(&self) -> &Puzzle2dSnapshot;
}
impl JsonRoot for Puzzle2dSnapshot { fn json_root(&self) -> &Puzzle2dSnapshot { self } }
impl JsonRoot for Puzzle2dPlaySnapshot { fn json_root(&self) -> &Puzzle2dSnapshot { self.typed() } }
type Source<T> = RetainedCloneSource<T, SnapshotRead<T>>;
fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message)
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners<T: JsonRoot> {
    read: Option<SnapshotRead<T>>,
    staging: SnapshotReadSourceStaging<T>,
    source: Option<Source<T>>,
    route: (ArtifactDialect, ArtifactDialect),
    options: DslValue,
    output: Option<OwnedSerializerOutput>,
    pending_page: Option<Vec<u8>>,
    failure: Option<OriginalTurnFailure>,
    supplemental_failure: Option<ValueError>,
    failure_diagnostic: Option<semio_framework_diagnostic::FaultMessageOwner>,
    cancel_diagnostic: Option<semio_framework_diagnostic::FaultMessageOwner>,
    fault: Option<semio_framework_diagnostic::Fault>,
}

fn demand(request: &OwnedSerializerRequest) -> Result<RetainedCloneBirthDemand, ValueError> {
    let (from, into) = &request.route;
    if (from.artifact_kind.as_str(), from.standard.as_str(), from.subset.as_str()) != ("s.puzzle.puzzle2d", "1", "*") || (into.artifact_kind.as_str(), into.standard.as_str(), into.subset.as_str()) != ("s.stdio.json", "rfc8259", "*") {
        return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "Puzzle JSON serializer requires its exact route"));
    }
    if request.children.is_some() || !matches!(request.options, DslValue::Null) {
        return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "Puzzle JSON serializer has no child or option input"));
    }
    if !request.source.commit_authority_matches(request.generation, request.revision) {
        return Err(invalid("Puzzle JSON serializer requires its captured snapshot authority"));
    }
    let capacity_bytes = if request.source.get::<Puzzle2dSnapshot>().is_some() { size_of::<PuzzleOwnedJson<Puzzle2dSnapshot>>() }
        else if request.source.get::<Puzzle2dPlaySnapshot>().is_some() { size_of::<PuzzleOwnedJson<Puzzle2dPlaySnapshot>>() }
        else { return Err(invalid("Puzzle JSON serializer requires its captured snapshot authority")); };
    Ok(RetainedCloneBirthDemand { capacity_bytes, depth: 1 })
}
fn admit(request: OwnedSerializerRequest, grant: RetainedCloneGrant) -> Result<OwnedSerializerAdmission, OwnedSerializerRefusal> {
    let quote = match demand(&request) { Ok(quote) => quote, Err(error) => return Err(OwnedSerializerRefusal { error, request, progress: Default::default() }) };
    let progress = match quote.admit(grant) { Ok(progress) => progress, Err(error) => return Err(OwnedSerializerRefusal { error, request, progress: Default::default() }) };
    if request.source.get::<Puzzle2dSnapshot>().is_some() { admit_root::<Puzzle2dSnapshot>(request, progress) }
    else { admit_root::<Puzzle2dPlaySnapshot>(request, progress) }
}
fn admit_root<T: JsonRoot>(request: OwnedSerializerRequest, progress: RetainedCloneProgress) -> Result<OwnedSerializerAdmission, OwnedSerializerRefusal> {
    let refusal = |error, request| OwnedSerializerRefusal { error, request, progress: Default::default() };
    let OwnedSerializerRequest { source, route, generation, revision, options, children } = request;
    let read = match source.try_into_typed::<T>() {
        Ok(read) => read,
        Err(source) => return Err(refusal(invalid("Puzzle JSON snapshot type changed"), OwnedSerializerRequest { source, route, generation, revision, options, children })),
    };
    let layout = std::alloc::Layout::new::<PuzzleOwnedJson<T>>();
    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<PuzzleOwnedJson<T>>();
    if pointer.is_null() {
        return Err(refusal(ValueError::literal(ValueRefusalKind::AllocationFailed, "Puzzle JSON serializer frame allocation refused"), OwnedSerializerRequest { source: read.into_erased(), route, generation, revision, options, children }));
    }
    let owners = ControlledRetirement::retain(Owners {
        read: Some(read), staging: Default::default(), source: None, route, options,
        output: Some(OwnedSerializerOutput::empty()), pending_page: None, failure: None,
        supplemental_failure: None, failure_diagnostic: None, cancel_diagnostic: None, fault: None,
    });
    unsafe { pointer.write(PuzzleOwnedJson::new(owners, generation, revision)); }
    Ok(OwnedSerializerAdmission { job: unsafe { Box::from_raw(pointer) }, progress })
}
/// 🏭️ Admits the native JSON producer against the original snapshot read.
pub const JSON_FACTORY: OwnedSerializerFactory = OwnedSerializerFactory { id: "puzzle.2d.export.json", demand, admit };

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Seal,
    AliasMeasure,
    Measure,
    AliasEncode,
    Encode,
    Complete,
}
struct PuzzleOwnedJson<T: JsonRoot> {
    owners: ControlledRetirement<Owners<T>>,
    projection: Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>,
    cursor: Option<ArtifactCanonicalJsonTreeCursor>,
    publication: semio_framework_job_publication::RetainedJobPublication,
    preview: [u8; 160],
    preview_len: usize,
    preview_ready: bool,
    preview_delivered: bool,
    preview_done: bool,
    generation: u64,
    revision: [u8; 32],
    phase: Phase,
    total: usize,
    written: usize,
    page_at: usize,
    closing: bool,
    cancelled: bool,
}
impl<T: JsonRoot> PuzzleOwnedJson<T> {
    fn new(owners: ControlledRetirement<Owners<T>>, generation: u64, revision: [u8; 32]) -> Self {
        Self {
            owners,
            projection: None,
            cursor: None,
            publication: semio_framework_job_publication::RetainedJobPublication::new(),
            preview: [0; 160],
            preview_len: 0,
            preview_ready: false,
            preview_delivered: false,
            preview_done: false,
            generation,
            revision,
            phase: Phase::Seal,
            total: 0,
            written: 0,
            page_at: 0,
            closing: false,
            cancelled: false,
        }
    }
    fn owners(&self) -> Result<&Owners<T>, ValueError> {
        self.owners.original().ok_or_else(|| invalid("Puzzle JSON owners are closing"))
    }
    fn owners_mut(&mut self) -> Result<&mut Owners<T>, ValueError> {
        self.owners.original_mut().ok_or_else(|| invalid("Puzzle JSON owners are closing"))
    }
    fn retain_refusal(&mut self, error: ValueError) {
        let owners = self.owners.original_mut().expect("original refusal owner remains live");
        if let Some(failure) = owners.failure.as_mut() {
            if failure.receipt_refusal.is_none() {
                failure.receipt_refusal = Some(error)
            } else if failure.context_refusal.is_none() {
                failure.context_refusal = Some(error)
            } else if failure.work_refusal.is_none() {
                failure.work_refusal = Some(error)
            } else {
                assert!(owners.supplemental_failure.is_none(), "original refusal reserve already occupied");
                owners.supplemental_failure = Some(error)
            }
        } else {
            owners.failure = Some(error.into())
        }
    }
    fn valid(&self) -> bool {
        self.owners().ok().is_some_and(|owners| {
            owners.read.as_ref().is_some_and(|read| read.commit_authority_matches(self.generation, self.revision))
                || owners.source.as_ref().and_then(Source::<T>::original_authority).is_some_and(|read| read.commit_authority_matches(self.generation, self.revision))
                || owners.staging.original_authority().is_some_and(|read| read.commit_authority_matches(self.generation, self.revision))
        })
    }
    fn post(cx: &mut StepContext<'_>, turn: RetainedWorkOutcome) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        let progress = turn.result.as_ref().map(|step| step.progress()).unwrap_or_default();
        semio_framework_job::receive_original_retained_work(cx, turn)?;
        Ok(progress)
    }
    fn seal(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let owners = self.owners_mut()?;
        if owners.read.is_some() {
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<SnapshotRead<T>>>() + size_of::<SnapshotReadSourceStaging<T>>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(());
            }
            let read = owners.read.take().unwrap();
            if let Err((error, read)) = owners.staging.begin(read) {
                owners.read = Some(read);
                return Err(error.into());
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(());
        }
        if owners.source.as_ref().is_some_and(|source| !source.publication_pending()) && owners.staging.terminal_is_empty() {
            let demand = RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(());
            }
            self.phase = Phase::AliasMeasure;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(());
        }
        let demand = owners.staging.next_demand()?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(());
        }
        let grant = cx.retained_grant();
        if let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| owners.staging.step(&mut owners.source, effect))? {
            cx.consume_work(work);
            let step = match turn.result {
                Ok(step) => step,
                Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
            };
            cx.consume_retained(step.progress())?;
        }
        Ok(())
    }
    fn alias(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.valid() {
            return Err(invalid("Puzzle JSON captured snapshot authority changed").into());
        }
        if self.projection.is_none() {
            let source = self.owners()?.source.as_ref().ok_or_else(|| invalid("Puzzle JSON source absent"))?;
            let child = source.try_borrow()?.project(0, |snapshot| snapshot.json_root() as &dyn ArtifactCanonicalJsonTree);
            let extra = size_of::<Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>>();
            let mut demand = retained_alias_demand(child)?;
            demand.copy_bytes = demand.copy_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON projection quote overflow"))?;
            if !cx.retained_work_can_enter(demand) {
                return Ok(());
            }
            let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - extra, ..cx.retained_grant() };
            let mut result = None;
            if let Some((answer, work)) = cx.with_original_source_effect(grant, |_, effect| {
                result = retained_alias(child, effect)?;
                Ok::<_, ValueError>(())
            })? {
                cx.consume_work(work);
                if let Err(error) = answer {
                    return Err(OriginalTurnFailure::debit_original(error, cx));
                }
                if let Some((projection, mut progress)) = result {
                    self.projection = Some(projection);
                    progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON projection receipt overflow"))?;
                    cx.consume_retained(progress)?;
                }
            }
            return Ok(());
        }
        let grant = cx.retained_grant();
        let mut demand = ArtifactCanonicalJsonTreeCursor::constructor_demand();
        let extra = size_of::<Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>>() + size_of::<Option<ArtifactCanonicalJsonTreeCursor>>() + size_of::<Phase>();
        demand.copy_bytes = demand.copy_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON cursor birth quote overflow"))?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(());
        }
        let projection = self.projection.take().unwrap();
        match ArtifactCanonicalJsonTreeCursor::admit_pretty_f64_words(projection, grant) {
            Ok((cursor, mut progress)) => {
                self.cursor = Some(cursor);
                progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON cursor birth receipt overflow"))?;
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                self.phase = if self.phase == Phase::AliasMeasure { Phase::Measure } else { Phase::Encode }
            }
            Err((error, projection)) => {
                self.projection = Some(projection);
                return Err(error.into());
            }
        }
        Ok(())
    }
}
impl<T: JsonRoot> PuzzleOwnedJson<T> {
    fn prepare_page(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let remaining = self.total.checked_sub(self.written).ok_or_else(|| invalid("Puzzle JSON output exceeded measurement"))?;
        if remaining == 0 {
            return Ok(true);
        }
        let page_at = self.page_at;
        let owners = self.owners_mut()?;
        let output = owners.output.as_mut().ok_or_else(|| invalid("Puzzle JSON output absent"))?;
        if owners.pending_page.is_none() && output.pages.last().is_some_and(|page| page_at < page.len()) {
            return Ok(true);
        }
        if !output.pages.has_reserved_slot() {
            let demand = RetirementDemand {
                copy_bytes: output.pages.next_reserve_copy_byte_demand().map_err(ValueError::from)?,
                capacity_bytes: output.pages.next_allocation_bytes().map_err(ValueError::from)?,
                depth: output.pages.next_reserve_depth_demand().map_err(ValueError::from)?,
                ..Default::default()
            };
            if !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            let grant = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| output.pages.reserve_one_funded(effect))? {
                cx.consume_work(work);
                let progress = match turn.result {
                    Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Denied) => Default::default(),
                    Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(progress)) => progress,
                    Err(semio_framework_value_persistent::list::PagedListReservationFailure::Work(error)) => return Err(OriginalTurnFailure::debit_original(error, cx)),
                    Err(semio_framework_value_persistent::list::PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                        return Err(OriginalTurnFailure::debit_original(ValueError::from(error.refusal()).with_retained_progress(progress), cx));
                    }
                };
                cx.consume_retained(progress)?;
            }
            return Ok(false);
        }
        if owners.pending_page.is_none() {
            let length = remaining.min(2048);
            let demand = RetirementDemand { copy_bytes: length + size_of::<Vec<u8>>(), capacity_bytes: length, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            let layout = std::alloc::Layout::array::<u8>(length).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "Puzzle JSON output page layout overflow"))?;
            let pointer = unsafe { std::alloc::alloc(layout) };
            if pointer.is_null() {
                cx.consume_fuel(1);
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "Puzzle JSON output page refused").into());
            }
            let mut page = unsafe { Vec::from_raw_parts(pointer, 0, length) };
            page.resize(length, 0);
            let capacity = page.capacity();
            owners.pending_page = Some(page);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        let extra = size_of::<usize>();
        let mut demand = output.pages.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON page handoff quote overflow"))?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - extra, ..cx.retained_grant() };
        let mut turn = output.pages.push_reserved_source_step(&mut owners.pending_page, cx.fuel_remaining(), grant);
        let placed = owners.pending_page.is_none();
        if placed {
            if let Ok(RetainedCloneStep::Complete(progress)) = &mut turn.result {
                progress.copied_bytes = progress.copied_bytes.checked_add(extra).ok_or_else(|| invalid("Puzzle JSON page handoff receipt overflow"))?
            }
        }
        Self::post(cx, turn)?;
        if placed {
            self.page_at = 0
        }
        Ok(false)
    }
    fn traverse(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.cursor.as_ref().is_some_and(ArtifactCanonicalJsonTreeCursor::is_complete) {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ArtifactCanonicalJsonTreeCursor>>() + size_of::<Phase>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(());
            }
            self.cursor = None;
            if self.phase == Phase::Measure {
                self.phase = Phase::AliasEncode
            } else {
                if self.written != self.total {
                    return Err(invalid("Puzzle JSON length changed between original passes").into());
                }
                self.phase = Phase::Complete
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(());
        }
        if self.phase == Phase::Encode && !self.prepare_page(cx)? {
            return Ok(());
        }
        let cursor = self.cursor.as_mut().ok_or_else(|| invalid("Puzzle JSON cursor absent"))?;
        let mut demand = cursor.next_demand()?;
        let bookkeeping = if self.phase == Phase::Measure { size_of::<usize>() } else { 2 * size_of::<usize>() };
        demand.copy_bytes = demand.copy_bytes.checked_add(bookkeeping).ok_or_else(|| invalid("Puzzle JSON cursor quote overflow"))?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(());
        }
        let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - bookkeeping, ..cx.retained_grant() };
        let mut scratch = [0u8; 2048];
        let output = if self.phase == Phase::Measure {
            &mut scratch[..]
        } else {
            let owners = self.owners.original_mut().ok_or_else(|| invalid("Puzzle JSON owners closing"))?;
            let page = owners.output.as_mut().and_then(|output| output.pages.last_mut()).ok_or_else(|| invalid("Puzzle JSON page absent"))?;
            &mut page[self.page_at..]
        };
        if let Some((answer, work)) = cx.with_original_source_effect(grant, |_, effect| cursor.advance(output, effect))? {
            cx.consume_work(work);
            let step = match answer {
                Ok(step) => step,
                Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
            };
            let mut progress = step.ownership.progress();
            if step.written_bytes != 0 {
                progress.copied_bytes = progress.copied_bytes.checked_add(bookkeeping).ok_or_else(|| invalid("Puzzle JSON cursor receipt overflow"))?
            }
            cx.consume_retained(progress)?;
            if self.phase == Phase::Measure {
                self.total = self.total.checked_add(step.written_bytes).filter(|total| *total <= 2_097_152).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "Puzzle JSON exceeds the output limit"))?
            } else {
                self.written = self.written.checked_add(step.written_bytes).ok_or_else(|| invalid("Puzzle JSON output length overflow"))?;
                self.page_at += step.written_bytes;
            }
        }
        Ok(())
    }
}
struct Inline<'a> {
    bytes: &'a mut [u8],
    len: usize,
}
impl std::fmt::Write for Inline<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(std::fmt::Error)?;
        let target = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        target.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
impl<T: JsonRoot> PuzzleOwnedJson<T> {
    fn stage_preview(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        use std::fmt::Write;
        let mut scratch = [0; 160];
        let mut value = Inline { bytes: &mut scratch, len: 0 };
        write!(&mut value, "{{\"phase\":\"encode\",\"completedBytes\":{},\"totalBytes\":{}}}", self.written, self.total).map_err(|_| invalid("Puzzle JSON progress exceeds its inline bound"))?;
        let length = value.len;
        let demand = RetirementDemand { copy_bytes: length + size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) {
            return Ok(());
        }
        self.preview[..length].copy_from_slice(&scratch[..length]);
        self.preview_len = length;
        self.preview_ready = true;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(())
    }
    fn run(&mut self, cx: &mut StepContext<'_>, preview: bool) -> Result<(), OriginalTurnFailure> {
        if !self.valid() {
            return Err(invalid("Puzzle JSON captured snapshot authority changed").into());
        }
        for _ in 0..256 {
            if cx.should_yield() || cx.is_cancelled() {
                break;
            }
            let before = (cx.retained_progress(), cx.fuel_remaining(), self.phase, self.total, self.written);
            match self.phase {
                Phase::Seal => self.seal(cx)?,
                Phase::AliasMeasure | Phase::AliasEncode => self.alias(cx)?,
                Phase::Measure | Phase::Encode => self.traverse(cx)?,
                Phase::Complete => break,
            };
            if preview && self.phase == Phase::Encode && !self.preview_done && self.written > 0 && self.written < self.total {
                self.stage_preview(cx)?;
                if self.preview_ready {
                    break;
                }
            }
            if before == (cx.retained_progress(), cx.fuel_remaining(), self.phase, self.total, self.written) {
                break;
            }
        }
        if self.phase == Phase::Complete && !self.valid() {
            return Err(invalid("Puzzle JSON snapshot authority changed before output").into());
        }
        Ok(())
    }
    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.publication.terminal_is_empty() {
            return self.publication.retirement_demands();
        }
        if let Some(cursor) = &self.cursor {
            return if cursor.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<ArtifactCanonicalJsonTreeCursor>>(), depth: 1, ..Default::default() }) } else { cursor.next_demand() };
        }
        if let Some(projection) = &self.projection {
            return if projection.terminal_is_empty() {
                Ok(RetirementDemand { copy_bytes: size_of::<Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>>(), depth: 1, ..Default::default() })
            } else {
                Ok(RetirementDemand {
                    copy_bytes: projection.next_close_copy_byte_demand()?,
                    capacity_bytes: projection.next_close_capacity_byte_demand(body)?,
                    release_bytes: projection.next_close_release_byte_demand()?,
                    depth: projection.next_close_depth_demand()?,
                })
            };
        }
        if self.cancelled && self.owners.original().is_some_and(|owners| owners.fault.is_none()) {
            let owners = self.owners()?;
            if let Some(builder) = owners.cancel_diagnostic.as_ref() {
                if builder.ready() {
                    return Ok(RetirementDemand { copy_bytes: size_of::<Option<semio_framework_diagnostic::Fault>>() + 8, depth: 1, ..Default::default() });
                }
                if builder.terminal_is_empty() {
                    return Ok(RetirementDemand { copy_bytes: size_of::<Option<semio_framework_diagnostic::FaultMessageOwner>>(), depth: 1, ..Default::default() });
                }
                return Ok(builder.close_demand());
            }
            let mut demand = semio_framework_diagnostic::FaultMessageOwner::construction_demand("Puzzle JSON canceled")?;
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<semio_framework_diagnostic::FaultMessageOwner>>()).ok_or_else(|| invalid("Puzzle cancellation quote overflow"))?;
            return Ok(demand);
        }
        if !self.owners.terminal_is_empty() {
            return self.owners.next_demand(body);
        }
        Ok(Default::default())
    }
}
impl<T: JsonRoot> InteractiveJob for PuzzleOwnedJson<T> {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        if cx.is_cancelled() {
            if !self.cancelled {
                let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return InteractiveJobStep::from_callback(Ok(None));
                }
                self.cancelled = true;
                if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                    return InteractiveJobStep::from_callback(Err(error.into()));
                }
                cx.consume_fuel(1)
            }
            return InteractiveJobStep::from_callback(JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into));
        }
        if self.closing {
            return InteractiveJobStep::from_callback(Ok(None));
        }
        if self.owners.original().is_some_and(|owners| owners.failure.is_some()) {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<OriginalTurnFailure>>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return InteractiveJobStep::from_callback(Ok(None));
            }
            let mut failure = self.owners.original_mut().expect("original failure owner remains live").failure.take().unwrap();
            if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                if failure.receipt_refusal.is_none() {
                    failure.receipt_refusal = Some(error)
                } else if failure.context_refusal.is_none() {
                    failure.context_refusal = Some(error)
                } else if failure.work_refusal.is_none() {
                    failure.work_refusal = Some(error)
                } else {
                    self.owners.original_mut().expect("original failure owner remains live").failure = Some(failure);
                    return InteractiveJobStep::from_callback(Err(error.into()));
                }
            }
            cx.consume_fuel(1);
            return InteractiveJobStep::Continuation(failure);
        }
        if self.preview_ready {
            if self.preview_delivered || self.publication.is_delivered() {
                if !self.preview_delivered {
                    let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                    if !cx.retained_work_can_enter(demand) {
                        return InteractiveJobStep::from_callback(Ok(None));
                    }
                    self.preview_delivered = true;
                    if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                        return InteractiveJobStep::from_callback(Err(error.into()));
                    }
                    cx.consume_fuel(1);
                    return InteractiveJobStep::from_callback(Ok(None));
                }
                if self.publication.terminal_is_empty() {
                    let demand = RetirementDemand { copy_bytes: 2 * size_of::<bool>(), depth: 1, ..Default::default() };
                    if !cx.retained_work_can_enter(demand) {
                        return InteractiveJobStep::from_callback(Ok(None));
                    }
                    self.preview_ready = false;
                    self.preview_done = true;
                    if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                        return InteractiveJobStep::from_callback(Err(error.into()));
                    }
                    cx.consume_fuel(1);
                    return InteractiveJobStep::from_callback(Ok(None));
                }
                let demand = match self.publication.retirement_demands() {
                    Ok(value) => value,
                    Err(error) => return InteractiveJobStep::from_callback(Err(error.into())),
                };
                let result = cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(self.publication.close_step(effect))));
                if let Err(error) = result {
                    return InteractiveJobStep::from_callback(Err(error));
                }
                return InteractiveJobStep::from_callback(Ok(None));
            }
            return InteractiveJobStep::from_callback(self.publication.advance_from_source(semio_framework_job_publication::JobPublicationKind::Preview, &self.preview[..self.preview_len], cx));
        }
        if let Err(error) = self.run(cx, true) {
            return InteractiveJobStep::from_callback(Err(error));
        }
        if self.phase == Phase::Complete {
            return InteractiveJobStep::from_callback(JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into));
        }
        InteractiveJobStep::from_callback(Ok(None))
    }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            JobOutcomeKind::PreviewReady => self.publication.borrow_outcome(descriptor),
            _ => Err(invalid("Puzzle JSON outcome has no original owner")),
        }
    }
    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(cursor) = self.cursor.as_mut() {
            cursor.begin_close()
        }
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing {
            return Ok(InteractiveJobCloseStep::Blocked);
        }
        if cx.is_cancelled() && !self.cancelled {
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
            }
            self.cancelled = true;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        }
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !self.publication.terminal_is_empty() {
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(self.publication.close_step(effect)));
        }
        if let Some(cursor) = self.cursor.as_mut() {
            if cursor.terminal_is_empty() {
                if !cx.retained_work_can_enter(demand) {
                    return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
                }
                self.cursor = None;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = cursor.close_step(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: u128::from(cursor.last_turn_work()) })
            });
        }
        if let Some(projection) = self.projection.as_mut() {
            if projection.terminal_is_empty() {
                if !cx.retained_work_can_enter(demand) {
                    return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
                }
                self.projection = None;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| projection.close_step(effect.grant().maximum_copy_bytes, effect));
        }
        if self.cancelled && self.owners.original().is_some_and(|owners| owners.fault.is_none()) {
            if !cx.retained_work_can_enter(demand) {
                return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
            }
            if self.owners()?.cancel_diagnostic.is_none() {
                let header = size_of::<Option<semio_framework_diagnostic::FaultMessageOwner>>();
                let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - header, ..cx.retained_grant() };
                let turn = semio_framework_diagnostic::FaultMessageOwner::construct("Puzzle JSON canceled", grant);
                let (owner, mut progress) = turn.result?;
                progress.copied_bytes = progress.copied_bytes.checked_add(header).ok_or_else(|| invalid("Puzzle cancellation receipt overflow"))?;
                self.owners_mut()?.cancel_diagnostic = Some(owner);
                cx.consume_retained(progress)?;
                cx.consume_work(turn.work);
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            let owners = self.owners_mut()?;
            let builder = owners.cancel_diagnostic.as_mut().unwrap();
            if builder.terminal_is_empty() {
                owners.cancel_diagnostic = None;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            if !builder.ready() {
                let turn = builder.close_step(cx.retained_grant());
                let progress = turn.result?.progress();
                cx.consume_retained(progress)?;
                cx.consume_work(turn.work);
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            let mut output = None;
            let turn = builder.take_step(&mut output, cx.retained_grant());
            let mut progress = turn.result?.progress();
            let mut fault = output.ok_or_else(|| invalid("Puzzle cancellation fault absent"))?;
            fault.origin = semio_framework_diagnostic::FaultOrigin::Framework;
            fault.code.0.clear();
            fault.code.0.push_str("canceled");
            owners.fault = Some(fault);
            progress.copied_bytes = demand.copy_bytes;
            cx.consume_retained(progress)?;
            cx.consume_work(turn.work);
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> {
        Ok(self.close_demand(body)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.depth)
    }
    fn terminal_is_empty(&self) -> bool {
        self.closing && self.cursor.is_none() && self.projection.is_none() && self.publication.terminal_is_empty() && self.owners.terminal_is_empty()
    }
}
impl<T: JsonRoot> OwnedSerializerJob for PuzzleOwnedJson<T> {
    fn advance_serialization(&mut self, cx: &mut StepContext<'_>) -> OwnedSerializerStep {
        if self.owners.original().is_some_and(|owners| owners.supplemental_failure.is_some()) {
            return OwnedSerializerStep::Fault;
        }
        if cx.is_cancelled() {
            if !self.cancelled {
                let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return OwnedSerializerStep::Pending;
                }
                self.cancelled = true;
                if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                    self.retain_refusal(error);
                    return OwnedSerializerStep::Fault;
                }
                cx.consume_fuel(1)
            }
            return OwnedSerializerStep::Cancelled;
        }
        if self.closing || self.preview_ready {
            return OwnedSerializerStep::Pending;
        }
        if self.owners.original().is_some_and(|owners| owners.failure.is_some()) {
            if let Some(builder) = self.owners.original_mut().and_then(|owners| owners.failure_diagnostic.as_mut()) {
                if builder.ready() {
                    return OwnedSerializerStep::Fault;
                }
                if builder.terminal_is_empty() {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<semio_framework_diagnostic::FaultMessageOwner>>(), depth: 1, ..Default::default() };
                    if !cx.retained_work_can_enter(demand) {
                        return OwnedSerializerStep::Pending;
                    }
                    self.owners.original_mut().expect("failure owner remains live").failure_diagnostic = None;
                    if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }) {
                        self.retain_refusal(error);
                        return OwnedSerializerStep::Fault;
                    }
                    cx.consume_fuel(1);
                    return OwnedSerializerStep::Pending;
                }
                let demand = builder.close_demand();
                if !cx.retained_work_can_enter(demand) {
                    return OwnedSerializerStep::Pending;
                }
                let turn = builder.close_step(cx.retained_grant());
                match turn.result {
                    Ok(step) => {
                        if let Err(error) = cx.consume_retained(step.progress()) {
                            self.retain_refusal(error);
                            return OwnedSerializerStep::Fault;
                        }
                        cx.consume_work(turn.work)
                    }
                    Err(error) => {
                        self.retain_refusal(error);
                        return OwnedSerializerStep::Fault;
                    }
                }
                return OwnedSerializerStep::Pending;
            }
            let original = self.owners.original().and_then(|owners| owners.failure.as_ref()).expect("original failure remains owned").primary.message();
            let message = if original.len() <= 2048 { original } else { "Puzzle JSON original conversion failed" };
            let Ok(mut demand) = semio_framework_diagnostic::FaultMessageOwner::construction_demand(message) else { return OwnedSerializerStep::Pending };
            let header = size_of::<Option<semio_framework_diagnostic::FaultMessageOwner>>();
            let Some(copy) = demand.copy_bytes.checked_add(header) else { return OwnedSerializerStep::Pending };
            demand.copy_bytes = copy;
            if !cx.retained_work_can_enter(demand) {
                return OwnedSerializerStep::Pending;
            }
            let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - header, ..cx.retained_grant() };
            let turn = semio_framework_diagnostic::FaultMessageOwner::construct(message, grant);
            match turn.result {
                Ok((owner, mut progress)) => {
                    progress.copied_bytes += header;
                    self.owners.original_mut().expect("failure owner remains live").failure_diagnostic = Some(owner);
                    if let Err(error) = cx.consume_retained(progress) {
                        self.retain_refusal(error);
                        return OwnedSerializerStep::Fault;
                    }
                    cx.consume_work(turn.work);
                }
                Err(error) => {
                    self.retain_refusal(error);
                    return OwnedSerializerStep::Fault;
                }
            }
            return OwnedSerializerStep::Pending;
        }
        let reserve = size_of::<Option<OriginalTurnFailure>>();
        let grant = cx.retained_grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < reserve {
            return OwnedSerializerStep::Pending;
        }
        let loan = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
        let result = cx.with_retained_loan(loan, |same| self.run(same, false));
        if let Err(failure) = result {
            self.owners.original_mut().expect("failure owner remains live").failure = Some(failure);
            if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() }) {
                self.retain_refusal(error);
                return OwnedSerializerStep::Fault;
            }
            return OwnedSerializerStep::Pending;
        }
        if self.phase == Phase::Complete { OwnedSerializerStep::Complete } else { OwnedSerializerStep::Pending }
    }
    fn source_authority_matches(&self, generation: u64, revision: [u8; 32]) -> bool {
        generation == self.generation && revision == self.revision && self.valid()
    }
    fn output(&self) -> Option<&OwnedSerializerOutput> {
        if self.phase == Phase::Complete && !self.closing && !self.cancelled && self.valid() { self.owners().ok()?.output.as_ref() } else { None }
    }
    fn take_output(&mut self, grant: RetainedCloneGrant) -> Result<Option<OwnedSerializerOutputHandoff>, ValueError> {
        if self.output().is_none() {
            return Err(invalid("Puzzle JSON output is not complete under its original authority"));
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<OwnedSerializerOutput>>(), ..Default::default() };
        if !progress.fits(grant) || grant.maximum_depth == 0 {
            return Ok(None);
        }
        Ok(self.owners_mut()?.output.take().map(|output| OwnedSerializerOutputHandoff { output, progress }))
    }
    fn fault(&self) -> Option<&semio_framework_diagnostic::Fault> {
        let owners = self.owners.original()?;
        owners.fault.as_ref().or_else(|| owners.failure_diagnostic.as_ref().and_then(|owner| owner.fault())).or_else(|| owners.failure.as_ref().and_then(OriginalTurnFailure::primary_fault))
    }
    fn take_fault(&mut self, grant: RetainedCloneGrant) -> Result<Option<OwnedSerializerFaultHandoff>, ValueError> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<semio_framework_diagnostic::Fault>>(), ..Default::default() };
        if !progress.fits(grant) || grant.maximum_depth == 0 {
            return Ok(None);
        }
        let owners = self.owners_mut()?;
        if let Some(fault) = owners.fault.take() {
            return Ok(Some(OwnedSerializerFaultHandoff { fault, progress }));
        }
        if let Some(builder) = owners.failure_diagnostic.as_mut() {
            let mut output = None;
            let turn = builder.take_step(&mut output, grant);
            turn.result?;
            return Ok(output.map(|fault| OwnedSerializerFaultHandoff { fault, progress }));
        }
        Ok(None)
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
}
