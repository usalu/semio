//! 📨 Original-source ingress for a validated numeric program.
use super::{parser::NumericInstruction,parser_owner::NumericParserOwner};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};

/// 📦 Owns a validated postfix program while an evaluator admits one instruction at a time.
pub struct NumericProgramIngress{binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,settled:bool,closing:bool,program:Option<Vec<NumericInstruction>>,next:usize}
impl Drop for NumericProgramIngress{fn drop(&mut self){assert!(std::thread::panicking()||self.program.is_none(),"numeric program needs paid retirement");}}
impl NumericProgramIngress{
    /// 📏 Quotes creation of the empty source-bound ingress.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds empty ingress metadata to the original current Store read.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !read.matches_turn(cx)||!read.matches(generation,revision,owner)||output.is_some(){return Err(ValueError::invariant("numeric ingress source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("numeric ingress lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,settled:false,closing:false,program:None,next:0});});
        if matches!(result,Ok(true)){output.as_mut().expect("numeric ingress").settled=true;}result
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool{self.settled&&!self.closing&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.lease()==Some(self.lease)&&read.matches(generation,revision,owner)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot}
    fn close_source(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{cx.original_retirement_active()&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.has_read()&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot}
    /// 📏 Quotes the parser's fully validated program transfer.
    pub fn capture_demand()->RetirementDemand{NumericParserOwner::output_demand()}
    /// 📥 Captures only the fully validated program from its authenticated parser owner.
    pub fn capture(&mut self,parser:&mut NumericParserOwner,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.current(read,generation,revision,owner,cx)||self.program.is_some(){return Err(ValueError::invariant("numeric ingress capture changed").into());}
        parser.take_program(read,generation,revision,owner,&mut self.program,&mut self.settled,cx)
    }
    pub(super) fn evaluator_current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool{self.current(read,generation,revision,owner,cx)}
    pub(super) fn evaluator_count(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<usize,ValueError>{
        if !self.current(read,generation,revision,owner,cx)||self.next!=0{return Err(ValueError::invariant("numeric evaluator ingress changed"));}
        Ok(self.program.as_ref().ok_or_else(||ValueError::invariant("numeric program absent"))?.len())
    }
    /// 📏 Quotes one instruction and its paid cursor movement.
    pub fn next_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<NumericInstruction>>()+size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📤 Transfers one immutable postfix instruction in order under original authority.
    pub fn next(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<NumericInstruction>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.current(read,generation,revision,owner,cx)||output.is_some(){return Err(ValueError::invariant("numeric ingress output changed").into());}
        let program=self.program.as_ref().ok_or_else(||ValueError::invariant("numeric program absent"))?;
        let Some(instruction)=program.get(self.next).copied() else{return Ok(false);};
        let demand=Self::next_demand();let result=crate::array_input::paid_input_step(cx,demand,1,||{self.settled=false;*output=Some(instruction);self.next+=1;});
        if matches!(result,Ok(true)){self.settled=true;}result
    }
    /// ✅ Reports that all validated instructions have been delivered.
    pub fn complete(&self)->bool{self.program.as_ref().is_some_and(|program|self.next==program.len())}
    /// 📏 Quotes sealing, one item retirement, or backing release.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.closing{return Ok(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()});}
        let Some(program)=self.program.as_ref() else{return Ok(RetirementDemand::default());};
        if !program.is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Vec<NumericInstruction>>()+size_of::<NumericInstruction>(),depth:1,..Default::default()});}
        let release_bytes=program.capacity().checked_mul(size_of::<NumericInstruction>()).ok_or_else(||ValueError::invariant("numeric ingress extent overflow"))?;
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<NumericInstruction>>>(),release_bytes,depth:1,..Default::default()})
    }
    /// ♻️ Seals, removes one instruction, or releases the original backing per turn.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.close_source(read,cx){return Err(ValueError::invariant("numeric ingress close source changed").into());}
        if self.closing&&self.program.is_none(){return Ok(true);}let demand=self.close_demand()?;
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !self.closing{self.closing=true;}else if self.program.as_ref().is_some_and(|program|!program.is_empty()){self.program.as_mut().expect("program").pop();}else{drop(self.program.take());}
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.closing&&self.program.is_none())
    }
    /// 📏 Quotes removal of empty ingress metadata.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Releases empty ingress on its original retirement source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(ingress)=output.as_ref() else{return Ok(true);};if !ingress.close_source(read,cx)||!ingress.closing||ingress.program.is_some(){return Err(ValueError::invariant("numeric ingress retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}drop(output.take());
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
