//! 🪪 Captures a Store-issued worksheet scratch allocation selection.
use super::{scratch_growth::ScratchGrowth, RevisionTreeFrame, WorksheetAddressCursor, WorksheetAddressStatus, XlsxSnapshot};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use std::mem::size_of;
use semio_os_kernel::os_store::snapshot_read::SnapshotRead;

pub use super::scratch_growth::{WorksheetScratchFailure, WorksheetScratchPhase};

enum ScratchBacking { Bytes { growth: Option<ScratchGrowth<u8>>, old: Option<Vec<u8>> }, Frames { growth: Option<ScratchGrowth<RevisionTreeFrame>>, old: Option<Vec<RevisionTreeFrame>> } }

/// 🧷 Holds only identities and the quoted target; the caller retains the original Store read.
pub struct WorksheetScratchSelection {
    lease: (usize, u16, u64),
    generation: u64,
    revision: [u8; 32],
    owner: usize,
    cursor: usize,
    status: WorksheetAddressStatus,
    demand: RetirementDemand,
    identity: (usize, usize, usize),
    target: usize,
    backing: ScratchBacking,
    swapped: bool,
}

impl WorksheetScratchSelection {
    /// 📏 Quotes the resident selection transfer without allocating.
    pub fn capture_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Captures one real Store lease and scratch allocation target under its original effect.
    pub fn capture(cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, generation: u64, revision: [u8; 32], status: WorksheetAddressStatus, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("worksheet scratch selection is occupied")); }
            let demand = Self::capture_demand();
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("worksheet scratch selection exceeded Work")); }
            let lease = read.lease_identity().ok_or_else(|| ValueError::invariant("worksheet scratch read has no lease"))?;
            if !read.commit_authority_matches(generation, revision) || cursor.closing || cursor.snapshot.is_none() || cursor.check_snapshot(read.get()).is_err() { return Err(ValueError::invariant("worksheet scratch source changed")); }
            let (demand, identity, target, backing) = match status {
                WorksheetAddressStatus::NeedWorkbookBytes(n) => (ScratchGrowth::allocation_demand(&cursor.workbook, n), Self::buffer_identity(&cursor.workbook), n, ScratchBacking::Bytes { growth: None, old: None }),
                WorksheetAddressStatus::NeedWorksheetBytes(n) => (ScratchGrowth::allocation_demand(&cursor.worksheet, n), Self::buffer_identity(&cursor.worksheet), n, ScratchBacking::Bytes { growth: None, old: None }),
                WorksheetAddressStatus::NeedSharedStringBytes(n) => (ScratchGrowth::allocation_demand(&cursor.shared_strings, n), Self::buffer_identity(&cursor.shared_strings), n, ScratchBacking::Bytes { growth: None, old: None }),
                WorksheetAddressStatus::NeedFrames(n) => { let target = cursor.frames_required(n); (ScratchGrowth::allocation_demand(&cursor.frames, target), Self::buffer_identity(&cursor.frames), target, ScratchBacking::Frames { growth: None, old: None }) },
                _ => return Err(ValueError::invariant("worksheet scratch allocation target is invalid")),
            };
            let demand = demand.map_err(|_| ValueError::invariant("worksheet scratch allocation quote is unavailable"))?;
            *output = Some(Self { lease, generation, revision, owner: read.get() as *const XlsxSnapshot as usize, cursor: cursor as *const WorksheetAddressCursor as usize, status, demand, identity, target, backing, swapped: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::capture_demand().copy_bytes, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch selection keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    fn buffer_identity<T>(buffer: &Vec<T>) -> (usize, usize, usize) { (buffer.as_ptr() as usize, buffer.len(), buffer.capacity()) }

    fn same_buffer(&self, cursor: &WorksheetAddressCursor) -> bool {
        let identity = match self.status {
            WorksheetAddressStatus::NeedWorkbookBytes(_) => Self::buffer_identity(&cursor.workbook),
            WorksheetAddressStatus::NeedWorksheetBytes(_) => Self::buffer_identity(&cursor.worksheet),
            WorksheetAddressStatus::NeedSharedStringBytes(_) => Self::buffer_identity(&cursor.shared_strings),
            WorksheetAddressStatus::NeedFrames(_) => Self::buffer_identity(&cursor.frames),
            _ => return false,
        };
        identity == self.identity
    }

    fn live(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> bool {
        !cursor.closing && cursor as *const WorksheetAddressCursor as usize == self.cursor && self.same_buffer(cursor)
            && read.lease_identity() == Some(self.lease) && read.commit_authority_matches(self.generation, self.revision)
            && read.get() as *const XlsxSnapshot as usize == self.owner && cursor.check_snapshot(read.get()).is_ok()
    }

    fn same_read(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> bool {
        cursor as *const WorksheetAddressCursor as usize == self.cursor && read.lease_identity() == Some(self.lease)
            && read.get() as *const XlsxSnapshot as usize == self.owner
    }

    fn has_original(&self) -> bool {
        match &self.backing { ScratchBacking::Bytes { old, .. } => old.is_some(), ScratchBacking::Frames { old, .. } => old.is_some() }
    }

    fn retained_bytes(&self) -> usize {
        match &self.backing {
            ScratchBacking::Bytes { growth, old } => growth.as_ref().map_or(0, ScratchGrowth::retained_bytes) + old.as_ref().map_or(0, |v| v.capacity() * size_of::<u8>()),
            ScratchBacking::Frames { growth, old } => growth.as_ref().map_or(0, ScratchGrowth::retained_bytes) + old.as_ref().map_or(0, |v| v.capacity() * size_of::<RevisionTreeFrame>()),
        }
    }

    /// 📦 Allocates the selected real scratch backing under one original-effect Work unit.
    pub fn allocate(&mut self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, WorksheetScratchFailure> {
        if !self.live(cursor, read) { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch source changed"))), work: 0 }; }
        if self.swapped { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch is already installed"))), work: 0 }; }
        let turn = match (&mut self.backing, self.status) {
            (ScratchBacking::Bytes { growth, .. }, WorksheetAddressStatus::NeedWorkbookBytes(_)) => ScratchGrowth::allocate_funded(&cursor.workbook, self.target, growth, effect),
            (ScratchBacking::Bytes { growth, .. }, WorksheetAddressStatus::NeedWorksheetBytes(_)) => ScratchGrowth::allocate_funded(&cursor.worksheet, self.target, growth, effect),
            (ScratchBacking::Bytes { growth, .. }, WorksheetAddressStatus::NeedSharedStringBytes(_)) => ScratchGrowth::allocate_funded(&cursor.shared_strings, self.target, growth, effect),
            (ScratchBacking::Frames { growth, .. }, WorksheetAddressStatus::NeedFrames(_)) => ScratchGrowth::allocate_funded(&cursor.frames, self.target, growth, effect),
            _ => return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch target changed"))), work: 0 },
        };
        RetainedWorkOutcome { result: turn.result.map_err(WorksheetScratchFailure::Growth), work: turn.work }
    }

    /// 🚦 Selects the next live or cleanup operation without mutating a phase field.
    pub fn phase(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> Result<WorksheetScratchPhase, WorksheetScratchFailure> {
        if !self.same_read(cursor, read) { return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch source changed"))); }
        if self.has_original() { return Ok(WorksheetScratchPhase::RetireOriginal); }
        if self.swapped { return Ok(WorksheetScratchPhase::RetireSelection); }
        let (allocated, failed) = match &self.backing {
            ScratchBacking::Bytes { growth, .. } => (growth.as_ref().map(ScratchGrowth::retained_bytes), growth.as_ref().is_some_and(ScratchGrowth::is_cancel_only)),
            ScratchBacking::Frames { growth, .. } => (growth.as_ref().map(ScratchGrowth::retained_bytes), growth.as_ref().is_some_and(ScratchGrowth::is_cancel_only)),
        };
        match allocated {
            None if !self.live(cursor, read) => Ok(WorksheetScratchPhase::RetireSelection),
            None => Ok(WorksheetScratchPhase::Allocate),
            Some(0) => Ok(WorksheetScratchPhase::RetireSelection),
            Some(_) if failed || !self.live(cursor, read) => Ok(WorksheetScratchPhase::CancelReplacement),
            Some(_) => Ok(if self.advance_demand(cursor, read)?.depth == 0 { WorksheetScratchPhase::Install } else { WorksheetScratchPhase::Copy }),
        }
    }

    /// 📏 Quotes the next selected copy after checking the same live read.
    pub fn advance_demand(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> Result<RetirementDemand, WorksheetScratchFailure> {
        if !self.live(cursor, read) { return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch source changed"))); }
        match (&self.backing, self.status) {
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedWorkbookBytes(_)) => growth.advance_demand(&cursor.workbook),
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedWorksheetBytes(_)) => growth.advance_demand(&cursor.worksheet),
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedSharedStringBytes(_)) => growth.advance_demand(&cursor.shared_strings),
            (ScratchBacking::Frames { growth: Some(growth), .. }, WorksheetAddressStatus::NeedFrames(_)) => growth.advance_demand(&cursor.frames),
            _ => return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch backing is absent"))),
        }.map_err(WorksheetScratchFailure::Growth)
    }

    /// 📏 Quotes replacement retirement for the exact read even after its epoch expires.
    pub fn cancel_demand(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> Result<RetirementDemand, WorksheetScratchFailure> {
        if !self.same_read(cursor, read) { return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch retirement source changed"))); }
        if self.has_original() { return self.original_retirement_demand(cursor, read); }
        Ok(match &self.backing { ScratchBacking::Bytes { growth: Some(growth), .. } => growth.cancel_demand(), ScratchBacking::Frames { growth: Some(growth), .. } => growth.cancel_demand(), _ => RetirementDemand::default() })
    }

    /// ⏭ Copies or initializes one selected scratch item on the same live read.
    pub fn advance(&mut self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, WorksheetScratchFailure> {
        if !self.live(cursor, read) { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch source changed"))), work: 0 }; }
        if self.swapped { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch is already installed"))), work: 0 }; }
        let turn = match (&mut self.backing, self.status) {
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedWorkbookBytes(_)) => growth.advance_funded(&cursor.workbook, effect),
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedWorksheetBytes(_)) => growth.advance_funded(&cursor.worksheet, effect),
            (ScratchBacking::Bytes { growth: Some(growth), .. }, WorksheetAddressStatus::NeedSharedStringBytes(_)) => growth.advance_funded(&cursor.shared_strings, effect),
            (ScratchBacking::Frames { growth: Some(growth), .. }, WorksheetAddressStatus::NeedFrames(_)) => growth.advance_funded(&cursor.frames, effect),
            _ => return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch backing is absent"))), work: 0 },
        };
        RetainedWorkOutcome { result: turn.result.map_err(WorksheetScratchFailure::Growth), work: turn.work }
    }

    fn swap_metadata() -> usize { size_of::<(usize, usize, usize)>() + size_of::<bool>() }

    /// 📏 Quotes both original header transfers and the rebound buffer identity.
    pub fn finish_demand(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> Result<RetirementDemand, WorksheetScratchFailure> {
        if !self.live(cursor, read) || self.swapped { return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch source changed"))); }
        let mut demand = match (&self.backing, self.status) {
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedWorkbookBytes(_)) => growth.finish_demand(&cursor.workbook, old),
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedWorksheetBytes(_)) => growth.finish_demand(&cursor.worksheet, old),
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedSharedStringBytes(_)) => growth.finish_demand(&cursor.shared_strings, old),
            (ScratchBacking::Frames { growth: Some(growth), old }, WorksheetAddressStatus::NeedFrames(_)) => growth.finish_demand(&cursor.frames, old),
            _ => return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch backing is absent"))),
        }.map_err(WorksheetScratchFailure::Growth)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(Self::swap_metadata()).ok_or_else(|| WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch swap quote overflow")))?;
        Ok(demand)
    }

    /// 📤 Installs the paid replacement and retains the original backing without freeing it.
    pub fn finish(&mut self, cursor: &mut WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, WorksheetScratchFailure> {
        let demand = match self.finish_demand(cursor, read) { Ok(demand) => demand, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }; }
        let turn = match (&mut self.backing, self.status) {
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedWorkbookBytes(_)) => growth.finish_funded(&mut cursor.workbook, old, effect),
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedWorksheetBytes(_)) => growth.finish_funded(&mut cursor.worksheet, old, effect),
            (ScratchBacking::Bytes { growth: Some(growth), old }, WorksheetAddressStatus::NeedSharedStringBytes(_)) => growth.finish_funded(&mut cursor.shared_strings, old, effect),
            (ScratchBacking::Frames { growth: Some(growth), old }, WorksheetAddressStatus::NeedFrames(_)) => growth.finish_funded(&mut cursor.frames, old, effect),
            _ => unreachable!("quoted scratch backing"),
        };
        let result = turn.result.map_err(WorksheetScratchFailure::Growth).map(|step| match step {
            RetainedCloneStep::Complete(mut progress) if progress.copied_items != 0 => {
                self.identity = match self.status { WorksheetAddressStatus::NeedWorkbookBytes(_) => Self::buffer_identity(&cursor.workbook), WorksheetAddressStatus::NeedWorksheetBytes(_) => Self::buffer_identity(&cursor.worksheet), WorksheetAddressStatus::NeedSharedStringBytes(_) => Self::buffer_identity(&cursor.shared_strings), WorksheetAddressStatus::NeedFrames(_) => Self::buffer_identity(&cursor.frames), _ => unreachable!() };
                self.swapped = true; progress.copied_bytes += Self::swap_metadata(); RetainedCloneStep::Complete(progress)
            },
            other => other,
        });
        RetainedWorkOutcome { result, work: turn.work }
    }

    /// 📏 Quotes the old allocation using the same read even after its epoch expires.
    pub fn original_retirement_demand(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>) -> Result<RetirementDemand, WorksheetScratchFailure> {
        if !self.same_read(cursor, read) { return Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch retirement source changed"))); }
        match &self.backing { ScratchBacking::Bytes { old, .. } => ScratchGrowth::<u8>::retire_original_demand(old), ScratchBacking::Frames { old, .. } => ScratchGrowth::<RevisionTreeFrame>::retire_original_demand(old) }.map_err(WorksheetScratchFailure::Growth)
    }

    /// ♻ Retires the retained original allocation on the same captured read.
    pub fn retire_original(&mut self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, WorksheetScratchFailure> {
        if !self.same_read(cursor, read) { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch retirement source changed"))), work: 0 }; }
        let turn = match &mut self.backing { ScratchBacking::Bytes { old, .. } => ScratchGrowth::<u8>::retire_original_funded(old, effect), ScratchBacking::Frames { old, .. } => ScratchGrowth::<RevisionTreeFrame>::retire_original_funded(old, effect) };
        RetainedWorkOutcome { result: turn.result.map_err(WorksheetScratchFailure::Growth), work: turn.work }
    }

    /// ♻ Releases replacement backing using the same read even if its Store epoch expired.
    pub fn cancel(&mut self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, WorksheetScratchFailure> {
        if !self.same_read(cursor, read) { return RetainedWorkOutcome { result: Err(WorksheetScratchFailure::Source(ValueError::invariant("worksheet scratch retirement source changed"))), work: 0 }; }
        if self.has_original() { return self.retire_original(cursor, read, effect); }
        let turn = match &mut self.backing {
            ScratchBacking::Bytes { growth: Some(growth), .. } => growth.cancel_funded(effect),
            ScratchBacking::Frames { growth: Some(growth), .. } => growth.cancel_funded(effect),
            _ => return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 },
        };
        RetainedWorkOutcome { result: turn.result.map_err(WorksheetScratchFailure::Growth), work: turn.work }
    }

    /// 📏 Returns the exact captured allocation quote and target.
    pub fn target(&self) -> (WorksheetAddressStatus, RetirementDemand) { (self.status, self.demand) }

    /// 🧭 Revalidates the same live read, Store epoch and resident cursor before a work turn.
    pub fn validate(&self, cursor: &WorksheetAddressCursor, read: &SnapshotRead<XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<bool, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if effect.remaining_work_units()? < 1 { return Ok(false); }
            if !effect.performed(1)? { return Err(ValueError::invariant("worksheet scratch validation exceeded Work")); }
            Ok(self.live(cursor, read))
        })();
        let work = effect.performed_since(boundary).expect("scratch selection validation keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// 📏 Quotes the non-owning selection header transfer after backing retirement.
    pub fn retirement_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() } }

    /// ♻ Clears the non-owning selection header under its original retirement effect.
    pub fn retire(slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if slot.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if slot.as_ref().is_some_and(|selection| selection.retained_bytes() != 0 || selection.has_original()) { return Err(ValueError::invariant("worksheet scratch backing needs retirement")); }
            let copy = Self::retirement_demand().copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("worksheet scratch selection retirement exceeded Work")); }
            *slot = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch selection retirement keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }
}

impl Drop for WorksheetScratchSelection {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.retained_bytes() == 0 && !self.has_original()), "worksheet scratch selection needs paid backing retirement"); }
}
