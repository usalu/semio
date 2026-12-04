//! 🧷 Original formula custody across borrowed anchor input assembly.
use super::*;
use semio_framework_value::RetainedAllocationEffect;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    array_anchor::ArrayAnchorParts, array_anchor_input::ArrayAnchorInput, array_anchor_lexemes::ArrayAnchorCoordinates, revision::XmlNode,
};

pub(crate) struct ArrayAssemblySite {
    sheet_data: usize,
    row: Option<usize>,
    parent: (usize, usize),
    coordinates: ArrayAnchorCoordinates,
}

impl ArrayAssemblySite {
    fn parent<'a>(&self, preview: &'a ArrayCreationPreview) -> Result<&'a str, ValueError> {
        preview.anchor_parent_at(self.sheet_data, self.row)
            .filter(|parent| (parent.as_ptr() as usize, parent.len()) == self.parent)
            .ok_or_else(|| ValueError::invariant("array assembly parent allocation changed"))
    }

    fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }
}

/// 🔗 Lends only the staged formula slot while retaining the original preview and Store read.
pub struct ArrayAnchorFormulaLoan<'a> {
    preview: &'a ArrayCreationPreview,
    formula: &'a mut Option<String>,
    settled: &'a mut bool,
    read: &'a OriginalWorksheetRead,
    current: Option<(u64, [u8; 32], &'a Arc<XlsxSnapshot>)>,
    binding: &'a semio_plugin::retained_command::__job::OriginalSourceBinding,
    lease: (usize, u16, u64),
    parent_name: &'a str,
    coordinates: &'a ArrayAnchorCoordinates,
    missing_row: bool,
}

impl<'a> ArrayAnchorFormulaLoan<'a> {
    /// 📏 Quotes the empty row or cell owner and the retained settlement flag.
    pub fn input_demand() -> RetirementDemand { with_settlement(ArrayAnchorInput::receive_demand()) }

    /// 📏 Quotes the completed missing-row handoff.
    pub fn take_row_demand() -> RetirementDemand { with_settlement(ArrayAnchorInput::take_row_demand()) }

    /// 📉 Quotes one owned input return and its settlement flag.
    pub fn close_input_demand(input: &ArrayAnchorInput) -> RetirementDemand {
        let demand = input.close_demand();
        if demand.copy_bytes == 0 { demand } else { with_settlement(demand) }
    }

    /// 📏 Quotes handoff of the input fields and the externalized original-custody flag.
    pub fn take_demand() -> RetirementDemand { with_settlement(ArrayAnchorInput::take_demand()) }

    /// 🌱 Admits the anchor builder against the corresponding placement loan.
    pub fn begin_input(&mut self, output: &mut Option<ArrayAnchorInput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.begin(false, output, cx)
    }

    /// 🧱 Starts preparing the row only when the original placement has no row.
    pub fn begin_row_input(&mut self, output: &mut Option<ArrayAnchorInput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.begin(true, output, cx)
    }

    fn begin(&mut self, row: bool, output: &mut Option<ArrayAnchorInput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_current(cx)?;
        if row && !self.missing_row { return Err(ValueError::invariant("array row already exists").into()); }
        let (parent, coordinates) = (self.parent_name, self.coordinates);
        pay_input_turn(self.settled, cx, ArrayAnchorInput::receive_demand(), |effect| {
            if row { ArrayAnchorInput::receive_row(parent, coordinates, output, effect) }
            else { ArrayAnchorInput::receive(parent, coordinates, output, effect) }
        })
    }

    /// ⏭ Pays and settles one original prefix, text or backing action.
    pub fn advance_input(&mut self, input: &mut ArrayAnchorInput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_current(cx)?;
        self.check_placement(input)?;
        let Some(demand) = input.next_demand(self.parent_name) else {
            if input.is_ready() { return Ok(true); }
            return Err(ValueError::invariant("array assembly input has no further work").into());
        };
        let parent = self.parent_name;
        pay_input_turn(self.settled, cx, demand, |effect| input.advance(parent, effect))
    }

