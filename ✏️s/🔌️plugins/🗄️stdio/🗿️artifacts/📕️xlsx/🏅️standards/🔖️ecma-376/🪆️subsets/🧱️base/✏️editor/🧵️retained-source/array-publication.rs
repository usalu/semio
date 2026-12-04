//! 📬️ Ordered array-creation mutation pages for one local Store gesture.
use crate::{effect::run_work, OriginalWorksheetRead};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_os_kernel::os_store::{
    one_item::{ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS, ArtifactStoreOneItemFootprint},
    one_item_publication::ArtifactMutationPages,
    snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands},
};
use semio_plugin::{Emit, retained_command::__job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use std::mem::size_of;

type Pages = ArtifactMutationPages<XlsxMutation>;
const RECEIPT_BYTES: usize = size_of::<Option<RetainedCloneProgress>>();

struct Issuer {
    source: OriginalSourceBinding,
    lease: (usize, u16, u64),
    root: usize,
    limit: usize,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum MutationPhase {
    #[default]
    Creation,
    ArrayCaches,
    ScalarCaches,
    Calculation,
    Sealed,
}

#[derive(Default)]
pub struct ArrayMutationPublication {
    issuer: Option<Issuer>,
    pages: Option<Pages>,
    rows: usize,
    phase: MutationPhase,
    unsettled: Option<RetainedCloneProgress>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl ArrayMutationPublication {
    /// 📏 Quotes an empty directory with the producer's bounded mutation capacity.
    pub fn birth_demand(limit: usize) -> Result<RetirementDemand, ValueError> {
        if limit == 0 || limit > ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS {
            return Err(ValueError::invariant("array mutation capacity exceeds the Store row ceiling"));
        }
        let mut demand = Pages::directory_demand(limit);
        demand.copy_bytes = size_of::<Pages>() + size_of::<Option<Pages>>() + size_of::<Option<Issuer>>() + 2 * RECEIPT_BYTES;
        Ok(demand)
    }

    /// 🌱 Creates the directory under the same issuer used to prepare the worksheet.
    pub fn begin(&mut self, read: &OriginalWorksheetRead, limit: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.require_settled()?;
        if self.issuer.is_some() || !self.terminal_is_empty() {
            return Err(ValueError::invariant("array mutation pages were already admitted").into());
        }
        let (original, _, _) = read.scratch_issuer(cx)?;
        let lease = original.lease_identity().ok_or_else(missing_read)?;
        let source = OriginalSourceBinding::borrow(cx);
        let root = std::ptr::from_ref(original.get()) as usize;
        let demand = Self::birth_demand(limit)?;
        let complete = run_work(cx, demand, |effect| {
            let result = (|| {
                if !begin_allocation(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let mut progress = publication_progress(demand);
                self.issuer = Some(Issuer { source, lease, root, limit });
                self.unsettled = Some(progress);
                let pages = Pages::new(limit).map_err(|error| error.with_retained_progress(progress))?;
                progress.retained_capacity_bytes = pages.directory_bytes();
                *effect.actual() = Some(progress.retained_capacity_bytes);
                self.pages = Some(pages);
                self.unsettled = Some(progress);
                check_allocation(progress, demand.capacity_bytes, effect.grant().maximum_capacity_bytes)
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.unsettled = None;
        Ok(complete)
    }

    /// 📐 Quotes the next page or the original mutation transfer into its prepaid slot.
    pub fn append_demand(&self) -> Result<RetirementDemand, ValueError> {
        self.require_settled()?;
        if self.phase == MutationPhase::Sealed {
            return Err(ValueError::invariant("sealed array publication cannot append mutations"));
        }
        let pages = self.pages.as_ref().ok_or_else(missing_pages)?;
        if let Some(mut page) = pages.next_page_demand() {
            page.copy_bytes += 2 * RECEIPT_BYTES;
            return Ok(page);
        }
        Ok(RetirementDemand {
            copy_bytes: size_of::<XlsxMutation>() + size_of::<Option<XlsxMutation>>() + 2 * size_of::<usize>() + size_of::<MutationPhase>() + 2 * RECEIPT_BYTES,
            depth: 1, ..Default::default()
        })
    }

    /// ➕️ Admits one storage page or moves one original mutation in authored order.
    pub fn append(
        &mut self, read: &OriginalWorksheetRead, mutation: &mut Option<XlsxMutation>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.require_settled()?;
        let limit = self.check_source(read, cx)?.limit;
        let pages = self.pages.as_ref().ok_or_else(missing_pages)?;
        let item = mutation.as_ref().ok_or_else(|| ValueError::invariant("array publication requires an original mutation"))?;
        let phase = self.phase.after(item)
            .filter(|_| pages.len() < limit)
            .ok_or_else(|| ValueError::invariant("array publication mutation exceeds its limit or has the wrong order"))?;
        let footprint = ArtifactStoreOneItemFootprint::for_leaf::<XlsxSnapshot, XlsxMutation>(item, 0);
        let rows = self.rows.checked_add(footprint.work_items)
            .filter(|&rows| rows <= ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS)
            .ok_or_else(|| ValueError::invariant("array publication exceeds its Store row ceiling"))?;
        let demand = self.append_demand()?;
        let pages = self.pages.as_mut().expect("checked original mutation pages");
        run_work(cx, demand, |effect| {
            let result = (|| {
                if demand.capacity_bytes != 0 {
                    if !begin_allocation(effect)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    let mut progress = publication_progress(demand);
                    self.unsettled = Some(progress);
                    progress.retained_capacity_bytes = pages.admit_page(effect.grant())
                        .map_err(|error| error.with_retained_progress(progress))?.retained_capacity_bytes;
                    *effect.actual() = Some(progress.retained_capacity_bytes);
                    self.unsettled = Some(progress);
                    return check_allocation(progress, demand.capacity_bytes, effect.grant().maximum_capacity_bytes);
                }
                if effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                let progress = publication_progress(demand);
                self.unsettled = Some(progress);
                let original = mutation.take().expect("checked original mutation");
                if let Err(original) = pages.push(original) {
                    *mutation = Some(original);
                    return Err(ValueError::invariant("array page refused the prepaid original mutation").with_retained_progress(progress));
                }
                self.rows = rows;
                self.phase = phase;
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.unsettled = None;
        Ok(mutation.is_none())
    }

    pub fn declared_rows(&self) -> usize { self.rows }

    /// 🔢 Reports the capacity admitted for the original Store gesture.
    pub fn mutation_limit(&self) -> Option<usize> { self.issuer.as_ref().map(|issuer| issuer.limit) }

    /// ✅ Reports when the producer closed its exact authored sequence.
    pub fn is_complete(&self) -> bool {
        self.unsettled.is_none() && self.phase == MutationPhase::Sealed && self.pages.is_some()
    }

    /// 🧾 Quotes the end-of-sequence witness on the paid original turn.
    pub fn seal_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<MutationPhase>() + 2 * RECEIPT_BYTES, depth: 1, ..Default::default() }
    }

    /// 🔏 Closes the staged sequence after the producer confirms its completed mutation count.
    pub fn seal(&mut self, read: &OriginalWorksheetRead, count: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.require_settled()?;
        self.check_source(read, cx)?;
        let pages = self.pages.as_ref().ok_or_else(missing_pages)?;
        if count == 0 || count != pages.len() {
            return Err(ValueError::invariant("array publication count differs from the original staged sequence").into());
        }
        if self.is_complete() { return Ok(true); }
        let demand = Self::seal_demand();
        let complete = run_work(cx, demand, |effect| {
            let result = effect.performed(1).map(|admitted| {
                if !admitted { return RetainedCloneStep::Progress(Default::default()); }
                let progress = publication_progress(demand);
                self.unsettled = Some(progress);
                self.phase = MutationPhase::Sealed;
                RetainedCloneStep::Complete(progress)
            });
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.unsettled = None;
        Ok(complete)
    }

    /// 📏 Quotes transfer of already assembled pages to the registered document emission.
    pub fn finish_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<Pages>>() + size_of::<Emit<XlsxMutation>>() + size_of::<Option<Emit<XlsxMutation>>>() + 2 * RECEIPT_BYTES,
            depth: 1, ..Default::default()
        }
    }

    /// 📤 Hands the actual ordered mutations to one Store gesture, whose preflight still owns admission.
    pub fn finish(
        &mut self, read: &OriginalWorksheetRead, output: &mut Option<Emit<XlsxMutation>>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.require_settled()?;
        self.check_source(read, cx)?;
        if output.is_some() || !self.is_complete() {
            return Err(ValueError::invariant("array publication requires the complete original mutation sequence").into());
        }
        let demand = Self::finish_demand();
        let complete = run_work(cx, demand, |effect| {
            let result = effect.performed(1).map(|admitted| {
                if !admitted { return RetainedCloneStep::Progress(Default::default()); }
                let progress = publication_progress(demand);
                self.unsettled = Some(progress);
                RetainedCloneStep::Complete(progress)
            });
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.unsettled = None;
        if complete {
            *output = Some(Emit { artifact_mutation_pages: self.pages.take(), ..Default::default() });
        }
        Ok(complete)
    }

    /// 📉 Quotes one Store-owned retirement step for abandoned mutations or their page backing.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.unsettled.is_some() {
            return Ok(RetirementDemand { copy_bytes: RECEIPT_BYTES, depth: 1, ..Default::default() });
        }
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, copy); }
        artifact_retirement_owned_birth_demands(&self.pages)
    }

    /// ♻️ Returns the untransferred mutation sequence while the original Store issuer remains live.
    pub fn close_step(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if !cx.original_retirement_active() {
            return Err(ValueError::invariant("array mutation pages need original retirement").into());
        }
        self.check_source(read, cx)?;
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(copy)?;
        if self.unsettled.is_some() {
            let step = close_original_source_effect_step(cx, demand, |effect| {
                let result = effect.performed(1).map(|admitted| {
                    RetainedCloneStep::Progress(if admitted { publication_progress(demand) } else { Default::default() })
                });
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
            if matches!(&step, InteractiveJobCloseStep::Pending { progress } | InteractiveJobCloseStep::Complete { progress } if progress.copied_items != 0) {
                self.unsettled = None;
            }
            return Ok(step);
        }
        close_original_source_effect_step(cx, demand, |effect| {
            if self.retirement.is_some() {
                return artifact_retirement_box_close_step(&mut self.retirement, copy, effect);
            }
            let turn = artifact_retirement_admit_owned(&mut self.pages, &mut self.retirement, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }

    pub fn terminal_is_empty(&self) -> bool { self.unsettled.is_none() && self.pages.is_none() && self.retirement.is_none() }

    fn require_settled(&self) -> Result<(), ValueError> {
        if self.unsettled.is_some() { return Err(ValueError::invariant("array mutation publication requires retirement after refused work")); }
        Ok(())
    }

    fn check_source(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<&Issuer, ValueError> {
        let issuer = self.issuer.as_ref().ok_or_else(missing_read)?;
        let (original, _, _) = read.scratch_issuer(cx)?;
        if !issuer.source.matches(cx) || Some(issuer.lease) != original.lease_identity()
            || issuer.root != std::ptr::from_ref(original.get()) as usize
        {
            return Err(ValueError::invariant("array publication original issuer changed"));
        }
        Ok(issuer)
    }
}

impl Drop for ArrayMutationPublication {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "array mutation pages require original retirement");
    }
}

impl MutationPhase {
    fn after(self, mutation: &XlsxMutation) -> Option<Self> {
        match (self, mutation) {
            (Self::Creation, XlsxMutation::CreateArrayFormula(_)) => Some(Self::ArrayCaches),
            (Self::ArrayCaches, XlsxMutation::UpdateArrayFormula(value))
                if value.formula.is_none() && value.restore.is_none() => Some(Self::ArrayCaches),
            (Self::ArrayCaches | Self::ScalarCaches, XlsxMutation::SetCell(value))
                if value.node.is_none() && matches!(value.value, XlsxCellValue::Formula { .. }) => Some(Self::ScalarCaches),
            (Self::ArrayCaches | Self::ScalarCaches, XlsxMutation::SetCalculationProperties(_)) => Some(Self::Calculation),
            _ => None,
        }
    }
}

fn publication_progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn begin_allocation(effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
    if effect.actual().is_some() { return Err(ValueError::invariant("array mutation allocation marker is occupied")); }
    if effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(false); }
    *effect.actual() = Some(0);
    Ok(true)
}

fn check_allocation(progress: RetainedCloneProgress, required: usize, granted: usize) -> Result<RetainedCloneStep, ValueError> {
    if progress.retained_capacity_bytes < required || progress.retained_capacity_bytes > granted {
        return Err(ValueError::invariant("array mutation page allocation differed from its grant").with_retained_progress(progress));
    }
    Ok(RetainedCloneStep::Complete(progress))
}

fn missing_read() -> ValueError { ValueError::invariant("array publication requires its original Store lease") }

fn missing_pages() -> ValueError { ValueError::invariant("array mutation pages are absent") }
