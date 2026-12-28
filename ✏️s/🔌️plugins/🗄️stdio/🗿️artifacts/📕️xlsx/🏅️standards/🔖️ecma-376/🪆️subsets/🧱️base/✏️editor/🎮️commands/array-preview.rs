//! 🧮 Original Store-bound array preview admission.
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxWorksheetAuthority, recalculation::{ArrayAnchorPlacement, ArrayCreationPreview}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::{OverlapStorage, growth::OverlapGrowth};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::ArrayGroupStatus;
use std::{mem::size_of, sync::Arc};

/// 📏 Quotes the owner headers and resident preview installed by the original turn.
pub fn array_preview_birth_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<XlsxWorksheetAuthority>>() + size_of::<Option<String>>() + size_of::<Option<ArrayCreationPreview>>() + 2 * size_of::<Arc<XlsxSnapshot>>(), depth: 1, ..Default::default() }
}

/// 🌱 Binds the original formula and worksheet authority to their exact issued workbook.
pub fn receive_array_preview(
    read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>,
    worksheet: &mut Option<XlsxWorksheetAuthority>, bounds: (u32, u32, u32, u32), formula: &mut Option<String>,
    output: &mut Option<ArrayCreationPreview>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if !read.matches_turn(cx) || !read.matches(generation, revision, owner) || output.is_some() {
        return Err(ValueError::invariant("array preview requires its current original Store read and an empty output").into());
    }
    let demand = array_preview_birth_demand();
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let preview = ArrayCreationPreview::take_from_worksheet(owner, worksheet, bounds, formula).map_err(ValueError::invariant)?;
        *output = Some(preview);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(output.is_some())
}

pub use semio_s_artifact_stdio_xlsx_base_numeric::lexer;
#[path = "array-formula-loan.rs"]
pub mod formula_loan;
pub use semio_s_artifact_stdio_xlsx_base_numeric::parser;
pub use semio_s_artifact_stdio_xlsx_base_numeric::range_expression;
#[path = "numeric-parser-owner.rs"]
pub mod parser_owner;
#[path = "numeric-parser-storage.rs"]
pub mod parser_storage;
#[path = "numeric-program-ingress.rs"]
pub mod program_ingress;
#[path = "numeric-evaluator.rs"]
pub mod numeric_evaluator;
#[path = "numeric-reference.rs"]
pub mod numeric_reference;
#[path = "range-expression-work.rs"]
pub mod range_expression_work;

static NUMERIC_PREVIEW_ADMISSIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
/// 🪪 Names a paid numeric preview admission without granting source authority.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NumericPreviewIdentity(u64);
fn next_numeric_preview_identity(counter:&std::sync::atomic::AtomicU64)->Option<NumericPreviewIdentity>{counter.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|id|id.checked_add(1)).ok().map(NumericPreviewIdentity)}

#[cfg(test)]
mod identity_tests {
    use super::*;
    #[test]
    fn numeric_preview_admissions_are_unique_and_never_wrap(){
        let counter=std::sync::atomic::AtomicU64::new(1);
        assert_ne!(next_numeric_preview_identity(&counter),next_numeric_preview_identity(&counter));
        let exhausted=std::sync::atomic::AtomicU64::new(u64::MAX);
        assert_eq!(next_numeric_preview_identity(&exhausted),None);
        assert_eq!(exhausted.load(std::sync::atomic::Ordering::Relaxed),u64::MAX);
    }
}

/// 📍 Fixed-size projection of a paid original anchor placement.
#[derive(Clone,Copy)]
pub struct DetachedAnchorPlacement {
    worksheet_identity:usize,
    sheet_data:usize,row:Option<usize>,child:usize,
    coordinates:semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates,
}
impl DetachedAnchorPlacement {
    /// 🧷 Returns the source address associated with the paid worksheet placement.
    pub fn worksheet_identity(&self) -> usize { self.worksheet_identity }
    pub fn sheet_data(&self)->usize{self.sheet_data}
    pub fn row(&self)->Option<usize>{self.row}
    pub fn child(&self)->usize{self.child}
    pub fn coordinates(&self)->semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates{self.coordinates}
}

