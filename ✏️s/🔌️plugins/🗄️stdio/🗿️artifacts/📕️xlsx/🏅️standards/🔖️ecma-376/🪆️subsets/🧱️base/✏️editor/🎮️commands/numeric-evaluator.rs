//! 🧮 Original-source funded numeric postfix evaluation.
use super::{parser::{NumericInstruction,NumericValue},parser_storage::NumericParserStorage,program_ingress::NumericProgramIngress};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_calculation::{NumericScalar,NumericScalarFailure,numeric_scalar_binary,numeric_scalar_unary};
use std::{mem::size_of,sync::Arc};

/// 🚦 Preserves the calculator's exact numeric value or failure.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum NumericEvaluationStatus{Progress,Value(NumericValue),Failure(NumericScalarFailure)}
/// 🔎 Describes the already located direct-reference source.
#[derive(Clone,Copy)]
pub enum NumericDirectSource<'a>{
    Missing(&'a super::numeric_reference::lookup::ReferenceLookup),
    Cell(&'a super::numeric_reference::lookup::ReferenceLookup,&'a super::numeric_reference::lookup::ReferenceLiteralCursor),
}
impl NumericDirectSource<'_>{
    fn resolve(self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&super::NumericPreview,reference:&super::numeric_reference::ReferenceCursor,membership:&crate::retained_source::reference_membership::ReferenceMembership,cx:&StepContext<'_>)->Result<Option<super::numeric_reference::lookup::AuthenticatedReferenceLiteral>,ValueError>{
        match self{
            Self::Missing(lookup)=>lookup.resolved_missing(read,generation,revision,owner,preview,reference,membership,cx),
            Self::Cell(lookup,literal)=>literal.resolved(read,generation,revision,owner,preview,reference,lookup,membership,cx),
        }
    }
}
/// 📦 Owns validated ingress, one pending instruction and its separately funded value stack.
pub struct NumericEvaluator{
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,settled:bool,failed:bool,closing:bool,
    ingress:Option<NumericProgramIngress>,stack:Option<Vec<NumericValue>>,instruction:Option<NumericInstruction>,
    target:usize,result:Option<Result<NumericValue,NumericScalarFailure>>,
}
impl Drop for NumericEvaluator{fn drop(&mut self){assert!(std::thread::panicking()||self.ingress.is_none()&&self.stack.is_none(),"numeric evaluator needs paid retirement");}}
fn scalar(value:NumericValue)->NumericScalar{match value{NumericValue::Number(value)=>NumericScalar::Number(value),NumericValue::Boolean(value)=>NumericScalar::Boolean(value),NumericValue::Empty=>NumericScalar::Empty}}
impl NumericEvaluator{
    /// 📏 Quotes transfer of the exact validated program ingress.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<NumericProgramIngress>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Takes one pristine validated program without allocating its stack.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,ingress:&mut Option<NumericProgramIngress>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let count=ingress.as_ref().ok_or_else(||ValueError::invariant("numeric ingress absent"))?.evaluator_count(read,generation,revision,owner,cx)?;
        if output.is_some(){return Err(ValueError::invariant("numeric evaluator output occupied").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("numeric evaluator lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,settled:false,failed:false,closing:false,ingress:ingress.take(),stack:None,instruction:None,target:count.max(1),result:None});});
        if matches!(result,Ok(true)){output.as_mut().expect("numeric evaluator").settled=true;}result
    }
    /// 📏 Quotes a direct-reference evaluation owner and its settled result.
    pub fn direct_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Admits the exact authenticated reference result under the original Store turn.
    pub fn receive_direct(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&super::NumericPreview,reference:&super::numeric_reference::ReferenceCursor,membership:&crate::retained_source::reference_membership::ReferenceMembership,source:NumericDirectSource<'_>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("numeric direct output occupied").into())}
        if source.resolve(read,generation,revision,owner,preview,reference,membership,cx)?.is_none(){return Ok(false)}
        let lease=read.lease().ok_or_else(||ValueError::invariant("numeric direct lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let demand=Self::direct_birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let Some(answer)=source.resolve(read,generation,revision,owner,preview,reference,membership,cx)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};
            let value=match answer.evaluation(){NumericEvaluationStatus::Value(value)=>Ok(value),NumericEvaluationStatus::Failure(error)=>Err(error),NumericEvaluationStatus::Progress=>return Err(ValueError::invariant("numeric direct answer is incomplete"))};
            *output=Some(Self{binding,lease,snapshot,settled:false,failed:false,closing:false,ingress:None,stack:None,instruction:None,target:0,result:Some(value)});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(evaluator)=output.as_mut(){evaluator.settled=true}Ok(output.is_some())
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool{
        self.settled&&!self.failed&&!self.closing&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.lease()==Some(self.lease)&&read.matches(generation,revision,owner)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot&&(self.ingress.as_ref().is_some_and(|ingress|ingress.evaluator_current(read,generation,revision,owner,cx))||self.ingress.is_none()&&self.result.is_some())
    }
    fn close_source(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{cx.original_retirement_active()&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.has_read()&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot}
    /// 📍 Reports the actual calculator result without moving retained state.
    pub fn status(&self)->NumericEvaluationStatus{if !self.settled{return NumericEvaluationStatus::Progress;}match self.result{None=>NumericEvaluationStatus::Progress,Some(Ok(value))=>NumericEvaluationStatus::Value(value),Some(Err(error))=>NumericEvaluationStatus::Failure(error)}}
    /// 🔐 Reads an answer only while its original Store source remains current.
    pub fn status_on(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<NumericEvaluationStatus,ValueError>{
        if !self.current(read,generation,revision,owner,cx){return Err(ValueError::invariant("numeric evaluation source changed"))}
        Ok(self.status())
    }
    /// 📏 Quotes stack allocation, instruction delivery or one arithmetic operation.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.failed||self.closing{return Err(ValueError::invariant("numeric evaluator needs retirement"));}
        if self.result.is_some(){return Ok(RetirementDemand::default());}
        if self.stack.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<NumericValue>>>()+2*size_of::<bool>(),capacity_bytes:self.target.checked_mul(size_of::<NumericValue>()).ok_or_else(||ValueError::invariant("numeric stack extent overflow"))?,depth:1,..Default::default()});}
        if self.instruction.is_none()&&!self.ingress.as_ref().ok_or_else(||ValueError::invariant("numeric ingress absent"))?.complete(){return Ok(NumericProgramIngress::next_demand());}
        Ok(RetirementDemand{copy_bytes:size_of::<Vec<NumericValue>>()+3*size_of::<NumericValue>()+size_of::<Option<NumericInstruction>>()+size_of::<Option<Result<NumericValue,NumericScalarFailure>>>()+size_of::<bool>(),depth:1,..Default::default()})
    }
    /// ⏭️ Advances one original allocation, instruction transfer or scalar calculation.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.current(read,generation,revision,owner,cx){return Err(ValueError::invariant("numeric evaluator source changed").into());}
        if self.result.is_some(){return Ok(false);}let demand=self.demand()?;
        if self.stack.is_none(){
            if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
            let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|NumericParserStorage::allocate(&mut self.stack,&mut self.failed,&mut self.settled,self.target,demand,effect))? else{return Ok(false);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;return Ok(self.stack.is_some());
        }
        if self.instruction.is_none()&&!self.ingress.as_ref().expect("checked ingress").complete(){
            return self.ingress.as_mut().expect("checked ingress").next(read,generation,revision,owner,&mut self.instruction,cx);
        }
        let stack=self.stack.as_ref().expect("checked stack");
        match self.instruction{
            Some(NumericInstruction::Push(_)) if stack.len()==stack.capacity()=>return Err(ValueError::invariant("numeric stack capacity exceeded").into()),
            Some(NumericInstruction::Binary(_)) if stack.len()<2=>return Err(ValueError::invariant("numeric stack underflow").into()),
            Some(NumericInstruction::Negate|NumericInstruction::Percent) if stack.is_empty()=>return Err(ValueError::invariant("numeric stack underflow").into()),
            None if stack.len()!=1=>return Err(ValueError::invariant("numeric result stack changed").into()),_=>{}
        }
        let result=crate::array_input::paid_input_step(cx,demand,1,||{
            self.settled=false;let stack=self.stack.as_mut().expect("checked stack");
            match self.instruction.take(){
                Some(NumericInstruction::Push(value))=>stack.push(value),
                Some(NumericInstruction::Binary(operator))=>{let right=stack.pop().expect("checked right");let left=stack.pop().expect("checked left");match numeric_scalar_binary(operator,scalar(left),scalar(right)){Ok(value)=>stack.push(NumericValue::Number(value)),Err(error)=>self.result=Some(Err(error))}},
                Some(NumericInstruction::Negate)=>{let value=stack.pop().expect("checked value");match numeric_scalar_unary(false,scalar(value)){Ok(value)=>stack.push(NumericValue::Number(value)),Err(error)=>self.result=Some(Err(error))}},
                Some(NumericInstruction::Percent)=>{let value=stack.pop().expect("checked value");match numeric_scalar_unary(true,scalar(value)){Ok(value)=>stack.push(NumericValue::Number(value)),Err(error)=>self.result=Some(Err(error))}},
                None=>self.result=Some(Ok(stack[0])),
            }
        });if matches!(result,Ok(true)){self.settled=true;}result
    }
    /// 📏 Quotes one sealing, stack item, backing release or ingress return.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.closing{return Ok(RetirementDemand{copy_bytes:size_of::<bool>()+size_of::<Option<NumericInstruction>>(),depth:1,..Default::default()});}
        if let Some(stack)=self.stack.as_ref(){
            if !stack.is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Vec<NumericValue>>()+size_of::<NumericValue>(),depth:1,..Default::default()});}
            return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<NumericValue>>>(),release_bytes:stack.capacity().checked_mul(size_of::<NumericValue>()).ok_or_else(||ValueError::invariant("numeric stack release overflow"))?,depth:1,..Default::default()});
        }
        if self.ingress.is_some(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<NumericProgramIngress>>(),depth:1,..Default::default()});}
        Ok(RetirementDemand::default())
    }
    /// ♻️ Returns one bounded item, allocation or the exact ingress on original retirement.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,output:&mut Option<NumericProgramIngress>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.close_source(read,cx){return Err(ValueError::invariant("numeric evaluator close source changed").into());}
        if self.closing&&self.stack.is_none()&&self.ingress.is_none(){return Ok(true);}
        if self.closing&&self.stack.is_none()&&self.ingress.is_some()&&output.is_some(){return Err(ValueError::invariant("numeric ingress output occupied").into());}
        let demand=self.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !self.closing{self.closing=true;self.instruction=None;}else if self.stack.as_ref().is_some_and(|stack|!stack.is_empty()){self.stack.as_mut().expect("stack").pop();}
            else if self.stack.is_some(){drop(self.stack.take());}else{*output=self.ingress.take();}
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.closing&&self.stack.is_none()&&self.ingress.is_none())
    }
    /// ✅ Reports completion of original owner retirement.
    pub fn terminal_is_empty(&self)->bool{self.closing&&self.stack.is_none()&&self.ingress.is_none()}
    /// 📏 Quotes release of empty evaluator metadata.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Releases empty evaluator metadata on its original retirement source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(evaluator)=output.as_ref() else{return Ok(true);};if !evaluator.close_source(read,cx)||!evaluator.closing||evaluator.stack.is_some()||evaluator.ingress.is_some(){return Err(ValueError::invariant("numeric evaluator retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}drop(output.take());
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
