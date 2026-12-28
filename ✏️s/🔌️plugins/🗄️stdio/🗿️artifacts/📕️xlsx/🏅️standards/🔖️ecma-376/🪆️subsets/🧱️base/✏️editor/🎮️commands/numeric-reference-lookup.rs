//! 📍 One-unit original worksheet location for a recognized A1 reference.
use super::{ReferenceCursor,ReferenceStatus,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,OriginalSourceBinding,ValueError,RetirementDemand,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::worksheet_cells::{WorksheetCellCursor,WorksheetCellStatus};

/// 🚦 Physical locations are provisional until array membership and cell value are resolved.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenceLocation { Progress, Cell([usize;3]), Missing }
/// 🔎 Keeps the original read, preview and reference identities while enumerating one worksheet unit per turn.
pub struct ReferenceLookup { binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,formula:(usize,usize),part:usize,row:u32,col:u32,cursor:WorksheetCellCursor,settled:bool,location:ReferenceLocation }
impl ReferenceLookup {
    /// 📏 Quotes fixed cursor admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the recognized reference to the original preview and Store read.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;reference.current(read,generation,revision,owner,preview,cx)?;
        let ReferenceStatus::Reference{row,col,..}=reference.status() else{return Err(ValueError::invariant("reference coordinate is not complete").into())};
        if output.is_some(){return Err(ValueError::invariant("reference lookup output occupied").into())}
        let part=preview.reference_part(read,generation,revision,owner,cx)?;let formula=preview.parser_identity(read,generation,revision,owner,cx)?;
        let lease=read.lease().ok_or_else(||ValueError::invariant("reference lookup lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||{*output=Some(Self{binding,lease,snapshot,formula,part,row,col,cursor:WorksheetCellCursor::default(),settled:false,location:ReferenceLocation::Progress})});
        if matches!(result,Ok(true)){output.as_mut().expect("reference lookup").settled=true}result
    }
    /// 📍 Reports the physical scan result without resolving its spreadsheet value.
    pub fn location(&self)->ReferenceLocation{if self.settled{self.location}else{ReferenceLocation::Progress}}
    /// 📏 Quotes one fixed-size cursor transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<ReferenceLocation>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔐 Rechecks the original source and returns the recognized physical lookup target.
    pub fn source_coordinate(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,cx:&StepContext<'_>)->Result<(usize,u32,u32),ValueError>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;reference.current(read,generation,revision,owner,preview,cx)?;
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||preview.parser_identity(read,generation,revision,owner,cx)?!=self.formula||preview.reference_part(read,generation,revision,owner,cx)?!=self.part||!matches!(reference.status(),ReferenceStatus::Reference{row,col,..} if row==self.row&&col==self.col){return Err(ValueError::invariant("reference lookup source changed"))}
        Ok((self.part,self.row,self.col))
    }
    /// ⏭️ Examines at most one unit in the unchanged original worksheet.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.source_coordinate(read,generation,revision,owner,preview,reference,cx)?;
        if self.location!=ReferenceLocation::Progress{return Ok(false)}
        let root=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("reference worksheet root absent"))?;
        let mut failure=None;let result=crate::array_input::paid_input_step(cx,Self::demand(),1,||{
            self.settled=false;
            match self.cursor.advance(root,1){Ok((_,WorksheetCellStatus::Cell(position))) if position.row==self.row&&position.col==self.col=>self.location=ReferenceLocation::Cell(position.path),Ok((_,WorksheetCellStatus::Complete))=>self.location=ReferenceLocation::Missing,Ok(_)=>{},Err(error)=>failure=Some(error)}
        });
        if matches!(result,Ok(true)){self.settled=true}
        let advanced=result?;if let Some(error)=failure{return Err(ValueError::invariant(error).into())}Ok(advanced)
    }
    /// 🔐 Resolves a missing physical cell only after the same array-membership scan completes.
    pub fn resolved_missing(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,membership:&crate::retained_source::reference_membership::ReferenceMembership,cx:&StepContext<'_>)->Result<Option<AuthenticatedReferenceLiteral>,ValueError>{
        reference.current(read,generation,revision,owner,preview,cx)?;
        if self.location()!=ReferenceLocation::Missing||!self.binding.matches(cx)||self.lease!=read.lease().unwrap_or((0,0,0))||self.snapshot!=std::ptr::from_ref(read.snapshot()) as usize||self.formula!=preview.parser_identity(read,generation,revision,owner,cx)?||!matches!(reference.status(),ReferenceStatus::Reference{row,col,..} if row==self.row&&col==self.col){return Err(ValueError::invariant("reference missing source changed"))}
        match membership.result(read,generation,revision,owner,preview.reference_preview(read,generation,revision,owner,cx)?,cx)?{
            None=>Ok(None),
            Some((row,col,_)) if (row,col)!=(self.row,self.col)=>Err(ValueError::invariant("reference membership coordinate changed")),
            Some((_,_,true))=>Ok(Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Failure(NumericScalarFailure::Unresolved)))),
            Some((_,_,false))=>Ok(Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Value(NumericScalar::Empty)))),
        }
    }
    /// 📏 Quotes return of the allocation-free locator.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the locator against its original stale-safe Store source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(cursor)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!cursor.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(cursor.lease)||std::ptr::from_ref(read.snapshot()) as usize!=cursor.snapshot{return Err(ValueError::invariant("reference lookup retirement source changed").into())}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}

