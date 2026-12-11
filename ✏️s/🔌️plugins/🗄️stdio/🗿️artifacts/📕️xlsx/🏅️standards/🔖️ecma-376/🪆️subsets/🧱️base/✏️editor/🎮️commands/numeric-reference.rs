//! 🔎 Original-source recognition of a single A1 reference.
use super::NumericPreview;
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};

/// 🚦 Non-reference formulas remain with the general formula path.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenceStatus{Progress,Reference{row:u32,col:u32,absolute_row:bool,absolute_col:bool},General}
/// 🧷 Retains scalar scan state tied to one immutable original formula.
pub struct ReferenceCursor{binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,formula:(usize,usize),settled:bool,offset:usize,column:u32,row:u32,absolute_row:bool,absolute_col:bool,phase:u8,status:ReferenceStatus}
impl ReferenceCursor{
    /// 📏 Quotes fixed source-bound cursor admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds a pristine original preview without cloning its formula.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let formula=preview.parser_identity(read,generation,revision,owner,cx)?;
        if !preview.parser_startable()||output.is_some(){return Err(ValueError::invariant("reference source changed").into());}
        let lease=read.lease().ok_or_else(||ValueError::invariant("reference lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,formula,settled:false,offset:0,column:0,row:0,absolute_row:false,absolute_col:false,phase:0,status:ReferenceStatus::Progress});});
        if matches!(result,Ok(true)){output.as_mut().expect("reference cursor").settled=true;}result
    }
    /// 📐 Admits one coordinate only from a completed range on this original source.
    pub fn receive_range_item(range:&super::range_expression_work::RangeExpressionWork,index:u64,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        use super::range_expression::RangeExpressionStatus;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let RangeExpressionStatus::Complete(expression)=range.status(read,generation,revision,owner,preview,cx)? else{return Err(ValueError::invariant("range reference expression incomplete").into())};
        let (row,col)=expression.coordinate(index).ok_or_else(||ValueError::invariant("range reference index outside expression"))?;
        if !preview.parser_startable()||output.is_some(){return Err(ValueError::invariant("range reference source changed").into())}
        let formula=preview.parser_identity(read,generation,revision,owner,cx)?;
        let lease=read.lease().ok_or_else(||ValueError::invariant("range reference lease absent"))?;
        let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{
            *output=Some(Self{binding,lease,snapshot,formula,settled:false,offset:0,column:0,row,absolute_row:false,absolute_col:false,phase:0,status:ReferenceStatus::Reference{row,col,absolute_row:false,absolute_col:false}});
        });
        if matches!(result,Ok(true)){output.as_mut().expect("range reference cursor").settled=true}result
    }
    /// 📍 Borrows the settled recognition result.
    pub fn status(&self)->ReferenceStatus{if self.settled{self.status}else{ReferenceStatus::Progress}}
    /// 📏 Quotes one Unicode scalar or terminal decision.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<usize>()+2*size_of::<u32>()+size_of::<u8>()+size_of::<ReferenceStatus>()+3*size_of::<bool>(),depth:1,..Default::default()}}
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<(),ValueError>{
        if !self.settled||!self.binding.matches(cx)||!read.matches_turn(cx)||read.lease()!=Some(self.lease)||!read.matches(generation,revision,owner)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||!preview.parser_startable()||preview.parser_identity(read,generation,revision,owner,cx)?!=self.formula{return Err(ValueError::invariant("reference original source changed"));}Ok(())
    }
    fn one(&mut self,formula:&str){
        let Some(tail)=formula.get(self.offset..) else{self.status=ReferenceStatus::General;return;};
        let Some(ch)=tail.chars().next() else{
            self.status=if matches!(self.phase,3|4)&&self.column>0&&self.row>0{ReferenceStatus::Reference{row:self.row,col:self.column-1,absolute_row:self.absolute_row,absolute_col:self.absolute_col}}else{ReferenceStatus::General};return;
        };
        self.offset+=ch.len_utf8();
        match self.phase{
            0 if ch.is_whitespace()=>{},
            0 if ch=='$'=>{self.absolute_col=true;self.phase=1;},
            0|1 if ch.is_ascii_alphabetic()=>{let value=u32::from(ch.to_ascii_uppercase() as u8-b'A'+1);self.column=self.column.saturating_mul(26).saturating_add(value);self.phase=1;if self.column>16_384{self.status=ReferenceStatus::General;}},
            1 if ch=='$'&&self.column>0=>{self.absolute_row=true;self.phase=2;},
            1|2 if ch.is_ascii_digit()&&self.column>0=>{self.row=u32::from(ch as u8-b'0');self.phase=3;},
            3 if ch.is_ascii_digit()=>{self.row=self.row.saturating_mul(10).saturating_add(u32::from(ch as u8-b'0'));if self.row>1_048_576{self.status=ReferenceStatus::General;}},
            3|4 if ch.is_whitespace()&&self.row>0=>self.phase=4,
            _=>self.status=ReferenceStatus::General,
        }
    }
    /// ⏭️ Examines one scalar while rechecking the same Store and formula identity.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(read,generation,revision,owner,preview,cx)?;
        if self.status!=ReferenceStatus::Progress{return Ok(false);}
        let formula=preview.reference_formula(read,generation,revision,owner,cx)?;
        let result=crate::array_input::paid_input_step(cx,Self::demand(),1,||{self.settled=false;self.one(formula);});
        if matches!(result,Ok(true)){self.settled=true;}result
    }
    /// 🎟️ Starts array-membership discovery for this exact recognized reference.
    pub fn receive_membership(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<crate::retained_source::reference_membership::ReferenceMembership>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(read,generation,revision,owner,preview,cx)?;
        let ReferenceStatus::Reference{row,col,..}=self.status() else{return Err(ValueError::invariant("reference coordinate is not complete").into())};
        crate::retained_source::reference_membership::ReferenceMembership::receive(read,generation,revision,owner,preview.reference_preview(read,generation,revision,owner,cx)?,row,col,output,cx)
    }
    /// ⏭️ Advances the original reference's bounded array-membership scan.
    pub fn advance_membership(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,membership:&mut crate::retained_source::reference_membership::ReferenceMembership,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(read,generation,revision,owner,preview,cx)?;
        membership.advance(read,generation,revision,owner,preview.reference_preview(read,generation,revision,owner,cx)?,cx)
    }
    /// 📏 Quotes retirement of the allocation-free cursor.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns cursor metadata on its original stale-safe source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(cursor)=output.as_ref() else{return Ok(true);};
        if !cx.original_retirement_active()||!cursor.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(cursor.lease)||std::ptr::from_ref(read.snapshot()) as usize!=cursor.snapshot{return Err(ValueError::invariant("reference retirement source changed").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}*output=None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}

#[path = "numeric-reference-lookup.rs"]
pub mod lookup;