/// 🔤 Owns one preview while reading its original expression incrementally.
pub struct NumericPreview {
    preview: Option<ArrayCreationPreview>,
    anchor_formula: Option<String>,
    anchor_site: Option<formula_loan::ArrayAssemblySite>,
    overlap_growth: Option<OverlapGrowth>,
    lexer: lexer::NumericLexer,
    binding: semio_plugin::retained_command::__job::OriginalSourceBinding,
    lease: (usize, u16, u64),
    identity: NumericPreviewIdentity,
    settled: bool,
    terminal: bool,
}
impl Drop for NumericPreview {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.preview.is_none() && self.anchor_formula.is_none() && self.overlap_growth.is_none(), "numeric preview requires paid owner return");
    }
}
impl NumericPreview {
    pub fn receive_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<ArrayCreationPreview>>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Transfers the exact preview into private numeric custody.
    pub fn receive(read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, preview: &mut Option<ArrayCreationPreview>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !read.matches_turn(cx) || !read.matches(generation, revision, owner) || preview.as_ref().is_none_or(|preview| !preview.matches_snapshot(owner) || preview.formula().is_none()) || output.is_some() {
            return Err(ValueError::invariant("numeric preview requires its original live preview and Store read").into());
        }
        let lease = read.lease().ok_or_else(|| ValueError::invariant("numeric preview requires its Store lease"))?;
        let binding = semio_plugin::retained_command::__job::OriginalSourceBinding::borrow(cx);
        let mut exhausted=false;
        let result = crate::array_input::paid_input_step(cx, Self::receive_demand(), 1, || {
            let Some(identity)=next_numeric_preview_identity(&NUMERIC_PREVIEW_ADMISSIONS) else{exhausted=true;return};
            *output = Some(Self { preview: preview.take(), anchor_formula: None, anchor_site: None, overlap_growth: None, lexer: Default::default(), binding, lease, identity, settled: false, terminal: false });
        });
        let completed=result?;
        if exhausted{return Err(ValueError::invariant("numeric preview admission identity exhausted").into())}
        if completed { output.as_mut().expect("published numeric preview").settled = true; }
        Ok(completed)
    }

    /// 🪪 Returns the move-stable paid identity on its exact original read.
    pub fn admission_identity(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<NumericPreviewIdentity,ValueError>{self.original_creation_preview(read,generation,revision,owner,cx)?;Ok(self.identity)}

    /// 🔐 Borrows the original creation preview while its formula is held by staged work.
    pub fn original_creation_preview<'a>(&'a self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<&'a ArrayCreationPreview,ValueError>{
        if !self.settled||!self.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(self.lease)||!read.matches(generation,revision,owner){return Err(ValueError::invariant("original creation preview source changed"))}
        self.preview.as_ref().filter(|preview|preview.matches_snapshot(owner)).ok_or_else(||ValueError::invariant("original creation preview absent"))
    }

