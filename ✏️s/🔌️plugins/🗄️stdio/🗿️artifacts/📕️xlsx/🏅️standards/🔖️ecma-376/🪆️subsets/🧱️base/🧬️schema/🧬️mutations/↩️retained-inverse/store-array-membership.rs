//! 🧮 Bounded, source-bound membership of one original cell in an array formula.

use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus, OverlapStorage}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::rectangle_overlap::growth::OverlapGrowth};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🚦 Reports the current scan, its next budget, or the exact membership result.
pub enum StoreCellArrayStep {
    Progress(RetainedCloneProgress),
    NeedWork(RetainedCloneProgress, usize),
    Member(RetainedCloneProgress, bool),
}

/// 🏷 Tracks one authenticated worksheet coordinate and its paid overlap scratch.
pub struct StoreCellArrayMembership {
    snapshot: Identity,
    address: Identity,
    path: [usize; 3],
    scanner: ArrayCreationVacancyCursor,
    request: Option<OverlapStorage>,
    growth: Option<OverlapGrowth>,
    member: Option<bool>,
    closing: bool,
    closed: bool,
}

impl StoreCellArrayMembership {
    /// 📏 Quotes fixed source binding or a completely drained owner return.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Selects the already authenticated cell coordinate without constructing worksheet state.
    pub fn receive(
        target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let position = target.position_in(snapshot, address).ok_or_else(fault)?;
        let demand = Self::custody_demand();
        if !granted(effect, demand, 4)? || !effect.performed(4)? { return Ok(pending()); }
        *output = Some(Self {
            snapshot: snapshot.reference_identity(), address: address.reference_identity(), path: position.path,
            scanner: ArrayCreationVacancyCursor::new((position.row, position.col, position.row, position.col)),
            request: None, growth: None, member: None, closing: false, closed: false,
        });
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📐 Quotes the selected scan or real overlap backing transition.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        if self.member.is_some() { return Ok((Default::default(), 0)); }
        if let Some(growth) = self.growth.as_ref() {
            let demand = self.scanner.growth_demand(growth)?;
            let copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<OverlapGrowth>>()).ok_or_else(fault)?;
            return Ok((RetirementDemand { copy_bytes, ..demand }, 2));
        }
        if self.request.is_some() { return Ok((fixed(size_of::<Option<OverlapGrowth>>() + size_of::<Option<OverlapStorage>>()), 1)); }
        let projection = StoreCellSource::root_demand();
        let copy = size_of::<Self>().checked_add(projection.copy_bytes)
            .and_then(|bytes| bytes.checked_add(maximum.checked_mul(512)?)).ok_or_else(fault)?;
        let work = StoreCellSource::root_work()?.checked_add(u64::try_from(maximum).map_err(|_| fault())?).and_then(|units| units.checked_add(4)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes: copy, depth: projection.depth.max(1), ..Default::default() }, work))
    }

    /// ⏭ Advances the actual worksheet array scanner or its selected funded replacement.
    pub fn advance(
        &mut self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<StoreCellArrayStep> {
        let start = effect.performed_work();
        let result = (|| {
            if !self.matches(target, snapshot, address) || self.closing { return Err(fault()); }
            if let Some(member) = self.member { return Ok(StoreCellArrayStep::Member(Default::default(), member)); }
            let (demand, total) = self.next_demand(maximum)?;
            if !granted(effect, demand, total)? { return Ok(StoreCellArrayStep::Progress(Default::default())); }
            if let Some(growth) = self.growth.as_mut() {
                let step = self.scanner.advance_growth(growth, effect).result?;
                let mut receipt = step.progress();
                if growth.is_complete() {
                    if !effect.performed(1)? { return Err(fault().with_retained_progress(receipt)); }
                    self.growth = None;
                    receipt.copied_bytes += size_of::<Option<OverlapGrowth>>();
                }
                return Ok(StoreCellArrayStep::Progress(receipt));
            }
            if let Some(request) = self.request {
                if !effect.performed(1)? { return Err(fault()); }
                self.growth = Some(self.scanner.select_growth(request)?);
                self.request = None;
                return Ok(StoreCellArrayStep::Progress(progress(demand)));
            }
            if maximum == 0 { return Ok(StoreCellArrayStep::NeedWork(Default::default(), 1)); }
            let root_work = StoreCellSource::root_work()?;
            if !effect.performed(root_work + 4)? { return Err(fault()); }
            let issued = target.project_root(snapshot, address, effect.grant(), root_work);
            if issued.work != u128::from(root_work) { return Err(issued.result.err().unwrap_or_else(fault)); }
            let (root, _) = issued.result?.ok_or_else(fault)?;
            let (used, status) = self.scanner.advance_membership(root.get(), maximum).map_err(|error| {
                let _ = effect.performed(maximum as u64);
                ValueError::invariant(error).with_retained_progress(progress(demand))
            })?;
            if used > maximum || !effect.performed(used as u64)? { return Err(fault().with_retained_progress(progress(demand))); }
            let receipt = progress(fixed(size_of::<Self>() + StoreCellSource::root_demand().copy_bytes + used * 512));
            Ok(match status {
                ArrayGroupStatus::NeedStorage(request) => { self.request = Some(request); StoreCellArrayStep::Progress(receipt) }
                ArrayGroupStatus::NeedBudget(work) => StoreCellArrayStep::NeedWork(receipt, work),
                ArrayGroupStatus::Progress => StoreCellArrayStep::Progress(receipt),
                ArrayGroupStatus::Complete => {
                    let member = self.scanner.membership().ok_or_else(fault)?;
                    self.member = Some(member);
                    StoreCellArrayStep::Member(receipt, member)
                }
            })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🛑 Seals the scan so cancellation can return pending growth and original scratch.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = Self::custody_demand();
        if self.closing { return Err(fault()); }
        if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        self.closing = true;
        self.request = None;
        self.scanner.begin_retirement();
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📏 Quotes the next pending growth, retained backing release or final close.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(fault()); }
        if self.closed { return Ok(Default::default()); }
        if let Some(growth) = self.growth.as_ref() {
            return if growth.terminal_is_empty() { Ok(fixed(size_of::<Option<OverlapGrowth>>())) } else { growth.close_demand() };
        }
        let release_bytes = self.scanner.next_release_bytes();
        Ok(if release_bytes == 0 { Self::custody_demand() } else { RetirementDemand { release_bytes, ..fixed(self.scanner.next_release_copy_bytes()) } })
    }

    /// ♻ Returns one paid scratch owner without dereferencing any original worksheet source.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand()?;
        if self.closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !granted(effect, demand, 1)? { return Ok(pending()); }
        if let Some(growth) = self.growth.as_mut() {
            if !growth.terminal_is_empty() { return Ok(RetainedCloneStep::Progress(growth.close_step(effect).result?.progress())); }
            if !effect.performed(1)? { return Err(fault()); }
            self.growth = None;
            return Ok(RetainedCloneStep::Progress(progress(demand)));
        }
        if !effect.performed(1)? { return Err(fault()); }
        if demand.release_bytes != 0 {
            let released_bytes = self.scanner.release_storage(demand.release_bytes);
            if released_bytes != demand.release_bytes { return Err(fault()); }
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { released_bytes, ..progress(demand) }));
        }
        self.scanner.take_retirement_diagnostic();
        if !self.scanner.retirement_ready() { return Err(fault()); }
        self.closed = true;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📤 Returns the fixed proof after all paid scratch is empty.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !owner.closed { return Err(fault()); }
        let demand = Self::custody_demand();
        if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// ✅ Authorizes only the same proved cell outside every scanned array range.
    pub fn authorizes_edit(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> bool {
        !self.closing && self.member == Some(false) && self.matches(target, snapshot, address)
    }

    /// ✅ Reports completed paid scratch return.
    pub fn terminal_is_empty(&self) -> bool { self.closed }

    fn matches(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxCellAddress>) -> bool {
        self.snapshot == snapshot.reference_identity() && self.address == address.reference_identity()
            && target.position_in(snapshot, address).is_some_and(|position| position.path == self.path)
    }
}

impl Drop for StoreCellArrayMembership {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.closed, "array membership requires paid scratch return"); }
}

fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("Store array membership changed its source, scratch or work") }
