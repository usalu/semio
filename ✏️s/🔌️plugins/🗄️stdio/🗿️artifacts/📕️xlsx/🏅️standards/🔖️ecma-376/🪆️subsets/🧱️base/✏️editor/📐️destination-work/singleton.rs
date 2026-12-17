//! 📍 Original-preview proof that an array destination contains exactly one cell.
use super::{DirectReferenceWork,NumericEvaluationStatus,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates;
/// 🔐 Nonconstructible source-bound singleton destination and evaluated answer.
pub struct SingletonDestination{
    pub(super) binding:OriginalSourceBinding,pub(super) lease:(usize,u16,u64),pub(super) snapshot:usize,pub(super) preview:usize,pub(super) worksheet:usize,
    pub(super) formula:(usize,usize),pub(super) sheet_data:usize,pub(super) row:Option<usize>,pub(super) child:usize,pub(super) coordinates:ArrayAnchorCoordinates,pub(super) answer:NumericEvaluationStatus,pub(super) settled:bool,pub(super) closed:bool,
}
impl Drop for SingletonDestination{fn drop(&mut self){assert!(std::thread::panicking()||self.closed,"singleton witness needs paid retirement")}}
impl SingletonDestination{
    /// 📏 Quotes the original placement selection and its result slots.
    pub fn selection_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<SingletonDestination>>() + size_of::<Option<bool>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Selects a singleton from the original authenticated preview.
    pub fn select(reference:&DirectReferenceWork, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, preview: &NumericPreview, selection:&mut Option<bool>, destination:&mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let answer = reference.authenticated_answer(read, generation, revision, owner, preview, cx)?;
        let lease = read.lease().ok_or_else(|| ValueError::invariant("singleton cache lease absent"))?;
        let formula = preview.direct_formula_identity(read, generation, revision, owner, cx)?;
        if selection.is_some() || destination.is_some() { return Err(ValueError::invariant("singleton cache selection occupied").into()); }
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::selection_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if reference.authenticated_answer(read, generation, revision, owner, preview, cx)? != answer || preview.direct_formula_identity(read, generation, revision, owner, cx)? != formula { return Err(ValueError::invariant("singleton cache source changed")); }
            let placement = preview.original_creation_preview(read, generation, revision, owner, cx)?.anchor_placement().map_err(ValueError::invariant)?;
            let single = placement.coordinates.range() == placement.coordinates.reference();
            if single {
                let [sheet_data] = placement.worksheet.node_path.as_slice() else { return Err(ValueError::invariant("singleton worksheet path changed")); };
                *destination = Some(SingletonDestination { binding, lease, snapshot: std::ptr::from_ref(read.snapshot()) as usize, preview: std::ptr::from_ref(preview) as usize, worksheet: std::ptr::from_ref(placement.worksheet) as usize, formula, sheet_data: *sheet_data, row: placement.row_index, child: placement.child_index, coordinates: placement.coordinates, answer, settled: false, closed: false });
            }
            *selection = Some(single);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(destination) = destination.as_mut() { destination.settled = true; }
        Ok(selection.is_some())
    }


    /// 📍 Returns the authenticated fixed placement facts without lending the witness.
    pub fn facts(&self)->super::DestinationFacts {
        super::DestinationFacts{binding:self.binding,lease:self.lease,snapshot:self.snapshot,preview:self.preview,worksheet:self.worksheet,formula:self.formula,sheet_data:self.sheet_data,row:self.row,child:self.child}
    }
    /// 🔠 Borrows the canonical anchor reference.
    pub fn reference(&self)->&str { self.coordinates.reference() }
    /// 🔢 Returns the evaluated value bound to this singleton witness.
    pub fn answer(&self)->NumericEvaluationStatus { self.answer }

    /// 🔐 Rechecks the same issued read and stable original preview.
    pub fn matches(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->bool{
        self.settled&&!self.closed&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.lease()==Some(self.lease)&&read.matches(generation,revision,owner)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot&&std::ptr::from_ref(preview) as usize==self.preview
    }
    /// ♻️ Returns the witness on its exact original retirement source.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("singleton witness retirement source changed").into())}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut value=output.take().expect("witness checked");value.closed=true;drop(value);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}