    pub(crate) fn reference_preview<'a>(&'a self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<&'a ArrayCreationPreview,ValueError>{
        self.parser_source(read,generation,revision,owner,cx)?;
        self.preview.as_ref().ok_or_else(||ValueError::invariant("reference preview absent"))
    }

    pub(crate) fn reference_part(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<usize,ValueError>{self.parser_source(read,generation,revision,owner,cx)?;self.preview.as_ref().and_then(|preview|preview.worksheet_part(read.snapshot())).ok_or_else(||ValueError::invariant("reference worksheet source changed"))}

    /// 🧷 Identifies the immutable original direct-reference formula allocation.
    pub fn direct_formula_identity(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(usize,usize),ValueError>{self.parser_identity(read,generation,revision,owner,cx)}

    pub(crate) fn parser_startable(&self)->bool{!self.terminal&&self.lexer.is_initial()}
    pub(crate) fn parser_identity(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(usize,usize),ValueError>{
        let len=self.parser_source(read,generation,revision,owner,cx)?;
        let formula=self.preview.as_ref().and_then(ArrayCreationPreview::formula).ok_or_else(||ValueError::invariant("numeric preview formula absent"))?;
        Ok((formula.as_ptr() as usize,len))
    }

    pub(crate) fn parser_source(&self, read:&OriginalWorksheetRead, generation:u64, revision:[u8;32], owner:&Arc<XlsxSnapshot>, cx:&StepContext<'_>) -> Result<usize,ValueError> {
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease()!=Some(self.lease) || !read.matches(generation,revision,owner) { return Err(ValueError::invariant("numeric parser source changed")); }
        Ok(self.preview.as_ref().and_then(ArrayCreationPreview::formula).ok_or_else(||ValueError::invariant("numeric preview formula absent"))?.len())
    }

    /// 📐 Reports the original validated destination rectangle on its issued source.
    pub fn destination_bounds(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(u32,u32,u32,u32),ValueError>{
        self.reference_preview(read,generation,revision,owner,cx)?.inverse_source(read.snapshot()).map(|(_,bounds)|bounds).map_err(ValueError::invariant)
    }

    /// 🔐 Borrows the exact formula while its original worksheet source remains current.
    pub(crate) fn reference_formula<'a>(&'a self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> Result<&'a str, ValueError> {
        self.parser_source(read, generation, revision, owner, cx)?;
        self.preview.as_ref().and_then(ArrayCreationPreview::formula).ok_or_else(|| ValueError::invariant("numeric preview formula absent"))
    }

    pub fn step_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<lexer::NumericLexer>() + size_of::<Option<Result<lexer::LexerStatus, &'static str>>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// ⏭️ Reads one lexical unit from the privately owned original formula.
    pub fn step(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, output: &mut Option<Result<lexer::LexerStatus, &'static str>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || self.terminal || !self.binding.matches(cx) || read.lease() != Some(self.lease) || !read.matches_turn(cx) || !read.matches(generation, revision, owner) || output.is_some() {
            return Err(ValueError::invariant("numeric preview source or output changed").into());
        }
        let formula = self.preview.as_ref().and_then(ArrayCreationPreview::formula).ok_or_else(|| ValueError::invariant("numeric preview formula absent"))?;
        let result = crate::array_input::paid_input_step(cx, Self::step_demand(), 1, || {
            self.settled = false;
            let result = self.lexer.advance(formula, 1).map(|(_, status)| status);
            self.terminal = !matches!(result, Ok(lexer::LexerStatus::Progress | lexer::LexerStatus::Token(_)));
            *output = Some(result);
        });
        if matches!(result, Ok(true)) { self.settled = true; }
        result
    }

    /// 📏 Quotes cursor metadata, one scan result and bounded node/heap writes.
    pub fn scan_demand() -> RetirementDemand {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::ArrayOverlapSweep;
        use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::ArrayGroupStatus;
        RetirementDemand { copy_bytes: size_of::<ArrayCreationPreview>() + size_of::<Option<Result<ArrayGroupStatus, &'static str>>>() + size_of::<bool>() + ArrayOverlapSweep::transition_copy_bound(), depth: 1, ..Default::default() }
    }

    /// 🔎 Advances formula and vacancy validation by at most one original work unit.
    pub fn scan(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, output: &mut Option<Result<semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::ArrayGroupStatus, &'static str>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || output.is_some() || self.preview.is_none() || self.overlap_growth.is_some() {
            return Err(ValueError::invariant("array preview scan requires its original source and an empty outcome").into());
        }
        let result = crate::array_input::paid_input_step(cx, Self::scan_demand(), 1, || {
            self.settled = false;
            *output = Some(self.preview.as_mut().expect("checked preview").advance(1).map(|(_, status)| status));
        });
        if matches!(result, Ok(true)) { self.settled = true; }
        result
    }

    /// 📏 Quotes selecting or dropping the resident overlap-growth owner.
    pub fn overlap_growth_slot_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<OverlapGrowth>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 💾 Selects the preview's exact requested backing under the original Store issuer.
    pub fn select_overlap_growth(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, demand: OverlapStorage, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || self.overlap_growth.is_some() || self.anchor_formula.is_some() || self.preview.is_none() {
            return Err(ValueError::invariant("overlap growth requires the original preview source").into());
        }
        let quote = Self::overlap_growth_slot_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(quote) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let growth = self.preview.as_ref().expect("checked preview").select_overlap_growth(demand)?;
            self.settled = false;
            self.overlap_growth = Some(growth);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if self.overlap_growth.is_some() { self.settled = true; }
        Ok(self.overlap_growth.is_some())
    }

    /// 📏 Quotes the next replacement allocation, bounded item copy, swap or old release.
    pub fn overlap_growth_demand(&self) -> Result<RetirementDemand, ValueError> {
        let growth = self.overlap_growth.as_ref().ok_or_else(|| ValueError::invariant("overlap growth is absent"))?;
        if growth.is_complete() { return Ok(Self::overlap_growth_slot_demand()); }
        let mut demand = self.preview.as_ref().ok_or_else(|| ValueError::invariant("array preview is absent"))?.overlap_growth_demand(growth)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<bool>()).ok_or_else(|| ValueError::invariant("overlap growth quote overflow"))?;
        Ok(demand)
    }

    /// ⏭ Performs one paid original-source growth action or retires its empty owner.
    pub fn advance_overlap_growth(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || self.overlap_growth.is_none() || self.preview.is_none() {
            return Err(ValueError::invariant("overlap growth source changed").into());
        }
        let demand = self.overlap_growth_demand()?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((mut turn, performed)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
            if self.overlap_growth.as_ref().expect("checked growth").is_complete() {
                let result = (|| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.settled = false;
                    self.overlap_growth = None;
                    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                return RetainedWorkOutcome { result, work: 0 };
            }
            let mut turn = self.preview.as_mut().expect("checked preview").advance_overlap_growth(self.overlap_growth.as_mut().expect("checked growth"), effect);
            if turn.work > 0 {
                self.settled = false;
                match &mut turn.result {
                    Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => progress.copied_bytes += 2 * size_of::<bool>(),
                    Err(error) => { let mut progress = error.retained_progress(); progress.copied_items = 1; progress.copied_bytes += 2 * size_of::<bool>(); *error = std::mem::replace(error, ValueError::invariant("overlap growth failed")).with_retained_progress(progress); }
                }
            }
            turn
        })? else { return Ok(false); };
        turn.work = turn.work.max(performed);
        receive_original_retained_work(cx, turn)?;
        self.settled = true;
        Ok(self.overlap_growth.is_none())
    }

    /// 📉 Quotes the current replacement or old allocation during original retirement.
    pub fn overlap_growth_close_demand(&self) -> Result<RetirementDemand, ValueError> {
        let growth = self.overlap_growth.as_ref().ok_or_else(|| ValueError::invariant("overlap growth is absent"))?;
        if growth.terminal_is_empty() { return Ok(Self::overlap_growth_slot_demand()); }
        let mut demand = growth.close_demand()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<bool>()).ok_or_else(|| ValueError::invariant("overlap growth close quote overflow"))?;
        Ok(demand)
    }

    /// ♻️ Returns one replacement or old backing before the preview can close.
    pub fn close_overlap_growth(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || self.overlap_growth.is_none() {
            return Err(ValueError::invariant("overlap growth close requires original retirement").into());
        }
        let demand = self.overlap_growth_close_demand()?;
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let was_settled = self.settled;
        let Some((mut turn, performed)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
            if self.overlap_growth.as_ref().expect("checked growth").terminal_is_empty() {
                let result = (|| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.settled = false;
                    self.overlap_growth = None;
                    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                return RetainedWorkOutcome { result, work: 0 };
            }
            let mut turn = self.overlap_growth.as_mut().expect("checked growth").close_step(effect);
            if turn.work > 0 {
                self.settled = false;
                match &mut turn.result {
                    Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) => progress.copied_bytes += 2 * size_of::<bool>(),
                    Err(error) => { let mut progress = error.retained_progress(); progress.copied_items = 1; progress.copied_bytes += 2 * size_of::<bool>(); *error = std::mem::replace(error, ValueError::invariant("overlap growth close failed")).with_retained_progress(progress); }
                }
            }
            turn
        })? else { return Ok(false); };
        turn.work = turn.work.max(performed);
        receive_original_retained_work(cx, turn)?;
        self.settled = was_settled;
        Ok(self.overlap_growth.is_none())
    }

    /// 📏 Quotes the borrowed insertion site returned in one original work turn.
    pub fn anchor_placement_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<ArrayAnchorPlacement<'_>>>(), depth: 1, ..Default::default() }
    }

    /// 📍 Borrows the exact insertion site only after a funded read of the current original preview.
    pub fn anchor_placement<'a>(&'a self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<Option<ArrayAnchorPlacement<'a>>, OriginalTurnFailure> {
        let preview = self.preview.as_ref().filter(|preview| preview.matches_snapshot(owner))
            .ok_or_else(|| ValueError::invariant("anchor placement requires the original preview"))?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease)
            || !read.matches(generation, revision, owner) || self.overlap_growth.is_some() {
            return Err(ValueError::invariant("anchor placement requires its current original Store read").into());
        }
        paid_anchor_placement(preview, Self::anchor_placement_demand(), cx)
    }

    /// 📏 Quotes the destination slot and its receipt marker.
    pub fn anchor_placement_into_demand()->RetirementDemand { let mut demand=Self::anchor_placement_demand();demand.copy_bytes+=2*size_of::<bool>();demand }

    /// 📏 Quotes a detached fixed-size placement projected from the original preview.
    pub fn detached_placement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<DetachedAnchorPlacement>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// 📍 Copies placement terms while the original preview is borrowed only for this turn.
    pub fn detached_placement_into(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<DetachedAnchorPlacement>,settled:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let preview=self.original_creation_preview(read,generation,revision,owner,cx)?;
        if output.is_some()||!*settled||self.overlap_growth.is_some(){return Err(ValueError::invariant("detached anchor placement source changed").into())}
        let demand=Self::detached_placement_demand();
        crate::lookup::scratch::run_work(cx,demand,|effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let placement=preview.anchor_placement().map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;let [sheet_data]=placement.worksheet.node_path.as_slice() else{return Err(ValueError::invariant("detached anchor worksheet path changed").with_retained_progress(progress))};*output=Some(DetachedAnchorPlacement{worksheet_identity:std::ptr::from_ref(placement.worksheet) as usize,sheet_data:*sheet_data,row:placement.row_index,child:placement.child_index,coordinates:placement.coordinates});Ok(RetainedCloneStep::Complete(progress))})();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if output.is_some(){*settled=true}Ok(output.is_some())
    }

    /// 📥 Writes the original placement directly into its paid resident destination slot.
    pub fn anchor_placement_into<'a>(&'a self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<ArrayAnchorPlacement<'a>>,settled:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let preview=self.preview.as_ref().filter(|preview|preview.matches_snapshot(owner)).ok_or_else(||ValueError::invariant("anchor placement requires the original preview"))?;
        if output.is_some()||!*settled||!self.settled||!self.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(self.lease)||!read.matches(generation,revision,owner)||self.overlap_growth.is_some(){return Err(ValueError::invariant("anchor placement requires its current original Store read and empty slot").into())}
        let demand=Self::anchor_placement_into_demand();
        crate::lookup::scratch::run_work(cx,demand,|effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};*output=Some(preview.anchor_placement().map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?);Ok(RetainedCloneStep::Complete(progress))})();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if output.is_some(){*settled=true}Ok(output.is_some())
    }

    /// 📏 Quotes the next completed-scan backing release.
    pub fn scan_backing_release_demand(&self) -> Result<RetirementDemand, ValueError> {
        let preview = self.preview.as_ref().ok_or_else(|| ValueError::invariant("array preview is absent"))?;
        let release_bytes = preview.next_release_bytes();
        if release_bytes == 0 { return Ok(RetirementDemand::default()); }
        let copy_bytes = preview.next_release_copy_bytes().checked_add(2 * size_of::<bool>()).ok_or_else(|| ValueError::invariant("preview release quote overflow"))?;
        Ok(RetirementDemand { copy_bytes, release_bytes, depth: 1, ..Default::default() })
    }

    /// ♻️ Releases one completed-scan backing while retaining the verified preview.
    pub fn release_scan_backing(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || self.overlap_growth.is_some() || self.anchor_formula.is_some() || !self.preview.as_ref().is_some_and(ArrayCreationPreview::vacancy_complete) {
            return Err(ValueError::invariant("scan backing release requires the completed original preview").into());
        }
        self.pay_preview_release(cx, false)
    }

    fn pay_preview_release(&mut self, cx: &mut StepContext<'_>, retiring: bool) -> Result<bool, OriginalTurnFailure> {
        let demand = self.scan_backing_release_demand()?;
        if demand.release_bytes == 0 { return Ok(true); }
        if if retiring { cx.retirement_should_yield() || !cx.admit_work_step(demand)? } else { cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) } { return Ok(false); }
        let was_settled = self.settled;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false;
            let released = self.preview.as_mut().expect("checked preview").release_storage(demand.release_bytes);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() };
            if released != demand.release_bytes { return Err(ValueError::invariant("preview scratch release changed").with_retained_progress(progress)); }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = was_settled;
        Ok(self.preview.as_ref().expect("checked preview").next_release_bytes() == 0)
    }

    /// 📏 Quotes the next cancellation action including growth, formula and preview backing.
    pub fn preview_close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.overlap_growth.is_some() { return self.overlap_growth_close_demand(); }
        if self.anchor_formula.is_some() { return Ok(Self::anchor_formula_demand()); }
        let preview = self.preview.as_ref().ok_or_else(|| ValueError::invariant("array preview is absent"))?;
        if preview.anchor_formula_transferred() { return Err(ValueError::invariant("array preview still owns an assembled formula loan")); }
        if !preview.is_retiring() { return Ok(RetirementDemand { copy_bytes: 4 * size_of::<bool>(), depth: 1, ..Default::default() }); }
        if preview.next_release_bytes() != 0 { return self.scan_backing_release_demand(); }
        if !preview.retirement_ready() { return Ok(RetirementDemand { copy_bytes: 2 * size_of::<Option<&'static str>>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand::default())
    }

    /// 🧹 Seals the preview and retires one owned component under original retirement.
    pub fn close_preview_step(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || self.preview.is_none() {
            return Err(ValueError::invariant("preview close requires original retirement").into());
        }
        if self.overlap_growth.is_some() { self.close_overlap_growth(read, cx)?; return Ok(false); }
        if self.anchor_formula.is_some() { self.restore_anchor_formula(read, cx)?; return Ok(false); }
        let preview = self.preview.as_ref().expect("checked preview");
        if preview.anchor_formula_transferred() { return Err(ValueError::invariant("return the assembled formula before closing the original preview").into()); }
        if preview.is_retiring() && preview.next_release_bytes() != 0 { self.pay_preview_release(cx, true)?; return Ok(false); }
        if preview.retirement_ready() { return Ok(true); }
        let demand = self.preview_close_demand()?;
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let was_settled = self.settled;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false;
            let preview = self.preview.as_mut().expect("checked preview");
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if !preview.is_retiring() { preview.begin_retirement(); }
            else if preview.take_retirement_diagnostic().is_none() { return Err(ValueError::invariant("preview retirement diagnostic changed").with_retained_progress(progress)); }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = was_settled;
        Ok(self.preview.as_ref().expect("checked preview").retirement_ready())
    }

    /// 🔎 Reports custody of the exact creation preview.
    pub fn has_preview(&self) -> bool { self.preview.is_some() }

    /// ✅ Reports an original vacancy proof with all scratch backing returned.
    pub fn anchor_ready(&self) -> bool { self.preview.as_ref().is_some_and(ArrayCreationPreview::anchor_formula_ready) }

    /// 📏 Quotes private custody of the original expression and its preview marker.
    pub fn anchor_formula_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<String>>() + size_of::<Option<(usize, usize, usize)>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🧷 Moves the original expression into this source-bound owner after vacancy and scratch retirement.
    pub fn take_anchor_formula(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || self.anchor_formula.is_some() || self.overlap_growth.is_some() || !self.preview.as_ref().is_some_and(ArrayCreationPreview::anchor_formula_ready) {
            return Err(ValueError::invariant("anchor formula requires its validated original preview").into());
        }
        let result = crate::array_input::paid_input_step(cx, Self::anchor_formula_demand(), 1, || {
            self.settled = false;
            self.preview.as_mut().expect("checked preview").take_anchor_formula(&mut self.anchor_formula).expect("checked anchor formula");
        });
        if matches!(result, Ok(true)) { self.settled = true; }
        result
    }

    /// ♻️ Returns the privately retained expression to its original preview during cancellation.
    pub fn restore_anchor_formula(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || self.anchor_formula.is_none() || self.preview.is_none() {
            return Err(ValueError::invariant("anchor formula return requires original retirement").into());
        }
        pay_formula_return(self.preview.as_mut().expect("checked preview"), &mut self.anchor_formula, &mut self.settled, cx)
    }

    /// 📤 Returns the preview after its terminal lexical result has been consumed.
    pub fn finish_preview(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, status: &Option<Result<lexer::LexerStatus, &'static str>>, output: &mut Option<ArrayCreationPreview>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled || !self.terminal || status.is_some() || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || !read.matches(generation, revision, owner) || output.is_some() || self.preview.as_ref().is_none_or(ArrayCreationPreview::anchor_formula_transferred) || self.anchor_formula.is_some() || self.overlap_growth.is_some() {
            return Err(ValueError::invariant("numeric preview finish requires its consumed result and original source").into());
        }
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<ArrayCreationPreview>>(), depth: 1, ..Default::default() };
        crate::array_input::paid_input_step(cx, demand, 1, || { *output = self.preview.take(); })
    }

    /// 📤 Returns the original preview under its source, including stale cancellation.
    /// 📏 Quotes returning the exact original preview owner.
    pub fn return_preview_demand()->RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<ArrayCreationPreview>>(), depth: 1, ..Default::default() } }

    pub fn return_preview(&mut self, read: &OriginalWorksheetRead, output: &mut Option<ArrayCreationPreview>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) || output.is_some() || !self.preview.as_ref().is_some_and(|preview| preview.retirement_ready() && !preview.anchor_formula_transferred()) || self.anchor_formula.is_some() || self.overlap_growth.is_some() {
            return Err(ValueError::invariant("numeric preview return requires completed original retirement and an empty output").into());
        }
        let demand = Self::return_preview_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *output = self.preview.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_some())
    }
}


