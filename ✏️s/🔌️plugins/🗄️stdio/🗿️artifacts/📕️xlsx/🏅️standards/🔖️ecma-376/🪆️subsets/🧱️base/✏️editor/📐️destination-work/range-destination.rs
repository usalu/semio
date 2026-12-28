//! 📐 Source-bound proof that an array destination matches a range expression.

use super::{NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{range_expression::{RangeExpression,RangeExpressionStatus},range_expression_work::RangeExpressionWork};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::DetachedAnchorPlacement;

/// 🚦 Unsupported expressions and differently shaped destinations retain the general route.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RangeDestinationStep { Waiting, Ready, NeedGeneral, ShapeMismatch }

/// 🧷 Fixed original-preview evidence for a matching destination rectangle.
pub struct RangeDestination {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,preview:usize,formula:(usize,usize),
    bounds:(u32,u32,u32,u32),expression:RangeExpression,settled:bool,
}

impl RangeDestination {
    /// 📏 Quotes the fixed source-bound destination witness.
    pub fn birth_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}
    }

    /// 🎟️ Admits a witness only when both dimensions match the original range.
    pub fn receive(range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<RangeDestinationStep,OriginalTurnFailure>{
        use RangeDestinationStep as S;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("range destination slot occupied").into())}
        let expression=match range.status(read,generation,revision,owner,preview,cx)?{
            RangeExpressionStatus::Progress=>return Ok(S::Waiting),
            RangeExpressionStatus::NeedGeneral=>return Ok(S::NeedGeneral),
            RangeExpressionStatus::Complete(expression)=>expression,
        };
        let bounds=preview.destination_bounds(read,generation,revision,owner,cx)?;
        let (first_row,first_col,last_row,last_col)=bounds;
        let (height, width) = expression.shape();
        if last_row - first_row + 1 != height || last_col - first_col + 1 != width { return Ok(S::ShapeMismatch); }
        let formula=preview.direct_formula_identity(read,generation,revision,owner,cx)?;
        let lease=read.lease().ok_or_else(||ValueError::invariant("range destination lease absent"))?;
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let pointer=std::ptr::from_ref(preview) as usize;let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if range.status(read,generation,revision,owner,preview,cx).map_err(|_| ValueError::invariant("range source changed during destination admission"))?!=RangeExpressionStatus::Complete(expression)||preview.destination_bounds(read,generation,revision,owner,cx)?!=bounds||preview.direct_formula_identity(read,generation,revision,owner,cx)?!=formula{return Err(ValueError::invariant("range destination source changed"))}
            *output=Some(Self{binding,lease,snapshot,preview:pointer,formula,bounds,expression,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(value)=output.as_mut(){value.settled=true}
        Ok(if output.is_some(){S::Ready}else{S::Waiting})
    }

    /// 🔐 Rechecks the same original range, preview, worksheet and destination.
    pub fn matches(&self,range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<bool,ValueError>{
        Ok(self.settled&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.matches(generation,revision,owner)&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot&&std::ptr::from_ref(preview) as usize==self.preview
            &&preview.direct_formula_identity(read,generation,revision,owner,cx)?==self.formula&&preview.destination_bounds(read,generation,revision,owner,cx)?==self.bounds
            &&range.status(read,generation,revision,owner,preview,cx).map_err(|_| ValueError::invariant("range destination source changed"))?==RangeExpressionStatus::Complete(self.expression))
    }

    /// 🔢 Returns the number of row-major destination elements.
    pub fn count(&self) -> u64 {
        let (height, width) = self.expression.shape();
        u64::from(height) * u64::from(width)
    }

    /// 📏 Quotes original-source witness retirement.
    pub fn close_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()} }

    /// ♻️ Returns the witness on its original stale-safe issuer.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("range destination retirement source changed").into())}
        let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}

