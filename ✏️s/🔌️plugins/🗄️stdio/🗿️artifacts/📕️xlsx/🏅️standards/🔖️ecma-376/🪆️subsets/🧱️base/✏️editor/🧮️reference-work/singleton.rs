//! 📍 Original-preview proof that an array destination contains exactly one cell.
use super::{DirectReferenceWork,NumericEvaluationStatus,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::ArrayAnchorPlacement;

/// 🚦 Reports the paid placement's cardinality without inventing a witness.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SingletonStatus{Pending,Singleton,Multiple}
/// 🧷 Holds the actual paid placement while its original preview is immutably borrowed.
pub struct SingletonCapture<'a>{
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,preview:usize,formula:(usize,usize),
    placement:Option<ArrayAnchorPlacement<'a>>,settled:bool,
}
impl Drop for SingletonCapture<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.placement.is_none(),"singleton placement needs paid retirement")}}
impl<'a> SingletonCapture<'a>{
    /// 📏 Quotes fixed capture ownership.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the capture to the exact evaluated preview and original Store read.
    pub fn receive(work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&'a NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("singleton capture slot occupied").into())}
        work.authenticated_answer(read,generation,revision,owner,preview,cx)?;
        let lease=read.lease().ok_or_else(||ValueError::invariant("singleton lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let pointer=std::ptr::from_ref(preview) as usize;let formula=preview.direct_formula_identity(read,generation,revision,owner,cx)?;let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            work.authenticated_answer(read,generation,revision,owner,preview,cx)?;if preview.direct_formula_identity(read,generation,revision,owner,cx)?!=formula{return Err(ValueError::invariant("singleton formula identity changed"))}
            *output=Some(Self{binding,lease,snapshot,preview:pointer,formula,placement:None,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<NumericEvaluationStatus,ValueError>{
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||std::ptr::from_ref(preview) as usize!=self.preview{return Err(ValueError::invariant("singleton source changed"))}
        work.authenticated_answer(read,generation,revision,owner,preview,cx)
    }
    /// 📏 Quotes the existing preview's paid placement projection.
    pub fn placement_demand()->RetirementDemand{NumericPreview::anchor_placement_into_demand()}
    /// ⏭️ Captures only the actual preview's original placement.
    pub fn capture(&mut self,work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&'a NumericPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(work,read,generation,revision,owner,preview,cx)?;
        if self.placement.is_some(){return Ok(true)}
        preview.anchor_placement_into(read,generation,revision,owner,&mut self.placement,&mut self.settled,cx)
    }
    /// 📍 Reports whether the actual canonical range contains one cell.
    pub fn status(&self)->SingletonStatus{if !self.settled{return SingletonStatus::Pending}match self.placement.as_ref(){None=>SingletonStatus::Pending,Some(p) if p.coordinates.range()==p.coordinates.reference()=>SingletonStatus::Singleton,Some(_)=>SingletonStatus::Multiple}}
    /// 📏 Quotes a detached fixed-size witness and placement return.
    pub fn issue_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<SingletonDestination>>()+size_of::<Option<ArrayAnchorPlacement<'_>>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// 📤 Detaches a singleton witness; non-singleton placements cannot issue one.
    pub fn issue(&mut self,work:&DirectReferenceWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<SingletonDestination>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let answer=self.current(work,read,generation,revision,owner,preview,cx)?;
        if self.status()!=SingletonStatus::Singleton||output.is_some(){return Err(ValueError::invariant("singleton placement is absent or not singular").into())}
        let [sheet_data]=self.placement.as_ref().expect("placement checked").worksheet.node_path.as_slice() else{return Err(ValueError::invariant("singleton worksheet path changed").into())};let sheet_data=*sheet_data;
        let demand=Self::issue_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if self.current(work,read,generation,revision,owner,preview,cx)?!=answer{return Err(ValueError::invariant("singleton answer changed"))}
            let placement=self.placement.take().expect("singleton placement checked");
            *output=Some(SingletonDestination{binding:self.binding,lease:self.lease,snapshot:self.snapshot,preview:self.preview,worksheet:std::ptr::from_ref(placement.worksheet) as usize,formula:self.formula,sheet_data,row:placement.row_index,child:placement.child_index,coordinates:placement.coordinates,answer,settled:false,closed:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// ♻️ Returns the captured placement and fixed owner on the original stale-safe source.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("singleton capture retirement source changed").into())}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut capture=output.take().expect("capture checked");capture.placement=None;drop(capture);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}

/// 🔐 Nonconstructible source-bound singleton destination and evaluated answer.
pub struct SingletonDestination{
    pub(super) binding:OriginalSourceBinding,pub(super) lease:(usize,u16,u64),pub(super) snapshot:usize,pub(super) preview:usize,pub(super) worksheet:usize,
    pub(super) formula:(usize,usize),pub(super) sheet_data:usize,pub(super) row:Option<usize>,pub(super) child:usize,pub(super) coordinates:ArrayAnchorCoordinates,pub(super) answer:NumericEvaluationStatus,pub(super) settled:bool,pub(super) closed:bool,
}
impl Drop for SingletonDestination{fn drop(&mut self){assert!(std::thread::panicking()||self.closed,"singleton witness needs paid retirement")}}
impl SingletonDestination{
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