type VacancyOutcome = Result<ArrayGroupStatus, &'static str>;

/// 🧮 Drives the held vacancy preview by consuming one scan result or physical action at a time.
#[derive(Default)]
pub struct ArrayVacancyScan {
    outcome: Option<VacancyOutcome>,
}

enum VacancyAction { Scan, Clear, Select(OverlapStorage), Grow, Release }

impl ArrayVacancyScan {
    /// 🚫 Reports an expected unavailable rectangle without consuming its retirement owner.
    pub fn unavailable(&self) -> bool { matches!(self.outcome, Some(Err("array rectangle contains an occupied cell" | "array rectangle overlaps merged cells" | "array rectangle overlaps an existing array formula"))) }

    /// 📏 Quotes the current scan, result handoff, growth or scratch release step.
    pub fn demand(&self, numeric: &NumericPreview) -> Result<RetirementDemand, ValueError> {
        Ok(match self.action(numeric)? {
            VacancyAction::Scan => NumericPreview::scan_demand(),
            VacancyAction::Clear => Self::clear_demand(),
            VacancyAction::Select(_) => NumericPreview::overlap_growth_slot_demand(),
            VacancyAction::Grow => numeric.overlap_growth_demand()?,
            VacancyAction::Release => numeric.scan_backing_release_demand()?,
        })
    }

