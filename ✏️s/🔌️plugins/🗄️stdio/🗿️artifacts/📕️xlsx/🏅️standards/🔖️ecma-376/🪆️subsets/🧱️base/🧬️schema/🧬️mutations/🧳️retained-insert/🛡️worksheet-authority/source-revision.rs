//! 🔐 Revision verification from an issued Store worksheet location.
use super::{
    StoreWorksheetLocation,
    xlsx_inferences::cell_address::{
        RevisionSharedStringEntryCursor, RevisionSharedStringEntryStatus,
        RevisionSharedStringEntryStorage, RevisionSharedStringIndexCursor,
        RevisionSharedStringIndexStatus, XlsxWorksheetAddress,
        worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus},
    },
    xlsx_model::{
        snapshot::XlsxSnapshot,
        vocabulary::revision::{MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus},
    },
};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneRef, retained_clone_grant_admits},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 💾 Caller-owned scratch. Preserve initialized frame and path prefixes whenever growing storage.
pub(crate) struct StoreWorksheetRevisionScratch<'a> {
    pub frames: &'a mut [RevisionTreeFrame],
    pub workbook_path: &'a mut [u8],
    pub shared_string_path: &'a mut [u8],
}

/// 🚦 Distinguishes paid progress, a future resource request, and the final address decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreWorksheetRevisionStep {
    Progress,
    NeedWork(usize),
    NeedGrant,
    NeedFrames(usize),
    NeedWorkbookPath(usize),
    NeedSharedStringPath(usize),
    Complete(bool),
}

/// 🧾 Carries admitted metadata and scratch writes alongside the revision result.
pub struct StoreWorksheetRevisionAdvance {
    pub step: StoreWorksheetRevisionStep,
    pub progress: RetainedCloneProgress,
}

#[derive(Clone, Copy)]
enum Phase {
    Address,
    SharedIndex,
    Workbook(usize),
    SharedString(usize),
    Complete(bool),
}

/// 🪪 Rebuilds the canonical revision with the same address and shared-string streams as cold replay.
pub struct StoreWorksheetRevision {
    snapshot: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    sheet_data: usize,
    phase: Phase,
    hash: RevisionHashStream,
    revision: RevisionAddressCursor,
    shared_index: RevisionSharedStringIndexCursor,
    workbook: WorksheetIdentityCursor,
    shared_string: RevisionSharedStringEntryCursor,
}

