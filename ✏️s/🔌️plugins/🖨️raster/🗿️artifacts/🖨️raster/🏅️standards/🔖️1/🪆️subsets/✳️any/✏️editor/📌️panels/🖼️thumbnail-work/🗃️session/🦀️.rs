//! 🗃️ One exact Raster thumbnail pending or sealed against a committed artifact frontier.
use super::*;
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};

/// 📏️ Maximum retained exact asset-key length.
pub const MAX_KEY_BYTES: usize = 128;

#[derive(Clone, Copy)]
struct Pending { operation: u64, key: [u8; MAX_KEY_BYTES], length: usize }
#[derive(Clone, Copy)]
struct Committed { generation: u64, revision: [u8; 32], incarnation: u64 }

/// 📬️ The result of a post-commit settlement turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionStep { Noop, Acknowledged, CleanupPending }

/// 🎨️ One paid, fixed-size preview copied out of its original session loan.
#[derive(Clone, Copy)]
pub struct ThumbnailProjection { key: [u8; MAX_KEY_BYTES], length: usize, cells: Cells }
impl ThumbnailProjection {
    /// 🔎️ Borrows copied cells only for the exact certified asset key.
    pub fn cells_for(&self, key: &str) -> Option<&Cells> { (self.key[..self.length] == *key.as_bytes()).then_some(&self.cells) }
}

/// 🪆️ Retains one source-certified result and its controlled cancellation frontier.
#[derive(Default)]
pub struct RasterThumbnailSession {
    ready: Option<RasterThumbnailReady>,
    work: Option<RasterThumbnailWork>,
    work_cleanup: Option<ControlledRetirement<RasterThumbnailWork>>,
    cleanup: Option<ControlledRetirement<RasterThumbnailReady>>,
    pending: Option<Pending>,
    committed: Option<Committed>,
    text: Option<semio_plugin::UiText>,
    text_cleanup: Option<ControlledRetirement<semio_plugin::UiText>>,
    text_done: bool,
    text_source: usize,
}

impl RasterThumbnailSession {
    /// 🪹️ A new producer may enter only after every previous owner is retired.
    pub fn is_vacant(&self) -> bool {
        self.pending.is_none() && self.ready.is_none() && self.work.is_none() && self.cleanup.is_none() && self.work_cleanup.is_none() && self.text.is_none() && self.text_cleanup.is_none() && self.committed.is_none()
    }

