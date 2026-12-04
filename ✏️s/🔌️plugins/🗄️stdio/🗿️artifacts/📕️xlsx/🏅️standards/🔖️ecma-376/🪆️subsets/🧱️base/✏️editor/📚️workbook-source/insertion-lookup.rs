//! 🔎 Source-bound worksheet lookup over the authenticated staged insertion.
use super::{Arc,NumericPreview,OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,XlsxSnapshot,receive_original_retained_work,size_of};
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::numeric_reference::{ReferenceCursor,lookup::{ReferenceLookup,ReferenceLocation}};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::worksheet_cells::{WorksheetCellCursor,WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetInsertionView;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::insertion_revision::InsertionRevisionOutput;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::reference_literal::{LiteralCellCursor,LiteralStatus};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::reference_membership::ReferenceMembership;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{numeric_evaluator::NumericEvaluationStatus,parser::NumericValue};
use semio_s_artifact_stdio_xlsx_base_calculation::NumericScalarFailure;

/// 🔒 Holds both the issued original read and the exact proved anchor for every lookup turn.
pub struct InsertionReferenceLookup<'a>{
    proof:&'a InsertionRevisionOutput,lookup:&'a ReferenceLookup,reference:&'a ReferenceCursor,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,
    generation:u64,revision:[u8;32],part:usize,row:u32,col:u32,cursor:WorksheetCellCursor,location:ReferenceLocation,literal:Option<LiteralCellCursor>,membership:Option<ReferenceMembership>,published:bool,settled:bool,
}
impl<'a> InsertionReferenceLookup<'a>{
    /// 📏 Quotes custody of both immutable authorities and the allocation-free cursor.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the lookup to the exact original issuer and staged anchor before scanning.
    pub fn receive(proof:&'a InsertionRevisionOutput,lookup:&'a ReferenceLookup,reference:&'a ReferenceCursor,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if output.is_some(){return Err(ValueError::invariant("insertion lookup output occupied").into())}
        let read=proof.authenticated_read(generation,revision,owner,cx)?;let (part,row,col)=lookup.source_coordinate(read,generation,revision,owner,preview,reference,cx)?;
        let (root,node)=proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion lookup tree unavailable"))?;
        let (_,_,site)=proof.authenticate(generation,revision,owner,cx)?;
        let expected=read.snapshot().xml_parts.get(part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("insertion lookup worksheet absent"))?;
        if !std::ptr::eq(root,expected){return Err(ValueError::invariant("insertion lookup worksheet changed").into())}
        WorksheetInsertionView::new(root,node,site).map_err(ValueError::invariant)?;
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=Some(Self{proof,lookup,reference,preview,owner,generation,revision,part,row,col,cursor:WorksheetCellCursor::default(),location:ReferenceLocation::Progress,literal:None,membership:None,published:false,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// 📍 Returns only a provisional position, not an authenticated literal value.
    pub fn location(&self)->ReferenceLocation{if self.settled{self.location}else{ReferenceLocation::Progress}}
    /// 📏 Quotes one fixed-size original-source navigation step.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<ReferenceLocation>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Examines one unit in the same authenticated insertion view.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.settled{return Err(ValueError::invariant("insertion lookup receipt requires retirement").into())}
        let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;
        if self.lookup.source_coordinate(read,self.generation,self.revision,self.owner,self.preview,self.reference,cx)?!=(self.part,self.row,self.col){return Err(ValueError::invariant("insertion lookup target changed").into())}
        let (root,node)=self.proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion lookup tree unavailable"))?;let (_,_,site)=self.proof.authenticate(self.generation,self.revision,self.owner,cx)?;
        let expected=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("insertion lookup worksheet absent"))?;
        if !std::ptr::eq(root,expected){return Err(ValueError::invariant("insertion lookup worksheet changed").into())}
        if self.location!=ReferenceLocation::Progress{return Ok(false)}let view=WorksheetInsertionView::new(root,node,site).map_err(ValueError::invariant)?;let demand=Self::demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            match self.cursor.advance_in(&view,1).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?{
                (_,WorksheetCellStatus::Cell(p)) if p.row==self.row&&p.col==self.col=>self.location=ReferenceLocation::Cell(p.path),
                (_,WorksheetCellStatus::Complete)=>self.location=ReferenceLocation::Missing,_=>{}
            }Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    fn validate(&self,cx:&StepContext<'_>)->Result<(),ValueError>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.settled{return Err(ValueError::invariant("insertion lookup receipt requires retirement"))}
        let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;
        if self.lookup.source_coordinate(read,self.generation,self.revision,self.owner,self.preview,self.reference,cx)?!=(self.part,self.row,self.col){return Err(ValueError::invariant("insertion lookup target changed"))}
        let (root,_)=self.proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion lookup tree unavailable"))?;
        let expected=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("insertion lookup worksheet absent"))?;
        if !std::ptr::eq(root,expected){return Err(ValueError::invariant("insertion lookup worksheet changed"))}Ok(())
    }
    /// 📏 Quotes admission of one allocation-free literal decoder.
    pub fn literal_birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<LiteralCellCursor>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🌱 Binds a decoder to the effective cell found by this insertion lookup.
    pub fn begin_literal(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;let ReferenceLocation::Cell(path)=self.location else{return Err(ValueError::invariant("insertion literal cell absent").into())};
        if self.literal.is_some(){return Err(ValueError::invariant("insertion literal already started").into())}let demand=Self::literal_birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.literal=Some(LiteralCellCursor::new(path));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📍 Reports a provisional decoded value pending array-membership authentication.
    pub fn literal_status(&self)->LiteralStatus{if self.settled{self.literal.as_ref().map_or(LiteralStatus::Progress,LiteralCellCursor::status)}else{LiteralStatus::Progress}}
    /// 📏 Quotes one literal byte, namespace unit or fixed decision.
    pub fn literal_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<LiteralCellCursor>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Decodes one unit through the same authenticated insertion view.
    pub fn advance_literal(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;if self.literal.is_none(){return Err(ValueError::invariant("insertion literal absent").into())}if self.literal_status()!=LiteralStatus::Progress{return Ok(false)}
        let (root,node)=self.proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion lookup tree unavailable"))?;
        let (_,_,site)=self.proof.authenticate(self.generation,self.revision,self.owner,cx)?;let view=WorksheetInsertionView::new(root,node,site).map_err(ValueError::invariant)?;
        let namespace=self.cursor.namespace(root).ok_or_else(||ValueError::invariant("insertion worksheet namespace absent"))?;let demand=Self::literal_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.literal.as_mut().expect("literal checked").advance_in(&view,namespace).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📏 Quotes initial membership owner admission.
    pub fn membership_birth_demand()->RetirementDemand{ReferenceMembership::birth_demand()}
    /// 🌱 Binds the existing range scanner to the same original reference.
    pub fn begin_membership(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;
        self.reference.receive_membership(read,self.generation,self.revision,self.owner,self.preview,&mut self.membership,cx)
    }
    /// 📏 Quotes the next real array-group scan or growth turn.
    pub fn membership_demand(&self)->Result<RetirementDemand,ValueError>{self.membership.as_ref().ok_or_else(||ValueError::invariant("insertion membership absent"))?.demand()}
    /// ⏭️ Scans the exact effective view with the shared array-range validator.
    pub fn advance_membership(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;let preview=self.preview.original_creation_preview(read,self.generation,self.revision,self.owner,cx)?;
        self.membership.as_mut().ok_or_else(||ValueError::invariant("insertion membership absent"))?.advance_insertion(self.proof,read,self.generation,self.revision,self.owner,preview,cx)
    }
    /// 📏 Quotes a settled evaluator result handoff.
    pub fn answer_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<NumericEvaluationStatus>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// 📤 Publishes only a literal whose effective array membership is settled.
    pub fn publish(&mut self,output:&mut Option<NumericEvaluationStatus>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate(cx)?;if self.published||output.is_some(){return Err(ValueError::invariant("insertion answer slot changed").into())}
        let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;let preview=self.preview.original_creation_preview(read,self.generation,self.revision,self.owner,cx)?;
        let Some((row,col,member))=self.membership.as_ref().ok_or_else(||ValueError::invariant("insertion membership absent"))?.result_insertion(self.proof,read,self.generation,self.revision,self.owner,preview,cx)? else{return Ok(false)};
        if (row,col)!=(self.row,self.col){return Err(ValueError::invariant("insertion membership coordinate changed").into())}
        if self.location==ReferenceLocation::Progress||matches!(self.location,ReferenceLocation::Cell(_))&&self.literal_status()==LiteralStatus::Progress{return Ok(false)}
        let answer=if member{NumericEvaluationStatus::Failure(NumericScalarFailure::Unresolved)}else{match self.location{
            ReferenceLocation::Progress=>return Ok(false),ReferenceLocation::Missing=>NumericEvaluationStatus::Value(NumericValue::Empty),ReferenceLocation::Cell(_)=>match self.literal_status(){
                LiteralStatus::Progress=>return Ok(false),LiteralStatus::Number(n)=>NumericEvaluationStatus::Value(NumericValue::Number(n)),LiteralStatus::Boolean(b)=>NumericEvaluationStatus::Value(NumericValue::Boolean(b)),LiteralStatus::Empty=>NumericEvaluationStatus::Value(NumericValue::Empty),LiteralStatus::Error(e)=>NumericEvaluationStatus::Failure(NumericScalarFailure::Excel(e)),LiteralStatus::Unresolved=>NumericEvaluationStatus::Failure(NumericScalarFailure::Unresolved),LiteralStatus::Unsupported=>NumericEvaluationStatus::Failure(NumericScalarFailure::Unsupported)
            }} };
        let demand=Self::answer_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.published=true;*output=Some(answer);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📏 Quotes one membership backing or cursor retirement.
    pub fn membership_close_demand(&self)->Result<RetirementDemand,ValueError>{self.membership.as_ref().ok_or_else(||ValueError::invariant("insertion membership absent"))?.close_demand()}
    /// ♻️ Returns membership backing to the exact original issuer, even after staleness.
    pub fn close_membership(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let read=self.proof.retirement_read(cx)?;ReferenceMembership::close(&mut self.membership,read,cx)
    }
    /// 📏 Quotes original-source cursor retirement.
    pub fn close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns both borrowed authorities without cloning on the original retirement issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.proof.retirement_read(cx)?;if value.membership.is_some(){return Err(ValueError::invariant("insertion membership requires retirement").into())}
        let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