/// 📍 Holds the fixed coordinates of the original paid anchor placement.
pub struct RangePlacementCapture {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,preview:usize,
    placement:Option<DetachedAnchorPlacement>,settled:bool,
}
impl Drop for RangePlacementCapture{fn drop(&mut self){assert!(std::thread::panicking()||self.placement.is_none(),"range placement requires original retirement")}}
impl RangePlacementCapture {
    /// 📏 Quotes fixed placement capture admission.
    pub fn birth_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()} }
    /// 🎟️ Binds the paid placement capture to the same destination witness.
    pub fn receive(destination:&RangeDestination,range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some()||!destination.matches(range,read,generation,revision,owner,preview,cx)?{return Err(ValueError::invariant("range placement source changed").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if !destination.matches(range,read,generation,revision,owner,preview,cx)?{return Err(ValueError::invariant("range placement source changed"))}
            *output=Some(Self{binding:destination.binding,lease:destination.lease,snapshot:destination.snapshot,preview:destination.preview,placement:None,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,destination:&RangeDestination,range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||std::ptr::from_ref(preview) as usize!=self.preview||!destination.matches(range,read,generation,revision,owner,preview,cx)?{return Err(ValueError::invariant("range placement source changed"))}Ok(())
    }
    /// 📏 Quotes projection of the original anchor placement.
    pub fn placement_demand()->RetirementDemand { NumericPreview::detached_placement_demand() }
    /// ⏭️ Captures the original placement under its own work grant.
    pub fn capture(&mut self,destination:&RangeDestination,range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(destination,range,read,generation,revision,owner,preview,cx)?;
        if self.placement.is_some(){return Ok(true)}
        preview.detached_placement_into(read,generation,revision,owner,&mut self.placement,&mut self.settled,cx)
    }
    /// ✅ Reports that the fixed original coordinates have settled.
    pub fn has_placement(&self) -> bool { self.settled && self.placement.is_some() }

    /// 📏 Quotes the fixed placement capture return.
    pub fn close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📏 Quotes detached fixed-size placement authority.
    pub fn issue_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<RangePlacement>>()+size_of::<Option<DetachedAnchorPlacement>>()+2*size_of::<bool>(),depth:1,..Default::default()} }
    /// 📤 Transfers the exact captured anchor without retaining a self-borrow.
    pub fn issue(&mut self,destination:&RangeDestination,range:&RangeExpressionWork,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<RangePlacement>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(destination,range,read,generation,revision,owner,preview,cx)?;
        if output.is_some()||self.placement.is_none(){return Err(ValueError::invariant("range placement is absent").into())}
        let demand=Self::issue_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.current(destination,range,read,generation,revision,owner,preview,cx)?;
            let placement=self.placement.take().expect("placement checked");
            *output=Some(RangePlacement{binding:self.binding,lease:self.lease,snapshot:self.snapshot,preview:self.preview,worksheet:placement.worksheet_identity(),formula:destination.formula,bounds:destination.bounds,expression:destination.expression,sheet_data:placement.sheet_data(),row:placement.row(),child:placement.child(),coordinates:placement.coordinates(),settled:false,closed:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// ♻️ Returns the captured placement and fixed owner on the original issuer.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("range placement retirement source changed").into())}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mut capture=output.take().expect("capture checked");capture.placement=None;drop(capture);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}

/// 🔐 Nonconstructible source-bound range placement and validated dimensions.
pub struct RangePlacement {
    pub(super) binding:OriginalSourceBinding,pub(super) lease:(usize,u16,u64),pub(super) snapshot:usize,pub(super) preview:usize,pub(super) worksheet:usize,
    pub(super) formula:(usize,usize),pub(super) bounds:(u32,u32,u32,u32),pub(super) expression:RangeExpression,pub(super) sheet_data:usize,pub(super) row:Option<usize>,pub(super) child:usize,pub(super) coordinates:ArrayAnchorCoordinates,pub(super) settled:bool,pub(super) closed:bool,
}
impl Drop for RangePlacement{fn drop(&mut self){assert!(std::thread::panicking()||self.closed,"range placement needs paid retirement")}}
impl RangePlacement {
    /// 🔐 Rechecks the same issued read and stable original preview.
    pub fn matches(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->bool{
        self.settled&&!self.closed&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.lease()==Some(self.lease)&&read.matches(generation,revision,owner)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot&&std::ptr::from_ref(preview) as usize==self.preview
    }
    /// 🔗 Checks the expression and rectangle used to issue this placement.
    pub fn matches_destination(&self, destination: &RangeDestination) -> bool {
        self.settled && !self.closed && destination.settled
            && self.lease == destination.lease && self.snapshot == destination.snapshot
            && self.preview == destination.preview && self.formula == destination.formula
            && self.bounds == destination.bounds && self.expression == destination.expression
    }

    /// 📏 Quotes return of the certified placement.
    pub fn close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the placement on its exact original retirement source.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("range placement retirement source changed").into())}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mut value=output.take().expect("placement checked");value.closed=true;drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