    /// 📏️ Quotes the original scan owner and exact-key transfer.
    pub fn start_demands() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<RasterThumbnailWork>>() + std::mem::size_of::<Option<Pending>>(), depth: 1, ..Default::default() }
    }

    /// ⛽️ Quotes the fixed key initialization and input copy.
    pub fn start_work(key_bytes: usize) -> u64 { (MAX_KEY_BYTES as u64).saturating_add(key_bytes as u64).saturating_add(1) }

    /// 🎟️ Admits one source-owned scan before its producer emits the artifact.
    pub fn start(&mut self, operation: u64, key: &str, work: RasterThumbnailWork, grant: RetainedCloneGrant) -> RetainedWorkOutcome<RetainedCloneProgress, RasterThumbnailWork> {
        let demand = Self::start_demands();
        if key.is_empty() || key.len() > MAX_KEY_BYTES || !work.has_source() || self.pending.is_some() || self.ready.is_some() || self.work.is_some() || self.cleanup.is_some() || self.work_cleanup.is_some() || self.text.is_some() || self.text_cleanup.is_some() || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return RetainedWorkOutcome { result: Err(work), work: 0 };
        }
        let mut bytes = [0; MAX_KEY_BYTES];
        bytes[..key.len()].copy_from_slice(key.as_bytes());
        self.pending = Some(Pending { operation, key: bytes, length: key.len() });
        self.work = Some(work);
        RetainedWorkOutcome { result: Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), work: Self::start_work(key.len()) as u128 }
    }

    /// ⏭️ Advances only the matching original scan by the caller-funded budget.
    pub fn advance(&mut self, operation: u64, budget: usize) -> usize {
        if self.pending.as_ref().is_none_or(|pending| pending.operation != operation) { return 0; }
        self.work.as_mut().map_or(0, |work| work.advance(budget))
    }

    /// 🔐️ Checks the matching scan’s original version and retained image.
    pub fn matches_source(&self, operation: u64, key: &str, version: RasterThumbnailVersion, image: &SemioImageSnapshot) -> bool {
        self.pending.as_ref().is_some_and(|pending| pending.operation == operation && pending.key[..pending.length] == *key.as_bytes()) && self.work.as_ref().is_some_and(|work| work.matches_source(version, image))
    }

    /// ✅️ Reports completion only for the operation that admitted this scan.
    pub fn is_complete(&self, operation: u64) -> bool {
        self.pending.as_ref().is_some_and(|pending| pending.operation == operation) && self.work.as_ref().is_some_and(RasterThumbnailWork::is_complete)
    }

    /// 📈️ Reports the matching scan’s completed bounded work.
    pub fn progress(&self, operation: u64) -> Option<u64> {
        self.pending.as_ref().filter(|pending| pending.operation == operation).and_then(|_| self.work.as_ref()).map(RasterThumbnailWork::progress)
    }

    /// 📏️ Quotes transfer of a finished scan into the certified ready owner.
    pub fn complete_demands() -> RetirementDemand {
        RetirementDemand { copy_bytes: RasterThumbnailWork::publish_demands().copy_bytes + std::mem::size_of::<Option<RasterThumbnailWork>>() + std::mem::size_of::<Option<RasterThumbnailReady>>(), depth: 1, ..Default::default() }
    }

    /// ✅️ Retains only the completed result of the matching image and captured version.
    pub fn complete(&mut self, operation: u64, version: RasterThumbnailVersion, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(bool, RetainedCloneProgress), ()> {
        if self.pending.as_ref().is_none_or(|pending| pending.operation != operation) || self.ready.is_some() { return RetainedWorkOutcome { result: Ok((false, RetainedCloneProgress::default())), work: 0 }; }
        let demand = Self::complete_demands();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let Some(work) = self.work.as_mut() else { return RetainedWorkOutcome { result: Ok((false, RetainedCloneProgress::default())), work: 0 } };
        let Ok(Some((ready, _))) = work.take_if(version, image, grant).result else { return RetainedWorkOutcome { result: Ok((false, RetainedCloneProgress::default())), work: 0 } };
        self.work = None;
        self.ready = Some(ready);
        RetainedWorkOutcome { result: Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
    }

    /// 📏️ Quotes the fixed source-result and exact-key transfer.
    pub fn stage_demands() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<RasterThumbnailReady>>() + std::mem::size_of::<Option<Pending>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Retains one complete result without replacing any existing owner.
    pub fn stage(&mut self, operation: u64, key: &str, ready: RasterThumbnailReady, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<RetainedCloneProgress, RasterThumbnailReady> {
        let demand = Self::stage_demands();
        if key.is_empty() || key.len() > MAX_KEY_BYTES || self.pending.is_some() || self.ready.is_some() || self.work.is_some() || self.cleanup.is_some() || self.work_cleanup.is_some() || self.text.is_some() || self.text_cleanup.is_some() || !std::ptr::eq(ready.image(), image) || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return RetainedWorkOutcome { result: Err(ready), work: 0 };
        }
        let mut bytes = [0; MAX_KEY_BYTES];
        bytes[..key.len()].copy_from_slice(key.as_bytes());
        self.pending = Some(Pending { operation, key: bytes, length: key.len() });
        self.ready = Some(ready);
        RetainedWorkOutcome { result: Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), work: Self::start_work(key.len()) as u128 }
    }

    /// 📏️ Quotes either a fixed committed frontier or a stale result's retirement handoff.
    pub fn commit_demands(stale: bool) -> RetirementDemand {
        let copy_bytes = if stale { std::mem::size_of::<Option<RasterThumbnailReady>>() + std::mem::size_of::<Option<ControlledRetirement<RasterThumbnailReady>>>() + std::mem::size_of::<Option<RasterThumbnailWork>>() + std::mem::size_of::<Option<ControlledRetirement<RasterThumbnailWork>>>() + std::mem::size_of::<Option<semio_plugin::UiText>>() + std::mem::size_of::<Option<ControlledRetirement<semio_plugin::UiText>>>() } else { std::mem::size_of::<Option<Committed>>() };
        RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }

    /// 🧾️ Seals only the matching committed operation, or begins retained stale cleanup.
    pub fn commit(&mut self, operation: u64, generation: u64, revision: [u8; 32], incarnation: u64, stale: bool, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(SessionStep, RetainedCloneProgress), ()> {
        let Some(pending) = self.pending.as_ref() else { return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work: 0 } };
        if pending.operation != operation { return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work: 0 }; }
        if let Some(committed) = self.committed.as_ref() {
            return RetainedWorkOutcome { result: if stale || (committed.generation == generation && committed.revision == revision && committed.incarnation == incarnation) { Ok((SessionStep::Acknowledged, RetainedCloneProgress::default())) } else { Err(()) }, work: 0 };
        }
        if self.cleanup.is_some() || self.work_cleanup.is_some() || self.text_cleanup.is_some() { return RetainedWorkOutcome { result: Ok((SessionStep::CleanupPending, RetainedCloneProgress::default())), work: 0 }; }
        if self.ready.is_none() && (self.work.is_none() || !stale) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let demand = Self::commit_demands(stale);
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let step = if stale {
            self.cleanup = self.ready.take().map(ControlledRetirement::retain);
            self.work_cleanup = self.work.take().map(ControlledRetirement::retain);
            self.text_cleanup = self.text.take().map(ControlledRetirement::retain);
            SessionStep::CleanupPending
        } else {
            self.committed = Some(Committed { generation, revision, incarnation });
            SessionStep::Acknowledged
        };
        RetainedWorkOutcome { result: Ok((step, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
    }

    /// ♻️ Lends stale custody to its selected original retirement turn.
    pub fn cleanup_owner_mut(&mut self) -> Option<&mut ControlledRetirement<RasterThumbnailReady>> { self.cleanup.as_mut() }

    /// ♻️ Lends an interrupted scan to its original retirement turn.
    pub fn work_cleanup_owner_mut(&mut self) -> Option<&mut ControlledRetirement<RasterThumbnailWork>> { self.work_cleanup.as_mut() }

    /// ♻️ Lends stale text custody to its original retirement turn.
    pub fn text_cleanup_owner_mut(&mut self) -> Option<&mut ControlledRetirement<semio_plugin::UiText>> { self.text_cleanup.as_mut() }

    /// 🏁️ Clears only a fully retired stale frontier under its fixed transfer grant.
    pub fn finish_cleanup(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(bool, RetainedCloneProgress), ()> {
        if self.cleanup.is_none() && self.work_cleanup.is_none() && self.text_cleanup.is_none() || !self.cleanup.as_ref().is_none_or(ControlledRetirement::terminal_is_empty) || !self.work_cleanup.as_ref().is_none_or(ControlledRetirement::terminal_is_empty) || !self.text_cleanup.as_ref().is_none_or(ControlledRetirement::terminal_is_empty) { return RetainedWorkOutcome { result: Ok((false, RetainedCloneProgress::default())), work: 0 }; }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<RasterThumbnailReady>>>() + std::mem::size_of::<Option<ControlledRetirement<RasterThumbnailWork>>>() + std::mem::size_of::<Option<ControlledRetirement<semio_plugin::UiText>>>() + std::mem::size_of::<Option<Pending>>() + std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        self.cleanup = None;
        self.work_cleanup = None;
        self.text_cleanup = None;
        self.text_done = false;
        self.text_source = 0;
        self.pending = None;
        RetainedWorkOutcome { result: Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
    }

    /// 🗝️ Borrows the exact key only after a committed frontier exists.
    pub fn committed_key(&self) -> Option<&str> {
        self.committed.as_ref()?;
        let pending = self.pending.as_ref()?;
        std::str::from_utf8(&pending.key[..pending.length]).ok()
    }

    /// 📏️ Quotes the fixed, non-owning result copied out of the session loan.
    pub fn projection_demands() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailProjection>(), depth: 1, ..Default::default() }
    }

    /// ⛽️ Quotes the fixed key and cell copy work.
    pub fn projection_work() -> u64 { (2 * MAX_KEY_BYTES + 32 + std::mem::size_of::<Cells>() / std::mem::size_of::<[u8; 4]>()) as u64 }

    /// 📤️ Copies only exact-current cells and their key under the caller’s transfer grant.
    pub fn project(&self, key: &str, generation: u64, revision: &[u8; 32], incarnation: u64, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(ThumbnailProjection, RetainedCloneProgress)>, ()> {
        let Some(cells) = self.read(key, generation, revision, incarnation, image) else { return RetainedWorkOutcome { result: Ok(None), work: 0 } };
        let demand = Self::projection_demands();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let pending = self.pending.as_ref().expect("a readable preview has its pending key");
        let projection = ThumbnailProjection { key: pending.key, length: pending.length, cells: *cells };
        RetainedWorkOutcome { result: Ok(Some((projection, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))), work: Self::projection_work() as u128 }
    }

    /// 🔎️ Borrows cells only for the exact key, current committed frontier and retained image.
    pub fn read(&self, key: &str, generation: u64, revision: &[u8; 32], incarnation: u64, image: &SemioImageSnapshot) -> Option<&Cells> {
        let pending = self.pending.as_ref()?;
        let committed = self.committed.as_ref()?;
        if pending.key[..pending.length] != *key.as_bytes() || committed.generation != generation || committed.revision != *revision || committed.incarnation != incarnation { return None; }
        let ready = self.ready.as_ref()?;
        std::ptr::eq(ready.image(), image).then(|| ready.cells())
    }
}

impl RetireOwned for RasterThumbnailSession {
    type RetirementCursor = <(((Option<RasterThumbnailReady>, Option<ControlledRetirement<RasterThumbnailReady>>), (Option<RasterThumbnailWork>, Option<ControlledRetirement<RasterThumbnailWork>>)), (Option<semio_plugin::UiText>, Option<ControlledRetirement<semio_plugin::UiText>>)) as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { (((self.ready, self.cleanup), (self.work, self.work_cleanup)), (self.text, self.text_cleanup)).retirement_seed() }
    fn controlled_retirement_supported() -> bool { <(((Option<RasterThumbnailReady>, Option<ControlledRetirement<RasterThumbnailReady>>), (Option<RasterThumbnailWork>, Option<ControlledRetirement<RasterThumbnailWork>>)), (Option<semio_plugin::UiText>, Option<ControlledRetirement<semio_plugin::UiText>>)) as RetireOwned>::controlled_retirement_supported() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "📤️uri/🦀️.rs"]
mod uri;
