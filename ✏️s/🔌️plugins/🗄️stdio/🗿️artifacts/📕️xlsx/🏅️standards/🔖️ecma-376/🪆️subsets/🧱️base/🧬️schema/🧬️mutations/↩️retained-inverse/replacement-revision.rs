//! 🔁 Post-edit revision custody for a whole-cell replacement.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{
    MaterializedRevisionView, RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus, WorksheetCellReplacementView, XmlNode, XmlRevisionView,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{RevisionSharedStringEntryCursor, RevisionSharedStringEntryStatus, RevisionSharedStringEntryStorage, RevisionSharedStringIndexCursor, RevisionSharedStringIndexStatus, worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus}};
use std::mem::size_of;

type Source = (u64, usize, usize, usize);

/// 🪢 The verified worksheet, former cell and exact authored replacement at the same coordinate.
#[derive(Clone, Copy)]
pub struct ReplacementCellSources<'worksheet, 'before, 'after> {
    pub worksheet: RetainedCloneRef<'worksheet, XmlNode>,
    pub before: RetainedCloneRef<'before, XmlNode>,
    pub after: RetainedCloneRef<'after, XmlNode>,
    pub path: [usize; 3],
}

impl ReplacementCellSources<'_, '_, '_> {
    fn view(&self) -> Result<WorksheetCellReplacementView<'_, MaterializedRevisionView<'_>>, ValueError> {
        WorksheetCellReplacementView::new(MaterializedRevisionView::new(self.worksheet.get()), self.path, self.before.get(), self.after.get()).map_err(ValueError::invariant)
    }

    fn sources(&self) -> [Source; 3] {
        [self.worksheet.reference_identity(), self.before.reference_identity(), self.after.reference_identity()]
    }
}

/// 🚦 The paid traversal's next requirement, including a request for caller-owned deeper scratch.
pub enum ReplacementRevisionStep {
    Progress(RetainedCloneProgress),
    NeedFrames(RetainedCloneProgress, usize),
    NeedBudget(RetainedCloneProgress, usize),
    NeedWorkbookPath(RetainedCloneProgress, usize),
    NeedSharedStringPath(RetainedCloneProgress, usize),
    Ready(RetainedCloneProgress),
}

/// 💾 Caller-owned buffers retain their initialized prefixes across paid growth.
pub struct ReplacementRevisionScratch<'a> {
    pub frames: &'a mut [RevisionTreeFrame],
    pub workbook_path: &'a mut [u8],
    pub shared_string_path: &'a mut [u8],
}

#[derive(Clone, Copy)]
enum Phase { Address, SharedIndex, Workbook(usize), SharedString(usize), Ready }

/// 🧮 Hashes a whole-cell replacement under the exact original worksheet and admitted diff.
pub struct ReplacementCellRevision {
    snapshot: Source,
    sources: [Source; 3],
    path: [usize; 3],
    issuer: OriginalSourceTurnIssuerIdentity,
    cursor: RevisionAddressCursor,
    stream: RevisionHashStream,
    phase: Phase,
    shared_index: RevisionSharedStringIndexCursor,
    workbook: WorksheetIdentityCursor,
    shared_string: RevisionSharedStringEntryCursor,
}

