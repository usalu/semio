//! 💾 Funded empty storage for a source-bound numeric parser.
use super::{NumericPreview,parser::{NumericInstruction,ParseOperator},parser_owner::NumericParserOwner};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};

/// 📦 Owns both actual allocations until parser publication or paid cancellation.
pub struct NumericParserStorage{
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,formula:(usize,usize),settled:bool,failed:bool,
    operators:Option<Vec<ParseOperator>>,program:Option<Vec<NumericInstruction>>,
}
impl Drop for NumericParserStorage{fn drop(&mut self){assert!(std::thread::panicking()||self.operators.is_none()&&self.program.is_none(),"numeric parser storage needs paid return");}}
impl NumericParserStorage{
    /// 📏 Quotes creation of an empty source-bound storage owner.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the exact pristine preview and original Store read without allocating a vector.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let formula=preview.parser_identity(read,generation,revision,owner,cx)?;
        if !preview.parser_startable()||output.is_some(){return Err(ValueError::invariant("numeric storage source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("numeric storage lease absent"))?;
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,formula,settled:false,failed:false,operators:None,program:None});});
        if matches!(result,Ok(true)){output.as_mut().expect("numeric storage").settled=true;}result
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||self.failed||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||!read.matches_turn(cx)||!read.matches(generation,revision,owner)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||!preview.parser_startable()||preview.parser_identity(read,generation,revision,owner,cx)?!=self.formula{return Err(ValueError::invariant("numeric storage original source changed"));}Ok(())
    }
    fn close_source(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{cx.original_retirement_active()&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.has_read()&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot}
    fn allocation_demand<T>(&self)->Result<RetirementDemand,ValueError>{
        let capacity_bytes=self.formula.1.max(1).checked_mul(size_of::<T>()).ok_or_else(||ValueError::invariant("numeric storage extent overflow"))?;
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<T>>>()+2*size_of::<bool>(),capacity_bytes,depth:1,..Default::default()})
    }
    /// 📏 Quotes the next empty vector allocation or parser publication.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.failed{return Err(ValueError::invariant("numeric storage needs cancellation"));}
        if self.operators.is_none(){self.allocation_demand::<ParseOperator>()}else if self.program.is_none(){self.allocation_demand::<NumericInstruction>()}else{Ok(NumericParserOwner::receive_demand())}
    }
    pub(super) fn allocate<T>(slot:&mut Option<Vec<T>>,failed:&mut bool,settled:&mut bool,target:usize,demand:RetirementDemand,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if slot.is_some()||effect.actual().is_some(){return Err(ValueError::invariant("numeric allocation marker occupied"));}
        if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
        *settled=false;*effect.actual()=Some(0);let mut next=Vec::<T>::new();let allocation=next.try_reserve_exact(target);
        let actual=next.capacity().checked_mul(size_of::<T>()).ok_or_else(||ValueError::invariant("numeric actual allocation overflow"))?;
        *effect.actual()=Some(actual);let bad=allocation.is_err()||actual>demand.capacity_bytes||next.capacity()<target;
        if actual!=0{*slot=Some(next);}*failed=bad;
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:actual,..Default::default()};
        if bad{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"numeric storage allocation refused").with_retained_progress(progress));}
        Ok(RetainedCloneStep::Complete(progress))
    }
    /// 💾 Allocates one actual empty backing under the original effect and marker.
    pub fn allocate_step(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,generation,revision,owner,preview,cx)?;
        if self.operators.is_some()&&self.program.is_some(){return Ok(true);}
        let demand=self.demand()?;if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();let target=self.formula.1.max(1);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{
            if self.operators.is_none(){Self::allocate(&mut self.operators,&mut self.failed,&mut self.settled,target,demand,effect)}else{Self::allocate(&mut self.program,&mut self.failed,&mut self.settled,target,demand,effect)}
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(self.operators.is_some()&&self.program.is_some())
    }
    /// 📤 Transfers both funded buffers and the same preview into the parser owner.
    pub fn publish(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&mut Option<NumericPreview>,output:&mut Option<NumericParserOwner>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let current=preview.as_ref().ok_or_else(||ValueError::invariant("numeric preview absent"))?;self.current(read,generation,revision,owner,current,cx)?;
        NumericParserOwner::receive(read,generation,revision,owner,preview,&mut self.operators,&mut self.program,output,cx)
    }
    /// 📏 Quotes release of one privately retained allocation.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        let (copy,release)=if let Some(value)=self.program.as_ref(){(size_of::<Option<Vec<NumericInstruction>>>(),value.capacity().checked_mul(size_of::<NumericInstruction>()))}
        else if let Some(value)=self.operators.as_ref(){(size_of::<Option<Vec<ParseOperator>>>(),value.capacity().checked_mul(size_of::<ParseOperator>()))}
        else{return Ok(RetirementDemand::default());};
        Ok(RetirementDemand{copy_bytes:copy,release_bytes:release.ok_or_else(||ValueError::invariant("numeric storage release overflow"))?,depth:1,..Default::default()})
    }
    /// ♻️ Releases one retained backing on the original stale-safe retirement source.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.close_source(read,cx){return Err(ValueError::invariant("numeric storage close source changed").into());}
        if self.is_empty(){return Ok(true);}let demand=self.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if self.program.is_some(){drop(self.program.take());}else{drop(self.operators.take());}
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.is_empty())
    }
    /// ✅ Reports that no allocation remains in this owner.
    pub fn is_empty(&self)->bool{self.operators.is_none()&&self.program.is_none()}
    /// 📏 Quotes removal of empty storage metadata.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Retires an empty owner on its original source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(storage)=output.as_ref() else{return Ok(true);};if !storage.close_source(read,cx)||!storage.is_empty(){return Err(ValueError::invariant("numeric storage retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}drop(output.take());
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