use semio_s_artifact_stdio_xlsx_base_calculation::{NumericScalar,NumericScalarFailure};
use crate::retained_source::reference_literal::{LiteralCellCursor,LiteralStatus};

/// 🚦 A literal result remains provisional until array membership has been excluded.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ReferenceLiteral { Progress, Value(NumericScalar), Failure(NumericScalarFailure) }
/// 🔐 A literal whose original reference and array membership were authenticated.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct AuthenticatedReferenceLiteral(ReferenceLiteral);
impl AuthenticatedReferenceLiteral {
    /// 🧮 Projects a resolved direct reference onto the numeric evaluator's result contract.
    pub fn evaluation(self)->super::super::numeric_evaluator::NumericEvaluationStatus{
        use super::super::{numeric_evaluator::NumericEvaluationStatus as E,parser::NumericValue as V};
        match self.0 { ReferenceLiteral::Progress=>E::Progress,ReferenceLiteral::Value(NumericScalar::Number(n))=>E::Value(V::Number(n)),ReferenceLiteral::Value(NumericScalar::Boolean(b))=>E::Value(V::Boolean(b)),ReferenceLiteral::Value(NumericScalar::Empty)=>E::Value(V::Empty),ReferenceLiteral::Failure(error)=>E::Failure(error) }
    }
}
/// 📄 Owns a fixed decoder bound to the exact original worksheet and cell.
pub struct ReferenceLiteralCursor { binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,part:usize,path:[usize;3],settled:bool,cursor:LiteralCellCursor }
impl ReferenceLiteralCursor {
    /// 📏 Quotes fixed decoder admission.
    pub fn birth_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()} }
    /// 🎟️ Binds the physical location to the same original preview and Store read.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        reference.current(read,generation,revision,owner,preview,cx)?;
        let ReferenceLocation::Cell(path)=lookup.location() else{return Err(ValueError::invariant("reference cell location absent").into())};
        if output.is_some()||!lookup.binding.matches(cx)||lookup.lease!=read.lease().unwrap_or((0,0,0))||lookup.snapshot!=std::ptr::from_ref(read.snapshot()) as usize||lookup.formula!=preview.parser_identity(read,generation,revision,owner,cx)?||lookup.part!=preview.reference_part(read,generation,revision,owner,cx)?||!matches!(reference.status(),ReferenceStatus::Reference{row,col,..} if row==lookup.row&&col==lookup.col){return Err(ValueError::invariant("reference literal source changed").into())}
        let binding=OriginalSourceBinding::borrow(cx);let lease=lookup.lease;let snapshot=lookup.snapshot;let part=lookup.part;
        let result=crate::array_input::paid_input_step(cx,Self::birth_demand(),1,||*output=Some(Self{binding,lease,snapshot,part,path,settled:false,cursor:LiteralCellCursor::new(path)}));
        if matches!(result,Ok(true)){output.as_mut().expect("reference literal").settled=true}result
    }
    /// 📍 Reports the provisional literal or dependency refusal.
    pub fn status(&self)->ReferenceLiteral{
        if !self.settled{return ReferenceLiteral::Progress}
        match self.cursor.status(){LiteralStatus::Progress=>ReferenceLiteral::Progress,LiteralStatus::Number(n)=>ReferenceLiteral::Value(NumericScalar::Number(n)),LiteralStatus::Boolean(b)=>ReferenceLiteral::Value(NumericScalar::Boolean(b)),LiteralStatus::Empty=>ReferenceLiteral::Value(NumericScalar::Empty),LiteralStatus::Error(e)=>ReferenceLiteral::Failure(NumericScalarFailure::Excel(e)),LiteralStatus::Unresolved=>ReferenceLiteral::Failure(NumericScalarFailure::Unresolved),LiteralStatus::Unsupported=>ReferenceLiteral::Failure(NumericScalarFailure::Unsupported)}
    }
    /// 🔐 Authenticates the literal against the same completed array-membership proof.
    pub fn resolved(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,membership:&crate::retained_source::reference_membership::ReferenceMembership,cx:&StepContext<'_>)->Result<Option<AuthenticatedReferenceLiteral>,ValueError>{
        reference.current(read,generation,revision,owner,preview,cx)?;
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||lookup.snapshot!=self.snapshot||lookup.part!=self.part||lookup.location()!=ReferenceLocation::Cell(self.path)||lookup.formula!=preview.parser_identity(read,generation,revision,owner,cx)?||!matches!(reference.status(),ReferenceStatus::Reference{row,col,..} if row==lookup.row&&col==lookup.col){return Err(ValueError::invariant("reference literal source changed"))}
        match membership.result(read,generation,revision,owner,preview.reference_preview(read,generation,revision,owner,cx)?,cx)?{
            None=>Ok(None),
            Some((row,col,_)) if (row,col)!=(lookup.row,lookup.col)=>Err(ValueError::invariant("reference membership coordinate changed")),
            Some((_,_,true))=>Ok(Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Failure(NumericScalarFailure::Unresolved)))),
            Some((_,_,false))=>Ok((self.status()!=ReferenceLiteral::Progress).then(||AuthenticatedReferenceLiteral(self.status()))),
        }
    }
    /// 📏 Quotes a single name, namespace, text byte or terminal decision.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<LiteralCellCursor>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Resolves one bounded unit against the unchanged original worksheet.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.advance_inner(read,generation,revision,owner,preview,reference,lookup,None,cx)
    }
    /// 📅 Advances using only an epoch paid from the same authenticated original workbook.
    pub fn advance_with_epoch(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,source:&semio_s_artifact_stdio_xlsx_base_worksheet_source::workbook_source::WorkbookSource<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !source.matches_read(read,cx)?{return Err(ValueError::invariant("reference workbook epoch source changed").into())}
        let Some(epoch)=source.epoch(cx)? else{return Ok(false)};
        self.advance_inner(read,generation,revision,owner,preview,reference,lookup,Some(epoch),cx)
    }
    /// 📆 Advances using a movable epoch owner authenticated to this original read.
    pub fn advance_with_owned_epoch(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,source:&semio_s_artifact_stdio_xlsx_base_worksheet_source::workbook_epoch_owned::OwnedWorkbookEpoch,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(epoch)=source.epoch(read,owner,cx)? else{return Ok(false)};
        self.advance_inner(read,generation,revision,owner,preview,reference,lookup,Some(epoch),cx)
    }
    fn advance_inner(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,reference:&ReferenceCursor,lookup:&ReferenceLookup,epoch:Option<semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::iso_date::XlsxIsoEpoch>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;reference.current(read,generation,revision,owner,preview,cx)?;
        if !self.settled||!self.binding.matches(cx)||read.lease()!=Some(self.lease)||std::ptr::from_ref(read.snapshot()) as usize!=self.snapshot||lookup.snapshot!=self.snapshot||lookup.part!=self.part||lookup.location()!=ReferenceLocation::Cell(self.path)||lookup.formula!=preview.parser_identity(read,generation,revision,owner,cx)?||preview.reference_part(read,generation,revision,owner,cx)?!=self.part{return Err(ValueError::invariant("reference literal source changed").into())}
        if self.status()!=ReferenceLiteral::Progress{return Ok(false)}
        let root=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("reference worksheet root absent"))?;
        let namespace=lookup.cursor.namespace(root).ok_or_else(||ValueError::invariant("reference worksheet namespace absent"))?;
        let mut failure=None;let result=crate::array_input::paid_input_step(cx,Self::demand(),1,||{self.settled=false;if let Err(error)=self.cursor.advance_with_epoch(root,namespace,epoch){failure=Some(error)}});
        if matches!(result,Ok(true)){self.settled=true}let advanced=result?;if let Some(error)=failure{return Err(ValueError::invariant(error).into())}Ok(advanced)
    }
    /// 📏 Quotes retirement of the allocation-free decoder.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns decoder state against its original stale-safe Store source.
    pub fn retire(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(cursor)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!cursor.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(cursor.lease)||std::ptr::from_ref(read.snapshot()) as usize!=cursor.snapshot{return Err(ValueError::invariant("reference literal retirement source changed").into())}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