    /// 🫴 Moves the exact staged formula into its original placement's completed parts.
    pub fn take_parts(&mut self, input: &mut ArrayAnchorInput, output: &mut Option<ArrayAnchorParts>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_current(cx)?;
        self.check_placement(input)?;
        pay_input_turn(self.settled, cx, ArrayAnchorInput::take_demand(), |effect| input.take_parts(self.formula, output, effect))
    }

    /// 📥 Stages the prepared missing row before the original formula moves into its cell.
    pub fn take_row(&mut self, input: &mut ArrayAnchorInput, output: &mut Option<XmlNode>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_current(cx)?;
        self.check_placement(input)?;
        if !self.missing_row { return Err(ValueError::invariant("array row already exists").into()); }
        pay_input_turn(self.settled, cx, ArrayAnchorInput::take_row_demand(), |effect| input.take_row(output, effect))
    }

    /// ♻️ Returns one allocated input under original retirement, including an expired generation.
    pub fn close_input(&mut self, input: &mut ArrayAnchorInput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.matches_issuer(cx) {
            return Err(ValueError::invariant("array input close requires original retirement").into());
        }
        self.check_placement(input)?;
        let demand = Self::close_input_demand(input);
        if demand.copy_bytes == 0 { return Ok(true); }
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let previous = *self.settled;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
            let result = input.close(effect);
            settle_input_effect(self.settled, effect.performed_work(), result)
        })? else { return Ok(false); };
        let complete = matches!(receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?, RetainedCloneStep::Complete(_));
        *self.settled = previous;
        Ok(complete)
    }

    fn matches_issuer(&self, cx: &StepContext<'_>) -> bool {
        self.binding.matches(cx) && self.read.matches_turn(cx) && self.read.lease() == Some(self.lease)
    }

    fn check_current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !*self.settled || !self.matches_issuer(cx) || !self.current.is_some_and(|(generation, revision, owner)| self.read.matches(generation, revision, owner)) ||
            !self.formula.as_ref().is_some_and(|formula| self.preview.matches_transferred_anchor_formula(formula))
        {
            return Err(ValueError::invariant("array assembly requires the exact original formula and worksheet placement"));
        }
        Ok(())
    }

    fn check_placement(&self, input: &ArrayAnchorInput) -> Result<(), ValueError> {
        if !input.matches_placement(self.parent_name, self.coordinates) {
            return Err(ValueError::invariant("array assembly input changed its original placement"));
        }
        Ok(())
    }
}

fn with_settlement(mut demand: RetirementDemand) -> RetirementDemand {
    demand.copy_bytes += size_of::<bool>();
    demand
}

fn pay_input_turn(
    settled: &mut bool, cx: &mut StepContext<'_>, demand: RetirementDemand,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>,
) -> Result<bool, OriginalTurnFailure> {
    let complete = crate::lookup::scratch::run_work(cx, with_settlement(demand), |effect| {
        let result = run(effect);
        let work = effect.performed_work();
        RetainedWorkOutcome { result: settle_input_effect(settled, work, result), work }
    })?;
    *settled = true;
    Ok(complete)
}

fn settle_input_effect(settled: &mut bool, work: u128, result: Result<RetainedCloneStep, ValueError>) -> Result<RetainedCloneStep, ValueError> {
    if work == 0 { return result; }
    *settled = false;
    let add = |mut progress: RetainedCloneProgress| {
        progress.copied_bytes += size_of::<bool>();
        progress
    };
    match result {
        Ok(RetainedCloneStep::Progress(progress)) => Ok(RetainedCloneStep::Progress(add(progress))),
        Ok(RetainedCloneStep::Complete(progress)) => Ok(RetainedCloneStep::Complete(add(progress))),
        Err(error) => {
            let progress = add(error.retained_progress());
            Err(error.with_retained_progress(progress))
        }
    }
}

