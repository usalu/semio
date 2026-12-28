//! 🧭 Retains the original worksheet read and discovers the validated part for Find.

use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead, __job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step}};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::{OriginalWorksheetRead, WorksheetReadCapture, WorksheetReadRetirement};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::effect::run_work;
use std::{mem::size_of, sync::Arc};

const TURN_WORK: usize = 64;

/// 🚦 Reports whether worksheet discovery progressed or has its authenticated result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscoveryStep { Waiting, Progress, Complete }

#[derive(Clone, Copy, Debug)]
enum PathKind { Workbook, Worksheet }

/// 💾 Holds one stable original-source path allocation, initialized in paid chunks.
#[derive(Default)]
pub struct FindPathBuffer {
    bytes: Vec<u8>,
    binding: Option<OriginalSourceBinding>,
}

impl Drop for FindPathBuffer {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.is_empty(), "find path needs original retirement");
    }
}

impl FindPathBuffer {
    /// 📏 Reports the next backing allocation or initialized byte segment.
    pub fn demand(&self, target: usize, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.bytes.len() >= target { return Ok(RetirementDemand::default()); }
        if self.bytes.capacity() == 0 {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Vec<u8>>() + size_of::<Option<OriginalSourceBinding>>(),
                capacity_bytes: target, depth: 1, ..Default::default()
            });
        }
        if self.bytes.capacity() < target { return Err(ValueError::invariant("find path allocation changed extent")); }
        let header = size_of::<usize>();
        let count = (target - self.bytes.len()).min(TURN_WORK).min(copy.saturating_sub(header).max(1));
        Ok(RetirementDemand { copy_bytes: header + count, depth: 1, ..Default::default() })
    }

    /// ⏭ Allocates once or initializes one paid segment without changing the address.
    pub fn advance(&mut self, target: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("find path changed original source").into());
        }
        let demand = self.demand(target, cx.retained_grant().maximum_copy_bytes)?;
        if demand.depth == 0 { return Ok(true); }
        let binding = OriginalSourceBinding::borrow(cx);
        run_work(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                if demand.capacity_bytes != 0 {
                    if effect.actual().is_some() { return Err(ValueError::invariant("find path allocation recipient is occupied")); }
                    *effect.actual() = Some(0);
                    self.bytes.try_reserve_exact(target).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "find path allocation failed"))?;
                    self.binding = Some(binding);
                    let actual = self.bytes.capacity();
                    *effect.actual() = Some(actual);
                    progress.retained_capacity_bytes = actual;
                    if actual < target || actual > effect.grant().maximum_capacity_bytes {
                        return Err(ValueError::invariant("find path allocation differed from its grant").with_retained_progress(progress));
                    }
                } else {
                    let end = self.bytes.len() + demand.copy_bytes - size_of::<usize>();
                    self.bytes.resize(end, 0);
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        Ok(self.bytes.len() >= target)
    }

    /// 👁 Borrows the stable backing after initialization.
    pub fn as_bytes(&self) -> &[u8] { &self.bytes }

    /// ✍ Borrows writable path scratch for one original-source turn.
    pub fn as_bytes_mut(&mut self) -> &mut [u8] { &mut self.bytes }

    /// 📉 Quotes release of the complete byte allocation.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.is_empty() { return RetirementDemand::default(); }
        RetirementDemand {
            copy_bytes: size_of::<Vec<u8>>() + size_of::<Option<OriginalSourceBinding>>(),
            release_bytes: self.bytes.capacity(), depth: 1, ..Default::default()
        }
    }

    /// ♻ Releases the path on its original retirement source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if !self.binding.is_some_and(|binding| binding.matches(cx)) {
            return Err(ValueError::invariant("find path close requires its original source").into());
        }
        let demand = self.close_demand();
        close_original_source_effect_step(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.bytes = Vec::new();
                self.binding = None;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
                }))
            })();
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })
    }

    /// ✅ Confirms that no allocation remains in custody.
    pub fn is_empty(&self) -> bool { self.bytes.capacity() == 0 }
}

/// 📍 Resolves the selected worksheet without hashing or cloning its contents.
#[derive(Default)]
pub struct FindDiscovery {
    capture: WorksheetReadCapture,
    read: Option<OriginalWorksheetRead>,
    closing_read: Option<WorksheetReadRetirement>,
    identity: WorksheetIdentityCursor,
    workbook: FindPathBuffer,
    worksheet: FindPathBuffer,
    sheet: Option<(usize, usize)>,
    pending: Option<(PathKind, usize)>,
    ready: bool,
}

