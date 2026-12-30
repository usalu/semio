//! 🧵️ Bounded ZIP package intake over caller-owned archive, path and output storage.
use semio_framework_deflate::{InflateRunBudget, RetainedInflateAllocationError, RetainedInflateAllocationStep, RetainedInflateCloseStep};
use semio_framework_deflate::zip_archive::{ZipDirectoryBudget, ZipDirectoryCursor, ZipDirectoryError, ZipDirectoryProgress, ZipEntryDecodeError, ZipEntryDecoder, ZipEntryOpenError, ZipEntryProgress, ZipEntryRangeCursor, ZipEntryRangeProgress, ZipIndexedEntry};
use semio_framework_value::paged::ByteReadSource;

#[path = "📍️path/🦀️.rs"]
mod path;
pub use path::*;
#[path = "📍️path/🧺️scratch/🦀️.rs"]
mod scratch;
pub use scratch::*;
#[path = "🗃️staging/🦀️.rs"]
mod staging;
pub use staging::*;
#[path = "📏️ledger/🦀️.rs"]
mod ledger;
pub use ledger::*;
#[path = "🔑️index/🦀️.rs"]
mod index;
use index::{PackagePathIndex, PackagePathProbe};
#[path = "🗂️collection/🦀️.rs"]
mod collection;
pub use collection::*;

const MAX_RECORDS: usize = 4096;
const MAX_PACKAGE_BYTES: usize = 1 << 30;

/// 🧭️ Each stage has one explicit owner-facing operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageIntakeStage { Preflight, Restart, Directory, Path, AwaitAdmission, Local, DecoderAdmission, Decode, CloseEntry, MemberReady, Done, Closing, Closed, Fault }
/// 🚨️ An intake refused its archive, path, index admission or decoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageIntakeError { TooLarge, TooManyFiles, Duplicate, WrongStage, Directory(ZipDirectoryError), Path(PackagePathError), Open(ZipEntryOpenError), Decode(ZipEntryDecodeError), Allocation(RetainedInflateAllocationError) }
/// 🪪️ A caller-owned bounded index must decide the normalized path before local header reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackagePathAdmission { Unique, Duplicate }
/// 🎟️ A fixed-frame transition's grant.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackageTransitionBudget { pub items: usize, pub copy_bytes: usize, pub work: usize }
/// 🧾️ Actual charged fixed-frame transition effects.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackageTransitionProgress { pub items: usize, pub copy_bytes: usize, pub work: usize }
/// 🎟️ A retained close turn's grant.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackageCloseBudget { pub items: usize, pub copy_bytes: usize, pub release_bytes: usize, pub work: u64 }
/// 🧹️ A retained close turn's actual effects.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackageCloseProgress { pub items: usize, pub copy_bytes: usize, pub released_bytes: usize, pub work: u64, pub done: bool }