impl NumericPreview {
    /// 🔐 Retains a published staged revision while the original formula belongs to its XML node.
    pub fn witness_array_creation(&self,proof:&crate::retained_source::insertion_revision::InsertionRevisionOutput,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<crate::retained_source::array_creation_transfer::ArrayCreationTransfer>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settled||!self.binding.matches(cx)||self.anchor_formula.is_some(){return Err(ValueError::invariant("array creation requires its settled staged preview").into());}
        let preview=self.preview.as_ref().ok_or_else(||ValueError::invariant("array creation preview missing"))?;
        crate::retained_source::array_creation_transfer::ArrayCreationTransfer::receive(proof,preview,generation,revision,owner,output,cx)
    }

    /// 📦 Moves the original creation mutation out of the verified preview after formula handback.
    pub fn take_creation_mutation(&mut self,transfer:&mut crate::retained_source::array_creation_transfer::ArrayCreationTransfer,read:&OriginalWorksheetRead,mutation:&mut Option<semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation>,source_alias:&mut Option<Arc<XlsxSnapshot>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||self.anchor_formula.is_some()||self.overlap_growth.is_some(){
            return Err(ValueError::invariant("array creation mutation requires its original restored preview").into());
        }
        transfer.finish(read,&mut self.preview,mutation,source_alias,cx)
    }

    /// 🧭 Admits the insertion target from the same resident preview that verified vacancy.
    pub fn receive_insertion_target(&self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, output: &mut Option<crate::retained_source::insertion_revision::InsertionRevisionTarget>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.settled || !self.binding.matches(cx) || read.lease() != Some(self.lease) || self.overlap_growth.is_some() {
            return Err(ValueError::invariant("array insertion target requires its original settled preview").into());
        }
        let preview = self.preview.as_ref().ok_or_else(|| ValueError::invariant("array insertion preview is absent"))?;
        crate::retained_source::insertion_revision::InsertionRevisionTarget::receive(read, generation, revision, owner, preview, output, cx)
    }

    /// 🔎 Reports whether the original formula has reached its assembly loan.
    pub fn has_anchor_formula(&self) -> bool { self.anchor_formula.is_some() }

    /// 📍 Reports whether the original assembly placement is held.
    pub fn has_anchor_assembly(&self) -> bool { self.anchor_site.is_some() }

    /// 📏 Quotes capturing the validated insertion address in the resident job.
    pub fn anchor_assembly_demand() -> RetirementDemand {
        with_settlement(ArrayAssemblySite::demand())
    }