impl FindDiscovery {
    /// 📏 Quotes the next read transfer, path allocation, or worksheet lookup turn.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.ready { return Ok(RetirementDemand::default()); }
        if self.read.is_none() { return Ok(self.capture.next_demand()); }
        if let Some((kind, target)) = self.pending {
            let path = self.path(kind);
            if path.as_bytes().len() < target { return path.demand(target, copy); }
        }
        Ok(Self::lookup_demand())
    }

    /// ⏭ Performs one paid original-source turn and retains partial discovery.
    pub fn advance(&mut self, input: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>, owner: &Arc<XlsxSnapshot>, sheet: &str, cx: &mut StepContext<'_>) -> Result<DiscoveryStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        let generation = input.operation.generation;
        let revision = input.operation.canonical_base_revision;
        let Some(read) = self.read.as_ref() else {
            if self.capture.prepared() {
                self.capture.take(input, generation, revision, owner, &mut self.read, cx)?;
            } else {
                self.capture.prepare(input, generation, revision, owner, cx)?;
            }
            return Ok(Self::progress(before != cx.retained_progress()));
        };
        let sheet_identity = (sheet.as_ptr() as usize, sheet.len());
        if !read.matches_turn(cx) || !read.matches(generation, revision, owner) || self.sheet.is_some_and(|stored| stored != sheet_identity) {
            return Err(ValueError::invariant("find worksheet discovery requires its original input and read").into());
        }
        if self.ready { return Ok(DiscoveryStep::Complete); }
        if let Some((kind, target)) = self.pending {
            let path = match kind { PathKind::Workbook => &mut self.workbook, PathKind::Worksheet => &mut self.worksheet };
            if path.as_bytes().len() < target {
                path.advance(target, cx)?;
                return Ok(Self::progress(before != cx.retained_progress()));
            }
        }
        let demand = Self::lookup_demand();
        run_work(cx, demand, |effect| {
            let result = (|| {
                let ceiling = effect.remaining_work_units()?.min(TURN_WORK as u64);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.pending = None;
                self.sheet = Some(sheet_identity);
                for slot in 0..ceiling {
                    if slot != 0 && !effect.performed(1)? { break; }
                    match self.identity.advance_worksheet(read.snapshot(), sheet, self.workbook.as_bytes_mut(), self.worksheet.as_bytes_mut(), 1)
                        .map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))? {
                        (_, WorksheetIdentityStatus::Progress | WorksheetIdentityStatus::NeedBudget(1)) => {},
                        (_, WorksheetIdentityStatus::NeedWorkbookBytes(bytes)) => { self.pending = Some((PathKind::Workbook, bytes)); break; }
                        (_, WorksheetIdentityStatus::NeedWorksheetBytes(bytes)) => { self.pending = Some((PathKind::Worksheet, bytes)); break; }
                        (_, WorksheetIdentityStatus::Complete) => { self.ready = true; break; }
                        _ => return Err(ValueError::invariant("find worksheet discovery reached a revision-only frontier").with_retained_progress(progress)),
                    }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        Ok(if self.ready { DiscoveryStep::Complete } else { Self::progress(before != cx.retained_progress()) })
    }

    fn lookup_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<WorksheetIdentityCursor>() + size_of::<Option<(PathKind, usize)>>()
                + size_of::<Option<(usize, usize)>>() + size_of::<bool>() + TURN_WORK,
            depth: 1, ..Default::default()
        }
    }

    fn path(&self, kind: PathKind) -> &FindPathBuffer {
        match kind { PathKind::Workbook => &self.workbook, PathKind::Worksheet => &self.worksheet }
    }

    fn progress(advanced: bool) -> DiscoveryStep {
        if advanced { DiscoveryStep::Progress } else { DiscoveryStep::Waiting }
    }

    /// 📖 Lends the authenticated source after worksheet resolution.
    pub fn read(&self) -> Option<&OriginalWorksheetRead> {
        self.read.as_ref().filter(|read| self.ready && read.has_read())
    }

    /// 📦 Lends the canonical workbook path in stable original-source storage.
    pub fn workbook_path(&self) -> Option<&[u8]> {
        self.read()?;
        self.identity.workbook_path(self.workbook.as_bytes())
    }

    /// 📍 Identifies the validated worksheet part in the same original snapshot.
    pub fn worksheet_part_index(&self) -> Option<usize> {
        self.read()?;
        self.identity.worksheet_part_index()
    }

    /// 🔗 Borrows the authoritative relationship ID from the same worksheet resolution.
    pub fn worksheet_relationship_id(&self) -> Option<&str> {
        self.identity.worksheet_relationship_id(self.read()?.snapshot())
    }

    /// 📉 Quotes the next original retirement step.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.worksheet.is_empty() { return Ok(self.worksheet.close_demand()); }
        if !self.workbook.is_empty() { return Ok(self.workbook.close_demand()); }
        if let Some(close) = self.closing_read.as_ref().filter(|close| !close.is_empty()) { return close.demand(copy); }
        if self.read.as_ref().is_some_and(OriginalWorksheetRead::has_read) { return Ok(OriginalWorksheetRead::begin_close_demand()); }
        Ok(self.capture.close_demand())
    }

    /// ♻ Retires path storage, then the original read or unused transfer.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        let step = if !self.worksheet.is_empty() {
            self.worksheet.close_step(cx)?
        } else if !self.workbook.is_empty() {
            self.workbook.close_step(cx)?
        } else if let Some(close) = self.closing_read.as_mut().filter(|close| !close.is_empty()) {
            close.close_step(cx)?
        } else {
            let advanced = if let Some(read) = self.read.as_mut().filter(|read| read.has_read()) {
                read.begin_close(&mut self.closing_read, cx)?
            } else if self.capture.prepared() {
                self.capture.cancel(cx)?
            } else {
                return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
            };
            let progress = if advanced {
                RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
            } else {
                Default::default()
            };
            InteractiveJobCloseStep::Complete { progress }
        };
        Ok(match step {
            InteractiveJobCloseStep::Complete { progress } if !self.is_empty() => InteractiveJobCloseStep::Pending { progress },
            other => other,
        })
    }

    /// ✅ Confirms the original source and all allocated scratch have been released.
    pub fn is_empty(&self) -> bool {
        self.workbook.is_empty() && self.worksheet.is_empty() && !self.capture.prepared()
            && self.read.as_ref().is_none_or(|read| !read.has_read())
            && self.closing_read.as_ref().is_none_or(WorksheetReadRetirement::is_empty)
    }
}