/// 📦️ Owns fixed intake state and retained inflater only; source, normalized path, index and output remain with the caller.
pub struct PackageIntake {
    source_len: usize, remaining: usize, remaining_files: usize, archive_files: usize, archive_raw: usize, stage: PackageIntakeStage,
    directory: Option<ZipDirectoryCursor>, header: Option<ZipIndexedEntry>, path: Option<PackagePathCursor>, local: Option<ZipEntryRangeCursor>, decoder: Option<ZipEntryDecoder>, member_len: usize, last_entry: bool,
}
impl PackageIntake {
    /// 📥️ Begins a central-directory preflight under the remaining global package byte bound.
    pub fn new(source_len: usize, already_accepted_bytes: usize, already_accepted_files: usize) -> Result<Self, PackageIntakeError> {
        let remaining = MAX_PACKAGE_BYTES.checked_sub(already_accepted_bytes).ok_or(PackageIntakeError::TooLarge)?;
        let remaining_files = MAX_RECORDS.checked_sub(already_accepted_files).ok_or(PackageIntakeError::TooManyFiles)?;
        let directory = ZipDirectoryCursor::new_headers(source_len, MAX_RECORDS, remaining).map_err(PackageIntakeError::Directory)?;
        Ok(Self { source_len, remaining, remaining_files, archive_files: 0, archive_raw: 0, stage: PackageIntakeStage::Preflight, directory: Some(directory), header: None, path: None, local: None, decoder: None, member_len: 0, last_entry: false })
    }
    pub fn stage(&self) -> PackageIntakeStage { self.stage }
    pub fn archive_raw_bytes(&self) -> usize { self.archive_raw }
    pub fn archive_file_count(&self) -> usize { self.archive_files }
    pub fn member_raw_bytes(&self) -> usize { self.member_len }
    pub fn path_len(&self) -> Option<usize> { self.path.as_ref().map(PackagePathCursor::path_len) }
    fn fail(&mut self, error: PackageIntakeError) -> PackageIntakeError { self.stage = PackageIntakeStage::Fault; error }
    fn metadata_copy() -> usize { std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<PackagePathCursor>() }
    fn local_copy() -> usize { std::mem::size_of::<ZipIndexedEntry>() }
    fn transition(grant: PackageTransitionBudget, copy_bytes: usize) -> Option<PackageTransitionProgress> {
        (grant.items >= 1 && grant.copy_bytes >= copy_bytes && grant.work >= 1).then_some(PackageTransitionProgress { items: 1, copy_bytes, work: 1 })
    }
    /// 📐️ The next fixed-frame transition, where one is currently due.
    pub fn next_transition_demand(&self) -> Option<PackageTransitionBudget> {
        let copy_bytes = match self.stage {
            PackageIntakeStage::Restart => std::mem::size_of::<ZipDirectoryCursor>(),
            PackageIntakeStage::AwaitAdmission => std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<ZipEntryRangeCursor>(),
            PackageIntakeStage::DecoderAdmission => std::mem::size_of::<ZipEntryDecoder>() + std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<Option<ZipEntryRangeCursor>>(),
            PackageIntakeStage::MemberReady => std::mem::size_of::<PackagePathCursor>(),
            _ => return None,
        };
        Some(PackageTransitionBudget { items: 1, copy_bytes, work: 1 })
    }
    /// ⛽️ Quotes one directory action including the candidate handoff when due.
    pub fn next_directory_budget(&self, read_work: usize) -> Option<ZipDirectoryBudget> {
        if !matches!(self.stage, PackageIntakeStage::Preflight | PackageIntakeStage::Directory) { return None; }
        let cursor = self.directory.as_ref()?; let mut budget = cursor.next_step_budget(read_work)?;
        if self.stage == PackageIntakeStage::Directory && cursor.next_entry_may_emit() { budget.copy_bytes = budget.copy_bytes.checked_add(Self::metadata_copy())?; }
        Some(budget)
    }
    /// ⛽️ Quotes one deferred local-header action including its entry handoff when due.
    pub fn next_local_budget(&self, read_work: usize) -> Option<ZipDirectoryBudget> {
        if self.stage != PackageIntakeStage::Local { return None; }
        let cursor = self.local.as_ref()?; let mut budget = cursor.next_step_budget(read_work)?;
        if cursor.next_entry_may_emit() { budget.copy_bytes = budget.copy_bytes.checked_add(Self::local_copy())?; }
        Some(budget)
    }
    /// ⛽️ Quotes one normalized-path action using caller-owned scratch.
    pub fn next_path_budget(&self, read_work: usize) -> Option<PackagePathBudget> {
        if self.stage != PackageIntakeStage::Path { return None; }
        self.path.as_ref()?.next_step_budget(read_work)
    }
    /// ⏩️ Runs the metadata preflight or one candidate enumeration turn.
    pub fn directory_step<S: ByteReadSource + ?Sized>(&mut self, source: &S, mut budget: ZipDirectoryBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipDirectoryProgress, Result<(), PackageIntakeError>) {
        let mut empty = ZipDirectoryProgress::default();
        if !matches!(self.stage, PackageIntakeStage::Preflight | PackageIntakeStage::Directory) { return (empty, Err(PackageIntakeError::WrongStage)); }
        let cursor = self.directory.as_mut().expect("directory stage");
        let extra = if self.stage == PackageIntakeStage::Directory { Self::metadata_copy() } else { 0 };
        let reserved = budget.copy_bytes >= extra;
        if reserved { budget.copy_bytes -= extra; } else if cursor.next_entry_may_emit() { return (empty, Ok(())); } else { budget.reads = budget.reads.min(1); budget.items = budget.items.min(1); }
        let (mut step, result) = cursor.advance(source, budget, continue_work);
        if let Err(error) = result { let error = self.fail(PackageIntakeError::Directory(error)); return (step, Err(error)); }
        if let Some(entry) = step.entry.take() {
            if self.stage == PackageIntakeStage::Preflight {
                if !entry.is_directory() {
                    self.archive_files += 1;
                    if self.archive_files > self.remaining_files { let error = self.fail(PackageIntakeError::TooManyFiles); return (step, Err(error)); }
                    self.archive_raw += entry.raw_len();
                }
            } else if !entry.is_directory() {
                if !reserved { let error = self.fail(PackageIntakeError::WrongStage); return (step, Err(error)); }
                step.copy_bytes += extra; self.member_len = entry.raw_len(); self.last_entry = step.done;
                match PackagePathCursor::new(entry.name_range(), self.source_len) {
                    Ok(path) => { self.header = Some(entry); self.path = Some(path); self.stage = PackageIntakeStage::Path; }
                    Err(error) => { let error = self.fail(PackageIntakeError::Path(error)); return (step, Err(error)); }
                }
            }
        }
        if step.done {
            if self.stage == PackageIntakeStage::Preflight { self.stage = PackageIntakeStage::Restart; }
            else if self.stage == PackageIntakeStage::Directory { self.stage = PackageIntakeStage::Done; }
        }
        empty.done = self.stage == PackageIntakeStage::Done;
        step.done = empty.done;
        (step, Ok(()))
    }
    /// 🔁️ Starts the second, candidate-producing pass after complete envelope admission.
    pub fn restart(&mut self, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.stage != PackageIntakeStage::Restart { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let Some(step) = Self::transition(grant, std::mem::size_of::<ZipDirectoryCursor>()) else { return (Default::default(), Ok(false)) };
        match ZipDirectoryCursor::new_headers(self.source_len, MAX_RECORDS, self.remaining) {
            Ok(cursor) => { self.directory = Some(cursor); self.stage = PackageIntakeStage::Directory; (step, Ok(true)) }
            Err(error) => { let error = self.fail(PackageIntakeError::Directory(error)); (step, Err(error)) }
        }
    }
    /// 📍️ Produces the next normalized candidate into caller-owned scratch.
    pub fn path_step<S: ByteReadSource + ?Sized>(&mut self, source: &S, scratch: &mut [u8], budget: PackagePathBudget, continue_work: &mut dyn FnMut() -> bool) -> (PackagePathProgress, Result<(), PackageIntakeError>) {
        if self.stage != PackageIntakeStage::Path { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let (step, result) = self.path.as_mut().expect("path stage").advance(source, scratch, budget, continue_work);
        if let Err(error) = result { let error = self.fail(PackageIntakeError::Path(error)); return (step, Err(error)); }
        if step.done { self.stage = PackageIntakeStage::AwaitAdmission; }
        (step, Ok(()))
    }
    /// 🪪️ Accepts only the caller's checked index decision; a duplicate is refused before local-header access.
    pub fn admit_path(&mut self, admission: PackagePathAdmission, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.stage != PackageIntakeStage::AwaitAdmission { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let copy = std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<ZipEntryRangeCursor>();
        let Some(step) = Self::transition(grant, copy) else { return (Default::default(), Ok(false)) };
        if admission == PackagePathAdmission::Duplicate { let error = self.fail(PackageIntakeError::Duplicate); return (step, Err(error)); }
        match self.header.take().and_then(ZipIndexedEntry::into_range_cursor) {
            Some(local) => { self.local = Some(local); self.stage = PackageIntakeStage::Local; (step, Ok(true)) }
            None => { let error = self.fail(PackageIntakeError::WrongStage); (step, Err(error)) }
        }
    }
    /// 🔎️ Checks the admitted member's local range without retaining a source borrow.
    pub fn local_step<S: ByteReadSource + ?Sized>(&mut self, source: &S, mut budget: ZipDirectoryBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipEntryRangeProgress, Result<(), PackageIntakeError>) {
        if self.stage != PackageIntakeStage::Local { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let cursor = self.local.as_mut().expect("local stage"); let extra = Self::local_copy(); let reserved = budget.copy_bytes >= extra;
        if reserved { budget.copy_bytes -= extra; } else if cursor.next_entry_may_emit() { return (Default::default(), Ok(())); } else { budget.reads = budget.reads.min(1); budget.items = budget.items.min(1); }
        let (mut step, result) = cursor.advance(source, budget, continue_work);
        if let Err(error) = result { let error = self.fail(PackageIntakeError::Directory(error)); return (step, Err(error)); }
        if let Some(entry) = step.entry.take() {
            if !reserved { let error = self.fail(PackageIntakeError::WrongStage); return (step, Err(error)); }
            step.copy_bytes += extra; self.header = Some(entry); self.stage = PackageIntakeStage::DecoderAdmission;
        }
        (step, Ok(()))
    }
    /// 🏗️ Admits the fixed decoder frame; its history allocation has a separate grant.
    pub fn admit_decoder(&mut self, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.stage != PackageIntakeStage::DecoderAdmission { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let copy = std::mem::size_of::<ZipEntryDecoder>() + std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<Option<ZipEntryRangeCursor>>();
        let Some(step) = Self::transition(grant, copy) else { return (Default::default(), Ok(false)) };
        match self.header.as_ref().expect("validated header").entry_decoder(self.remaining) {
            Ok(Some(decoder)) => { self.decoder = Some(decoder); self.header = None; self.local = None; self.stage = PackageIntakeStage::Decode; (step, Ok(true)) }
            Ok(None) => { let error = self.fail(PackageIntakeError::WrongStage); (step, Err(error)) }
            Err(error) => { let error = self.fail(PackageIntakeError::Open(error)); (step, Err(error)) }
        }
    }
    pub fn data_range(&self) -> Option<std::ops::Range<usize>> { self.decoder.as_ref().map(ZipEntryDecoder::data_range) }
    pub fn compressed_read(&self) -> Option<usize> { self.decoder.as_ref().map(ZipEntryDecoder::compressed_read) }
    pub fn next_history_allocation_bytes(&self) -> Option<usize> { self.decoder.as_ref().and_then(ZipEntryDecoder::next_allocation_bytes) }
    /// 📐️ Quotes the original effect required by the active member's retained history.
    pub fn history_funding_demand(&self) -> Option<(semio_framework_value::RetirementDemand, u64)> {
        if self.stage != PackageIntakeStage::Decode { return None; }
        self.decoder.as_ref()?.history_funding_demand()
    }
    /// 🎟️ Funds only this intake's active decoder through the original allocation and Work effect.
    pub fn reserve_history_funded(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress, semio_framework_deflate::RetainedInflateFundedError> {
        if self.stage != PackageIntakeStage::Decode { return semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_deflate::RetainedInflateFundedError::Work(semio_framework_value::ValueError::invariant("package intake has no active decoder"))), work: 0 }; }
        self.decoder.as_mut().expect("decoder stage").reserve_history_funded(effect)
    }
    pub fn reserve_history(&mut self, maximum_bytes: usize) -> Result<RetainedInflateAllocationStep, PackageIntakeError> {
        if self.stage != PackageIntakeStage::Decode { return Err(PackageIntakeError::WrongStage); }
        self.decoder.as_mut().expect("decoder stage").reserve_history(maximum_bytes).map_err(PackageIntakeError::Allocation)
    }
    pub fn next_decode_budget(&self, input_available: bool, output_available: bool, copy_overhead: usize, read_work: u64) -> Option<InflateRunBudget> {
        (self.stage == PackageIntakeStage::Decode).then(|| self.decoder.as_ref()?.next_step_budget(input_available, output_available, copy_overhead, read_work)).flatten()
    }
    /// 🚰️ Writes provisional output into caller-owned storage; do not commit it until MemberReady.
    pub fn decode_step(&mut self, input: &[u8], input_complete: bool, output: &mut [u8], budget: InflateRunBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipEntryProgress, Result<(), PackageIntakeError>) {
        if self.stage != PackageIntakeStage::Decode { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let (step, result) = self.decoder.as_mut().expect("decoder stage").advance(input, input_complete, output, budget, continue_work);
        if let Err(error) = result { let error = self.fail(PackageIntakeError::Decode(error)); return (step, Err(error)); }
        if step.done { self.stage = PackageIntakeStage::CloseEntry; }
        (step, Ok(()))
    }
    /// 🛑️ Cancels without committing the current member; owner rolls back its index reservation and provisional output.
    pub fn begin_close(&mut self) { if self.stage != PackageIntakeStage::Closed { self.stage = PackageIntakeStage::Closing; } }
    /// 📐️ The next close grant, excluding the enclosing owner's fixed frame.
    pub fn next_close_demand(&self) -> Option<PackageCloseBudget> {
        if !matches!(self.stage, PackageIntakeStage::CloseEntry | PackageIntakeStage::Closing) { return None; }
        match &self.decoder {
            Some(decoder) if !decoder.terminal_is_empty() => {
                let release_bytes = decoder.close_demands().release_bytes;
                Some(PackageCloseBudget { items: usize::from(release_bytes == 0), copy_bytes: 0, release_bytes, work: 1 })
            }
            Some(_) => Some(PackageCloseBudget { items: 1, copy_bytes: std::mem::size_of::<ZipEntryDecoder>(), release_bytes: 0, work: 1 }),
            None => {
                let copy_bytes = if self.stage != PackageIntakeStage::Closing { 0 }
                    else if self.local.is_some() { std::mem::size_of::<Option<ZipEntryRangeCursor>>() }
                    else if self.header.is_some() { std::mem::size_of::<Option<ZipIndexedEntry>>() }
                    else if self.path.is_some() { std::mem::size_of::<Option<PackagePathCursor>>() }
                    else if self.directory.is_some() { std::mem::size_of::<Option<ZipDirectoryCursor>>() }
                    else { 0 };
                Some(PackageCloseBudget { items: 1, copy_bytes, release_bytes: 0, work: 1 })
            },
        }
    }
    /// 🧹️ Settles one retained close action; verified output becomes ready only after decoder retirement.
    pub fn close_step(&mut self, grant: PackageCloseBudget) -> Result<PackageCloseProgress, PackageIntakeError> {
        let demand = self.next_close_demand().ok_or(PackageIntakeError::WrongStage)?;
        if grant.items < demand.items || grant.copy_bytes < demand.copy_bytes || grant.release_bytes < demand.release_bytes || grant.work < demand.work { return Ok(Default::default()); }
        if let Some(decoder) = &mut self.decoder {
            if !decoder.terminal_is_empty() {
                let turn = decoder.close_step(grant.items, grant.release_bytes); let work = decoder.last_close_work().max(1);
                return Ok(match turn { RetainedInflateCloseStep::Pending { released_items, released_bytes } => PackageCloseProgress { items: released_items, released_bytes, work, ..Default::default() }, RetainedInflateCloseStep::Complete => PackageCloseProgress { items: 1, work, ..Default::default() } });
            }
            self.decoder = None;
            if self.stage == PackageIntakeStage::Closing { return Ok(PackageCloseProgress { items: demand.items, copy_bytes: demand.copy_bytes, work: 1, ..Default::default() }); }
        }
        if self.stage == PackageIntakeStage::Closing && demand.copy_bytes != 0 {
            if self.local.is_some() { self.local = None; }
            else if self.header.is_some() { self.header = None; }
            else if self.path.is_some() { self.path = None; }
            else if self.directory.is_some() { self.directory = None; }
            return Ok(PackageCloseProgress { items: 1, copy_bytes: demand.copy_bytes, work: 1, ..Default::default() });
        }
        let ready = self.stage == PackageIntakeStage::CloseEntry;
        self.stage = if ready { PackageIntakeStage::MemberReady } else { PackageIntakeStage::Closed };
        Ok(PackageCloseProgress { items: demand.items, copy_bytes: demand.copy_bytes, work: 1, done: true, ..Default::default() })
    }
    pub fn terminal_is_empty(&self) -> bool { self.stage == PackageIntakeStage::Closed && self.decoder.is_none() && self.local.is_none() && self.header.is_none() && self.path.is_none() && self.directory.is_none() }
    /// ✅️ The caller has committed the verified member and its admitted path to its own index.
    pub fn acknowledge_member(&mut self, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.stage != PackageIntakeStage::MemberReady { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let Some(step) = Self::transition(grant, std::mem::size_of::<PackagePathCursor>()) else { return (Default::default(), Ok(false)) };
        self.path = None; self.stage = if self.last_entry { PackageIntakeStage::Done } else { PackageIntakeStage::Directory };
        (step, Ok(true))
    }
}

#[cfg(any(test, feature = "testing"))]
#[path = "🧺️source/🦀️.rs"]
mod stable_source;
#[cfg(any(test, feature = "testing"))]
#[path = "🧭️preflight/🦀️.rs"]
mod preflight;
#[cfg(any(test, feature = "testing"))]
#[path = "direct-member.rs"]
pub(super) mod direct_member;

#[cfg(feature = "testing")]
pub use stable_source::{SourceExclusive, StableSource, retirement_step};
#[cfg(feature = "testing")]
pub use preflight::{SourceArchive, SourceArchiveSet, SourcePreflight};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