    /// ⏭ Drives one scheduled action; true means the checked vacancy has no remaining scratch.
    pub(super) fn advance(&mut self, numeric: &mut NumericPreview, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !numeric.settled || !numeric.binding.matches(cx) || !read.matches_turn(cx) ||
            read.lease() != Some(numeric.lease) || !read.matches(generation, revision, owner) {
            return Err(ValueError::invariant("array vacancy continuation requires its original current Store read").into());
        }
        match self.action(numeric)? {
            VacancyAction::Scan => { numeric.scan(read, generation, revision, owner, &mut self.outcome, cx)?; }
            VacancyAction::Clear => {
                let cleared = crate::array_input::paid_input_step(cx, Self::clear_demand(), 1, || {
                    numeric.settled = false;
                    self.outcome = None;
                })?;
                if cleared { numeric.settled = true; }
            }
            VacancyAction::Select(demand) => { numeric.select_overlap_growth(read, generation, revision, owner, demand, cx)?; }
            VacancyAction::Grow => { numeric.advance_overlap_growth(read, generation, revision, owner, cx)?; }
            VacancyAction::Release => return numeric.release_scan_backing(read, generation, revision, owner, cx),
        }
        Ok(false)
    }

    /// 📉 Quotes clearing a resident scan result during original retirement.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.outcome.is_some() { Self::clear_demand() } else { RetirementDemand::default() }
    }

    /// ♻️ Returns a pending status before closing its preview and original read.
    pub fn close(&mut self, numeric: &NumericPreview, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !numeric.binding.matches(cx) ||
            !read.matches_turn(cx) || read.lease() != Some(numeric.lease) {
            return Err(ValueError::invariant("array vacancy status retirement requires the original issuer").into());
        }
        if self.outcome.is_none() { return Ok(true); }
        let demand = Self::clear_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.outcome = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.outcome.is_none())
    }

    fn action(&self, numeric: &NumericPreview) -> Result<VacancyAction, ValueError> {
        Ok(match self.outcome {
            Some(Ok(ArrayGroupStatus::NeedStorage(demand))) if numeric.overlap_growth.is_none() => VacancyAction::Select(demand),
            Some(Ok(ArrayGroupStatus::NeedBudget(work))) if work > 1 =>
                return Err(ValueError::invariant("array vacancy exceeds one work unit")),
            Some(Err(error)) => return Err(ValueError::invariant(error)),
            Some(Ok(_)) => VacancyAction::Clear,
            None if numeric.overlap_growth.is_some() => VacancyAction::Grow,
            None if numeric.preview.as_ref().is_some_and(ArrayCreationPreview::vacancy_complete) => VacancyAction::Release,
            None => VacancyAction::Scan,
        })
    }

    fn clear_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<VacancyOutcome>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }
}

fn paid_anchor_placement<'a>(preview: &'a ArrayCreationPreview, demand: RetirementDemand, cx: &mut StepContext<'_>) -> Result<Option<ArrayAnchorPlacement<'a>>, OriginalTurnFailure> {
    let mut placement = None;
    crate::lookup::scratch::run_work(cx, demand, |effect| {
        let result = (|| {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            placement = Some(preview.anchor_placement().map_err(ValueError::invariant)?);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    })?;
    Ok(placement)
}

fn pay_formula_return(preview: &mut ArrayCreationPreview, formula: &mut Option<String>, settled: &mut bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !formula.as_ref().is_some_and(|formula| preview.matches_transferred_anchor_formula(formula)) {
        return Err(ValueError::invariant("array formula return changed").into());
    }
    let demand = NumericPreview::anchor_formula_demand();
    if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
    let was_settled = *settled;
    let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *settled = false;
        preview.restore_anchor_formula(formula).map_err(ValueError::invariant)?;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    if formula.is_none() { *settled = was_settled; }
    Ok(formula.is_none())
}