impl StoreWorksheetRevision {
    /// 📦 Quotes placement or retirement of the fixed cursor.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📏 Quotes fixed metadata and the largest scratch write per authorized work unit.
    pub fn advance_demand(maximum_work: usize) -> Result<RetirementDemand, ValueError> {
        let copy_bytes = maximum_work.checked_mul(size_of::<RevisionTreeFrame>())
            .and_then(|bytes| bytes.checked_add(size_of::<Self>() + 2 * size_of::<RevisionTreeFrame>()))
            .ok_or_else(|| ValueError::invariant("Store worksheet revision copy quote overflow"))?;
        Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 🎟️ Starts from the completed location of these exact source references.
    pub fn receive(
        location: &StoreWorksheetLocation,
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() {
                return Err(ValueError::invariant("Store worksheet revision output occupied"));
            }
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            location.root_for_revision(snapshot, address)?;
            let sheet_data = location.sheet_data_index().ok_or_else(|| ValueError::invariant("Store sheetData coordinate unavailable"))?;
            *output = Some(Self {
                snapshot: snapshot.reference_identity(),
                address: address.reference_identity(),
                sheet_data,
                phase: Phase::Address,
                hash: Default::default(),
                revision: Default::default(),
                shared_index: Default::default(),
                workbook: Default::default(),
                shared_string: Default::default(),
            });
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ⏭️ Drives one powered traversal step against the same source and scratch prefixes.
    pub(crate) fn advance(
        &mut self,
        location: &StoreWorksheetLocation,
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
        scratch: StoreWorksheetRevisionScratch<'_>,
        maximum_work: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<StoreWorksheetRevisionAdvance> {
        use StoreWorksheetRevisionStep as S;
        let before = effect.performed_work();
        let idle = |step| StoreWorksheetRevisionAdvance { step, progress: Default::default() };
        let result = (|| {
            let available = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
            let budget = maximum_work.min(available.saturating_sub(2));
            if budget == 0 {
                return Ok(idle(S::NeedWork(3)));
            }
            if !retained_clone_grant_admits(effect.grant(), Self::advance_demand(budget)?) {
                return Ok(idle(S::NeedGrant));
            }
            if !effect.performed(2)? {
                return Ok(idle(S::NeedWork(3)));
            }
            if self.snapshot != snapshot.reference_identity() || self.address != address.reference_identity() {
                return Err(ValueError::invariant("Store worksheet revision source changed"));
            }
            let root = location.root_for_revision(snapshot, address)?;
            if let Phase::Complete(accepted) = self.phase {
                return Ok(idle(S::Complete(accepted)));
            }
            let (work, status) = match self.advance_phase(snapshot.get(), address.get(), root, scratch, budget) {
                Ok(step) => step,
                Err(error) => {
                    let _ = effect.performed(budget as u64)?;
                    return Err(ValueError::invariant(error).with_retained_progress(Self::progress(Self::advance_demand(budget)?)));
                }
            };
            if work > budget || !effect.performed(work as u64)? {
                return Err(ValueError::invariant("Store worksheet revision exceeded Work"));
            }
            Ok(StoreWorksheetRevisionAdvance {
                step: status,
                progress: Self::progress(Self::advance_demand(work)?),
            })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ♻️ Returns the traversal cursor. Its caller still owns all supplied scratch.
    pub fn retire(
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if output.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            *output = None;
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }

    fn finish(&mut self, address: &XlsxWorksheetAddress) -> StoreWorksheetRevisionStep {
        let accepted = self.hash.matches_revision(&address.revision);
        self.phase = Phase::Complete(accepted);
        StoreWorksheetRevisionStep::Complete(accepted)
    }

    fn advance_phase(
        &mut self,
        snapshot: &XlsxSnapshot,
        address: &XlsxWorksheetAddress,
        root: &XmlNode,
        scratch: StoreWorksheetRevisionScratch<'_>,
        budget: usize,
    ) -> Result<(usize, StoreWorksheetRevisionStep), &'static str> {
        use StoreWorksheetRevisionStep as S;
        let path = [self.sheet_data];
        let need_work = |work: usize| S::NeedWork(work.saturating_add(2));
        match self.phase {
            Phase::Address => {
                let (work, status) = self.revision.advance(&mut self.hash, root, &path, scratch.frames, budget)?;
                Ok((work, match status {
                    RevisionTreeStatus::Complete => { self.phase = Phase::SharedIndex; S::Progress }
                    RevisionTreeStatus::Progress => S::Progress,
                    RevisionTreeStatus::NeedFrames(count) => S::NeedFrames(count),
                    RevisionTreeStatus::NeedBudget(work) => need_work(work),
                }))
            }
            Phase::SharedIndex => {
                let XmlNode::Element { children, .. } = root else { return Err("worksheet revision root is not an element") };
                let node = children.get(self.sheet_data).ok_or("worksheet revision sheetData missing")?;
                let mut ancestors = [Some(root), Some(node)];
                let view = MaterializedRevisionView::new(root);
                let (work, status) = self.shared_index.advance_in(&view, &path, &mut ancestors, budget)?;
                Ok((work, match status {
                    RevisionSharedStringIndexStatus::Progress => S::Progress,
                    RevisionSharedStringIndexStatus::Complete(None) => self.finish(address),
                    RevisionSharedStringIndexStatus::Complete(Some(index)) => { self.phase = Phase::Workbook(index); S::Progress }
                    RevisionSharedStringIndexStatus::NeedAncestors(_) => return Err("worksheet revision ancestry extent changed"),
                }))
            }
            Phase::Workbook(index) => {
                let (work, status) = self.workbook.advance_workbook_path(snapshot, scratch.workbook_path, budget)?;
                Ok((work, match status {
                    WorksheetIdentityStatus::Progress => S::Progress,
                    WorksheetIdentityStatus::NeedBudget(work) => need_work(work),
                    WorksheetIdentityStatus::NeedWorkbookBytes(count) => S::NeedWorkbookPath(count),
                    WorksheetIdentityStatus::Complete => { self.phase = Phase::SharedString(index); S::Progress }
                    _ => return Err("worksheet revision workbook path demand changed"),
                }))
            }
            Phase::SharedString(index) => {
                let path = self.workbook.workbook_path(scratch.workbook_path).ok_or("worksheet revision workbook path missing")?;
                let storage = RevisionSharedStringEntryStorage { path: scratch.shared_string_path, frames: scratch.frames };
                let (work, status) = self.shared_string.advance(snapshot, path, index, &mut self.hash, storage, budget)?;
                Ok((work, match status {
                    RevisionSharedStringEntryStatus::Progress => S::Progress,
                    RevisionSharedStringEntryStatus::NeedBudget(work) => need_work(work),
                    RevisionSharedStringEntryStatus::NeedFrames(count) => S::NeedFrames(count),
                    RevisionSharedStringEntryStatus::NeedPathBytes(count) => S::NeedSharedStringPath(count),
                    RevisionSharedStringEntryStatus::Complete => self.finish(address),
                }))
            }
            Phase::Complete(accepted) => Ok((0, S::Complete(accepted))),
        }
    }
}