impl ReplacementCellRevision {
    /// 📏 Quotes fixed receipt or retirement of the allocation-free revision cursor.
    pub fn custody_quote() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Binds exact issued sources before beginning traversal. The canonical hash begins from its fixed initial state.
    pub fn receive(
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementCellSources<'_, '_, '_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect, |effect| {
            if output.is_some() { return Err(fault()); }
            let copy = Self::custody_quote();
            let issuer = effect.work_source_turn().ok_or_else(fault)?.issuer();
            if !admits(effect, copy, 8)? || !effect.performed(8)? { return Ok(None); }
            sources.view().map_err(|error| error.with_retained_progress(progress(copy)))?;
            *output = Some(Self { snapshot: snapshot.reference_identity(), sources: sources.sources(), path: sources.path, issuer, cursor: Default::default(), stream: Default::default(), phase: Phase::Address, shared_index: Default::default(), workbook: Default::default(), shared_string: Default::default() });
            Ok(Some(progress(copy)))
        })
    }

    /// ⛽ Quotes a bounded turn including immutable source checks and construction of the borrowed view.
    pub fn advance_quote(work: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if work == 0 { return Err(fault()); }
        let copy = size_of::<Self>().checked_add(work.checked_mul(size_of::<RevisionTreeFrame>().max(1)).ok_or_else(fault)?).ok_or_else(fault)?;
        let work = u64::try_from(work).ok().and_then(|work| work.checked_add(8)).ok_or_else(fault)?;
        Ok((fixed(copy), work))
    }

    /// ⏭ Advances the canonical revision or requests caller-owned scratch without dropping original state.
    pub fn advance(
        &mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementCellSources<'_, '_, '_>, scratch: ReplacementRevisionScratch<'_>, work: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<ReplacementRevisionStep> {
        run(effect, |effect| {
            let (copy, units) = Self::advance_quote(work)?;
            if !admits(effect, copy, units)? { return Ok(ReplacementRevisionStep::Progress(Default::default())); }
            if !effect.performed(8)? { return Err(fault()); }
            self.check(sources, effect)?;
            if self.snapshot != snapshot.reference_identity() { return Err(fault()); }
            if matches!(self.phase, Phase::Ready) { return Ok(ReplacementRevisionStep::Ready(progress(fixed(size_of::<Phase>())))); }
            let view = sources.view()?;
            let advance = (|| -> Result<(usize, ReplacementRevisionStep), &'static str> {
                let empty = RetainedCloneProgress::default();
                Ok(match self.phase {
                    Phase::Address => {
                        let (used, status) = self.cursor.advance_in(&mut self.stream, &view, &self.path, scratch.frames, work)?;
                        (used, match status {
                            RevisionTreeStatus::Progress => ReplacementRevisionStep::Progress(empty),
                            RevisionTreeStatus::NeedFrames(n) => ReplacementRevisionStep::NeedFrames(empty, n),
                            RevisionTreeStatus::NeedBudget(n) => ReplacementRevisionStep::NeedBudget(empty, n),
                            RevisionTreeStatus::Complete => { self.phase = Phase::SharedIndex; ReplacementRevisionStep::Progress(empty) },
                        })
                    }
                    Phase::SharedIndex => {
                        let root = view.root();
                        let a = view.child(root, self.path[0]).ok_or("replacement sheetData missing")?;
                        let b = view.child(a, self.path[1]).ok_or("replacement row missing")?;
                        let c = view.child(b, self.path[2]).ok_or("replacement cell missing")?;
                        let mut ancestors = [Some(root), Some(a), Some(b), Some(c)];
                        let (used, status) = self.shared_index.advance_in(&view, &self.path, &mut ancestors, work)?;
                        (used, match status {
                            RevisionSharedStringIndexStatus::Progress => ReplacementRevisionStep::Progress(empty),
                            RevisionSharedStringIndexStatus::NeedAncestors(_) => return Err("replacement ancestry changed"),
                            RevisionSharedStringIndexStatus::Complete(None) => { self.phase = Phase::Ready; ReplacementRevisionStep::Ready(empty) },
                            RevisionSharedStringIndexStatus::Complete(Some(index)) => { self.phase = Phase::Workbook(index); ReplacementRevisionStep::Progress(empty) },
                        })
                    }
                    Phase::Workbook(index) => {
                        let (used, status) = self.workbook.advance_workbook_path(snapshot.get(), scratch.workbook_path, work)?;
                        (used, match status {
                            WorksheetIdentityStatus::Progress => ReplacementRevisionStep::Progress(empty),
                            WorksheetIdentityStatus::NeedBudget(n) => ReplacementRevisionStep::NeedBudget(empty, n),
                            WorksheetIdentityStatus::NeedWorkbookBytes(n) => ReplacementRevisionStep::NeedWorkbookPath(empty, n),
                            WorksheetIdentityStatus::Complete => { self.phase = Phase::SharedString(index); ReplacementRevisionStep::Progress(empty) },
                            _ => return Err("replacement workbook path demand changed"),
                        })
                    }
                    Phase::SharedString(index) => {
                        let path = self.workbook.workbook_path(scratch.workbook_path).ok_or("replacement workbook path missing")?;
                        let storage = RevisionSharedStringEntryStorage { path: scratch.shared_string_path, frames: scratch.frames };
                        let (used, status) = self.shared_string.advance(snapshot.get(), path, index, &mut self.stream, storage, work)?;
                        (used, match status {
                            RevisionSharedStringEntryStatus::Progress => ReplacementRevisionStep::Progress(empty),
                            RevisionSharedStringEntryStatus::NeedBudget(n) => ReplacementRevisionStep::NeedBudget(empty, n),
                            RevisionSharedStringEntryStatus::NeedFrames(n) => ReplacementRevisionStep::NeedFrames(empty, n),
                            RevisionSharedStringEntryStatus::NeedPathBytes(n) => ReplacementRevisionStep::NeedSharedStringPath(empty, n),
                            RevisionSharedStringEntryStatus::Complete => { self.phase = Phase::Ready; ReplacementRevisionStep::Ready(empty) },
                        })
                    }
                    Phase::Ready => (0, ReplacementRevisionStep::Ready(empty)),
                })
            })().map_err(|error| { let _ = effect.performed(work as u64); ValueError::invariant(error).with_retained_progress(progress(copy)) })?;
            let (used, step) = advance;
            if used > work || !effect.performed(used as u64)? { return Err(fault().with_retained_progress(progress(copy))); }
            let recorded = progress(if used == 0 { fixed(size_of::<Self>()) } else { Self::advance_quote(used)?.0 });
            Ok(match step {
                ReplacementRevisionStep::Progress(_) => ReplacementRevisionStep::Progress(recorded),
                ReplacementRevisionStep::NeedFrames(_, n) => ReplacementRevisionStep::NeedFrames(recorded, n),
                ReplacementRevisionStep::NeedBudget(_, n) => ReplacementRevisionStep::NeedBudget(recorded, n),
                ReplacementRevisionStep::NeedWorkbookPath(_, n) => ReplacementRevisionStep::NeedWorkbookPath(recorded, n),
                ReplacementRevisionStep::NeedSharedStringPath(_, n) => ReplacementRevisionStep::NeedSharedStringPath(recorded, n),
                ReplacementRevisionStep::Ready(_) => ReplacementRevisionStep::Ready(recorded),
            })
        })
    }

    /// 🔑 Quotes the exact fixed-size completed token.
    pub fn token_quote() -> RetirementDemand { fixed(size_of::<u64>()) }

    /// 🔐 Reads the post-replacement token from the same three authenticated sources.
    pub fn token(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementCellSources<'_, '_, '_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(u64, RetainedCloneProgress)>> {
        run(effect, |effect| {
            let demand = Self::token_quote();
            if !admits(effect, demand, 4)? || !effect.performed(4)? { return Ok(None); }
            self.check(sources, effect)?;
            if self.snapshot != snapshot.reference_identity() { return Err(fault()); }
            if !matches!(self.phase, Phase::Ready) { return Err(fault()); }
            Ok(Some((self.stream.hash_value(), progress(demand))))
        })
    }

    /// ♻ Returns the revision cursor under the original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect, |effect| {
            let Some(owner) = output.as_ref() else { return Ok(None); };
            let demand = Self::custody_quote();
            if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault()); }
            *output = None;
            Ok(Some(progress(demand)))
        })
    }

    fn check(&self, sources: ReplacementCellSources<'_, '_, '_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.sources != sources.sources() || self.path != sources.path || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        Ok(())
    }
}

fn run<T>(effect: &mut RetainedAllocationEffect<'_>, turn: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> {
    let before = effect.performed_work();
    let result = turn(effect);
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}
fn admits(effect: &RetainedAllocationEffect<'_>, copy: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), copy) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("whole-cell replacement revision changed its source or paid work") }