    /// 📍 Pays for placement validation once before beginning assembly.
    pub fn prepare_anchor_assembly(&mut self, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let preview = self.preview.as_ref().filter(|preview| preview.matches_snapshot(owner))
            .ok_or_else(|| ValueError::invariant("array assembly requires the original preview"))?;
        if !self.settled || !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) ||
            !read.matches(generation, revision, owner) || self.overlap_growth.is_some() ||
            !self.anchor_formula.as_ref().is_some_and(|formula| preview.matches_transferred_anchor_formula(formula))
        {
            return Err(ValueError::invariant("array assembly requires its staged original formula").into());
        }
        if self.anchor_site.is_some() { return Ok(true); }
        let demand = ArrayAssemblySite::demand();
        let site = &mut self.anchor_site;
        pay_input_turn(&mut self.settled, cx, demand, |effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let placement = preview.anchor_placement().map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
            let [sheet_data] = placement.worksheet.node_path.as_slice() else {
                return Err(ValueError::invariant("array anchor placement requires canonical sheet data").with_retained_progress(progress));
            };
            *site = Some(ArrayAssemblySite {
                sheet_data: *sheet_data, row: placement.row_index, coordinates: placement.coordinates,
                parent: (placement.parent_name.as_ptr() as usize, placement.parent_name.len()),
            });
            Ok(RetainedCloneStep::Complete(progress))
        })
    }

    /// 📏 Quotes an input action against the actual immutable worksheet parent.
    pub fn anchor_input_demand(&self, read: &OriginalWorksheetRead, input: &ArrayAnchorInput) -> Result<RetirementDemand, ValueError> {
        let preview = self.preview.as_ref().filter(|preview| preview.matches_snapshot_ref(read.snapshot()))
            .ok_or_else(|| ValueError::invariant("array input quote requires its original preview"))?;
        let site = self.anchor_site.as_ref().ok_or_else(|| ValueError::invariant("array input quote requires admitted placement"))?;
        let parent = site.parent(preview)?;
        if read.lease() != Some(self.lease) || !input.matches_placement(parent, &site.coordinates) {
            return Err(ValueError::invariant("array input quote changed original placement"));
        }
        input.next_demand(parent).map(with_settlement).ok_or_else(|| ValueError::invariant("array input has no quoted action"))
    }

    /// 🔗 Reselects the paid immutable parent and lends formula custody for one resumed turn.
    pub fn anchor_assembly<'a>(&'a mut self, read: &'a OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &'a Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> Result<ArrayAnchorFormulaLoan<'a>, OriginalTurnFailure> {
        self.borrow_assembly(read, Some((generation, revision, owner)), cx)
    }

    /// ♻️ Lends the original parent for retirement using only the resident Store read.
    pub fn anchor_assembly_for_close<'a>(&'a mut self, read: &'a OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<ArrayAnchorFormulaLoan<'a>, OriginalTurnFailure> {
        if !cx.original_retirement_active() {
            return Err(ValueError::invariant("array assembly retirement requires its original turn").into());
        }
        self.borrow_assembly(read, None, cx)
    }

    fn borrow_assembly<'a>(&'a mut self, read: &'a OriginalWorksheetRead, current: Option<(u64, [u8; 32], &'a Arc<XlsxSnapshot>)>, cx: &StepContext<'_>) -> Result<ArrayAnchorFormulaLoan<'a>, OriginalTurnFailure> {
        let preview = self.preview.as_ref().filter(|preview| preview.matches_snapshot_ref(read.snapshot()))
            .ok_or_else(|| ValueError::invariant("array assembly requires the original preview"))?;
        if !self.binding.matches(cx) || !read.matches_turn(cx) || read.lease() != Some(self.lease) ||
            current.is_some_and(|(_, _, owner)| !preview.matches_snapshot(owner)) ||
            (!cx.original_retirement_active() && (!self.settled || !current.is_some_and(|(generation, revision, owner)| read.matches(generation, revision, owner)))) {
            return Err(ValueError::invariant("array assembly requires its original source turn").into());
        }
        let site = self.anchor_site.as_ref().ok_or_else(|| ValueError::invariant("array anchor placement is not admitted"))?;
        Ok(ArrayAnchorFormulaLoan {
            preview, formula: &mut self.anchor_formula, settled: &mut self.settled, read, current,
            binding: &self.binding, lease: self.lease, parent_name: site.parent(preview)?, coordinates: &site.coordinates, missing_row: site.row.is_none(),
        })
    }

    /// 🫴 Restores the formula from its typed payload holder under the original Store issuer.
    pub fn restore_anchor_payload(&mut self, read: &OriginalWorksheetRead, target: &crate::retained_source::insertion_revision::InsertionRevisionTarget, payload: &mut crate::retained_source::anchor_retirement::ArrayAnchorPayloadClose, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || read.lease() != Some(self.lease) || self.anchor_formula.is_some() {
            return Err(ValueError::invariant("anchor payload return requires its original numeric preview").into());
        }
        let preview = self.preview.as_mut().ok_or_else(|| ValueError::invariant("anchor payload preview is absent"))?;
        payload.return_formula(target, read, preview, cx)
    }

    /// ♻️ Returns the unwound original formula after output custody has been relinquished.
    pub fn restore_assembled_formula(&mut self, read: &OriginalWorksheetRead, formula: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.binding.matches(cx) || !read.matches_turn(cx) ||
            read.lease() != Some(self.lease) || self.anchor_formula.is_some() {
            return Err(ValueError::invariant("assembled formula return requires original retirement and an empty formula slot").into());
        }
        let preview = self.preview.as_mut().ok_or_else(|| ValueError::invariant("assembled formula requires its original preview"))?;
        pay_formula_return(preview, formula, &mut self.settled, cx)
    }
}
