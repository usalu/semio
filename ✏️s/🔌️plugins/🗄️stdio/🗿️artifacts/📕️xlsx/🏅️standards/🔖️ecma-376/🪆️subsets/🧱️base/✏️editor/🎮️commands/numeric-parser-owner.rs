//! 🧮 Original-source custody for a bounded numeric postfix parser.
use super::{NumericPreview,lexer::LexerStatus,parser::{NumericInstruction,NumericParser,ParseOperator,ParseStatus}};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};

/// 🚦 The partial program is private until Ready.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NumericCompileStatus{Progress,Ready,NeedGeneral,Invalid,Taken,Closed}
/// 🧷 Holds the exact lexer, parser, and separately admitted operator and program storage.
pub struct NumericParserOwner{
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,settled:bool,
    preview:Option<NumericPreview>,parser:NumericParser,operators:Vec<ParseOperator>,program:Vec<NumericInstruction>,
    lexical:Option<Result<LexerStatus,&'static str>>,instruction:Option<NumericInstruction>,phase:u8,
}
impl Drop for NumericParserOwner{
    fn drop(&mut self){assert!(std::thread::panicking()||self.preview.is_none()&&self.operators.capacity()==0&&self.program.capacity()==0,"numeric parser requires paid retirement");}
}
impl NumericParserOwner{
    /// 📏 Quotes fixed owner transfer; the two empty vectors must already be paid by the caller.
    pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<NumericPreview>>()+size_of::<Option<Vec<ParseOperator>>>()+size_of::<Option<Vec<NumericInstruction>>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Takes one pristine original lexer and its already admitted, empty storage.
    pub(super) fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&mut Option<NumericPreview>,operators:&mut Option<Vec<ParseOperator>>,program:&mut Option<Vec<NumericInstruction>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let source=preview.as_ref().ok_or_else(||ValueError::invariant("numeric preview absent"))?;
        let len=source.parser_source(read,generation,revision,owner,cx)?;
        let ops=operators.as_ref().ok_or_else(||ValueError::invariant("numeric operator storage absent"))?;
        let code=program.as_ref().ok_or_else(||ValueError::invariant("numeric program storage absent"))?;
        if !source.parser_startable()||!ops.is_empty()||!code.is_empty()||ops.capacity()<len||code.capacity()<len||output.is_some(){return Err(ValueError::invariant("numeric parser storage or source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("numeric source lease absent"))?;
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::receive_demand(),1,||{
            *output=Some(Self{binding,lease,snapshot,settled:false,preview:preview.take(),parser:NumericParser::default(),operators:operators.take().expect("checked operators"),program:program.take().expect("checked program"),lexical:None,instruction:None,phase:0});
        });
        if matches!(result,Ok(true)){output.as_mut().expect("numeric owner").settled=true;}result
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||!read.matches_turn(cx)||!read.matches(generation,revision,owner)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot{return Err(ValueError::invariant("numeric parser original source changed"));}
        self.preview.as_ref().ok_or_else(||ValueError::invariant("numeric preview absent"))?.parser_source(read,generation,revision,owner,cx)?;
        Ok(())
    }
    fn close_source(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{cx.original_retirement_active()&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.has_read()&&read.lease()==Some(self.lease)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot}
    /// 📍 Reports the private compiler result without exposing partial instructions.
    pub fn status(&self)->NumericCompileStatus{match self.phase{3=>NumericCompileStatus::Ready,4=>NumericCompileStatus::NeedGeneral,5=>NumericCompileStatus::Invalid,6=>NumericCompileStatus::Taken,7|8=>NumericCompileStatus::Closed,_=>NumericCompileStatus::Progress}}
    /// 📏 Quotes the next lexer, parser, token or instruction operation.
    pub fn demand(&self)->RetirementDemand{
        if self.phase==1&&self.lexical.is_none(){return NumericPreview::step_demand();}
        RetirementDemand{copy_bytes:size_of::<NumericParser>()+size_of::<Option<Result<LexerStatus,&'static str>>>()+size_of::<Option<NumericInstruction>>()+size_of::<Vec<ParseOperator>>()+size_of::<Vec<NumericInstruction>>()+size_of::<ParseOperator>()+size_of::<NumericInstruction>()+size_of::<u8>()+size_of::<bool>(),depth:1,..Default::default()}
    }
    /// ⏭️ Advances one original lexer or parser action on the same issued formula.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,generation,revision,owner,cx)?;
        if self.phase>=3&&self.phase!=9{return Ok(false);}
        if self.phase==1&&self.lexical.is_none(){return self.preview.as_mut().ok_or_else(||ValueError::invariant("numeric preview absent"))?.step(read,generation,revision,owner,&mut self.lexical,cx);}
        let demand=self.demand();let mut failure=None;
        let result=crate::array_input::paid_input_step(cx,demand,1,||{
            self.settled=false;
            match self.phase{
                0=>match self.parser.advance(&mut self.operators,1){
                    Ok((_,ParseStatus::NeedToken))=>self.phase=1,
                    Ok((_,ParseStatus::Instruction(instruction)))=>{self.instruction=Some(instruction);self.phase=9;},
                    Ok((_,ParseStatus::Complete))=>self.phase=3,Ok((_,ParseStatus::Invalid))=>self.phase=5,
                    Ok((_,ParseStatus::NeedOperators(_)))=>failure=Some("numeric admitted operator bound exceeded"),
                    Ok((_,ParseStatus::Progress))=>{},Err(reason)=>failure=Some(reason),
                },
                1=>match self.lexical.take(){
                    Some(Ok(LexerStatus::Progress))=>self.phase=1,
                    Some(Ok(LexerStatus::Token(token)))=>match self.parser.offer(token,1){Ok(_)=>self.phase=0,Err(reason)=>failure=Some(reason)},
                    Some(Ok(LexerStatus::Complete))=>match self.parser.end(1){Ok(_)=>self.phase=0,Err(reason)=>failure=Some(reason)},
                    Some(Ok(LexerStatus::NeedGeneral))=>self.phase=4,Some(Ok(LexerStatus::Invalid))=>self.phase=5,
                    Some(Err(reason))=>failure=Some(reason),None=>failure=Some("numeric lexical result absent"),
                },
                9=>{if self.program.len()==self.program.capacity(){failure=Some("numeric admitted program bound exceeded");}else if let Some(instruction)=self.instruction.take(){self.program.push(instruction);self.phase=0;}else{failure=Some("numeric instruction absent");}},
                _=>failure=Some("numeric parser phase changed"),
            }
        });
        if matches!(result,Ok(true)){self.settled=true;}
        if let Some(reason)=failure{return Err(ValueError::invariant(reason).into());}result
    }
    /// 📏 Quotes transfer of a fully validated, privately retained program.
    pub fn output_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Vec<NumericInstruction>>>()+size_of::<u8>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// 📤 Transfers a completed program; its recipient assumes its paid storage.
    pub(super) fn take_program(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Vec<NumericInstruction>>,receiver_settled:&mut bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(read,generation,revision,owner,cx)?;if self.phase!=3||output.is_some()||!*receiver_settled{return Err(ValueError::invariant("numeric program not ready").into());}
        let result=crate::array_input::paid_input_step(cx,Self::output_demand(),1,||{self.settled=false;*receiver_settled=false;*output=Some(std::mem::take(&mut self.program));self.phase=6;});
        if matches!(result,Ok(true)){self.settled=true;*receiver_settled=true;}result
    }
    /// 📏 Quotes the paid transition into retirement.
    pub fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<u8>()+size_of::<Option<Result<LexerStatus,&'static str>>>()+size_of::<Option<NumericInstruction>>(),depth:1,..Default::default()}}
    /// 🛑 Seals the compiler under its original source, including stale issuer.
    pub fn begin_close(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.close_source(read,cx){return Err(ValueError::invariant("numeric parser close source changed").into());}if self.phase>=7&&self.phase!=9{return Ok(true);}
        let demand=Self::begin_close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.phase=7;self.lexical=None;self.instruction=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.phase==7)
    }
    /// 📏 Quotes one item retirement, one backing release, or original preview return.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.phase!=7{return Err(ValueError::invariant("numeric parser not closing"));}
        let (copy,release)=if !self.program.is_empty(){(size_of::<NumericInstruction>()+size_of::<Vec<NumericInstruction>>(),0)}
        else if !self.operators.is_empty(){(size_of::<ParseOperator>()+size_of::<Vec<ParseOperator>>(),0)}
        else if self.program.capacity()!=0{(size_of::<Vec<NumericInstruction>>(),self.program.capacity().checked_mul(size_of::<NumericInstruction>()).ok_or_else(||ValueError::invariant("numeric program capacity overflow"))?)}
        else if self.operators.capacity()!=0{(size_of::<Vec<ParseOperator>>(),self.operators.capacity().checked_mul(size_of::<ParseOperator>()).ok_or_else(||ValueError::invariant("numeric operator capacity overflow"))?)}
        else if self.preview.is_some(){(2*size_of::<Option<NumericPreview>>()+size_of::<u8>(),0)}else{return Ok(RetirementDemand::default());};
        Ok(RetirementDemand{copy_bytes:copy,release_bytes:release,depth:1,..Default::default()})
    }
    /// 📏 Quotes release of the empty resident parser owner.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Releases empty parser metadata under the original retirement source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(owner)=output.as_ref() else{return Ok(true);};
        if !owner.close_source(read,cx)||owner.phase!=8{return Err(ValueError::invariant("numeric parser owner retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            drop(output.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
    /// ♻️ Returns one item or allocation, then hands back the exact original preview.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,output:&mut Option<NumericPreview>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.close_source(read,cx){return Err(ValueError::invariant("numeric parser close source changed").into());}if self.phase==8{return Ok(true);}let demand=self.close_demand()?;
        if self.preview.is_some()&&self.program.capacity()==0&&self.operators.capacity()==0&&output.is_some(){return Err(ValueError::invariant("numeric preview output occupied").into());}
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !self.program.is_empty(){self.program.pop();}else if !self.operators.is_empty(){self.operators.pop();}
            else if self.program.capacity()!=0{self.program=Vec::new();}else if self.operators.capacity()!=0{self.operators=Vec::new();}
            else{*output=self.preview.take();self.phase=8;}
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.phase==8)
    }
}
