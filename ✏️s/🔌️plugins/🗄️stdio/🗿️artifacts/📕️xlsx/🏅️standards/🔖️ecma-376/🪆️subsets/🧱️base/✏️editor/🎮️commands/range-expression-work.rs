//! 📐 Original-turn custody for bounded range recognition.
use super::{range_expression::{RangeExpressionScanner,RangeExpressionStatus},NumericPreview};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};

/// 🧷 Holds the scanner with its original preview, lease, and issued turn.
pub struct RangeExpressionWork { binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,formula:(usize,usize),settled:bool,scanner:RangeExpressionScanner,status:RangeExpressionStatus }

impl RangeExpressionWork {
    /// 📏 Quotes fixed source-bound work admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds a pristine original preview without copying its formula.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let formula=preview.parser_identity(read,generation,revision,owner,cx)?;
        if !preview.parser_startable()||output.is_some(){return Err(ValueError::invariant("range expression source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("range expression lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,formula,settled:false,scanner:RangeExpressionScanner::new(),status:RangeExpressionStatus::Progress});});
        if matches!(result,Ok(true)){output.as_mut().expect("range expression cursor").settled=true;}result
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||!self.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(self.lease)||!read.matches(generation,revision,owner)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||!preview.parser_startable()||preview.parser_identity(read,generation,revision,owner,cx)?!=self.formula{return Err(ValueError::invariant("range expression original source changed"));}Ok(())
    }
    /// 📍 Returns a result only for the same authenticated original source.
    pub fn status(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<RangeExpressionStatus,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,generation,revision,owner,preview,cx)?;Ok(self.status)
    }
    /// 📏 Quotes one scanner action and its private result.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<RangeExpressionScanner>()+size_of::<RangeExpressionStatus>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Rechecks the original source before one funded scanner action.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,generation,revision,owner,preview,cx)?;
        if !matches!(self.status,RangeExpressionStatus::Progress){return Ok(false);}
        let formula=preview.reference_formula(read,generation,revision,owner,cx)?;let mut error=None;
        let result=crate::array_input::paid_input_step(cx,Self::demand(),1,||{self.settled=false;match self.scanner.advance(formula,1){Ok((_,status))=>self.status=status,Err(reason)=>error=Some(reason)};});
        if matches!(result,Ok(true)){self.settled=true;}let performed=result?;if let Some(reason)=error{return Err(ValueError::invariant(reason).into());}Ok(performed)
    }
    /// 📏 Quotes retirement of the allocation-free owner.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns scanner state only on its original stale-safe source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(cursor)=output.as_ref() else{return Ok(true);};
        if !cx.original_retirement_active()||!cursor.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(cursor.lease)||std::ptr::from_ref(read.snapshot()) as usize!=cursor.snapshot{return Err(ValueError::invariant("range expression retirement source changed").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}*output=None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
