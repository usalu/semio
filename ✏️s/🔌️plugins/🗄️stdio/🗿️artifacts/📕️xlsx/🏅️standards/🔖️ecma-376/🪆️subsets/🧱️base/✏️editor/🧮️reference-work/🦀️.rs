//! 🔎 Bounded direct-reference evaluation on the original worksheet read.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{
    NumericPreview,
    numeric_reference::{ReferenceCursor,ReferenceStatus,lookup::{ReferenceLookup,ReferenceLocation,ReferenceLiteralCursor,ReferenceLiteral}},
    numeric_evaluator::{NumericEvaluator,NumericEvaluationStatus,NumericDirectSource},
};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{OriginalWorksheetRead,reference_membership::ReferenceMembership};
use std::{mem::size_of,sync::Arc};

/// 🚦 Reports one reference work transition or a fallback to the general parser.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DirectReferenceStep{Waiting,Progress,NeedGeneral,Ready}
/// 📦 Retains the recognition, lookup, membership and evaluator owners until paid retirement.
#[derive(Default)]
pub struct DirectReferenceWork{
    reference:Option<ReferenceCursor>,membership:Option<ReferenceMembership>,lookup:Option<ReferenceLookup>,
    literal:Option<ReferenceLiteralCursor>,evaluator:Option<NumericEvaluator>,published:bool,settled:bool,
}
impl Drop for DirectReferenceWork{
    fn drop(&mut self){assert!(std::thread::panicking()||self.is_empty(),"direct reference work needs original retirement")}
}
impl DirectReferenceWork{
    fn answer_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<NumericEvaluationStatus>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// 📏 Quotes the next real source-bound action.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.published&&!self.settled{return Err(ValueError::invariant("direct reference answer receipt requires retirement"))}
        let Some(reference)=self.reference.as_ref() else{return Ok(ReferenceCursor::birth_demand())};
        match reference.status(){ReferenceStatus::Progress=>return Ok(ReferenceCursor::demand()),ReferenceStatus::General=>return Ok(Default::default()),ReferenceStatus::Reference{..}=>{}}
        let Some(membership)=self.membership.as_ref() else{return Ok(ReferenceMembership::birth_demand())};
        if !membership.is_complete(){return membership.demand()}
        let Some(lookup)=self.lookup.as_ref() else{return Ok(ReferenceLookup::birth_demand())};
        match lookup.location(){
            ReferenceLocation::Progress=>return Ok(ReferenceLookup::demand()),
            ReferenceLocation::Cell(_)=>{
                let Some(literal)=self.literal.as_ref() else{return Ok(ReferenceLiteralCursor::birth_demand())};
                if literal.status()==ReferenceLiteral::Progress{return Ok(ReferenceLiteralCursor::demand())}
            }
            ReferenceLocation::Missing=>{}
        }
        if self.evaluator.is_none(){return Ok(NumericEvaluator::direct_birth_demand())}
        if !self.published{return Ok(Self::answer_demand())}
        Ok(Default::default())
    }
    /// ⏭️ Drives one recognition, group scan, literal decode, evaluation birth or answer handoff.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,output:&mut Option<NumericEvaluationStatus>,cx:&mut StepContext<'_>)->Result<DirectReferenceStep,OriginalTurnFailure>{
        use DirectReferenceStep as S;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !read.matches_turn(cx)||!read.matches(generation,revision,owner){return Err(ValueError::invariant("direct reference work source changed").into())}
        if self.published{return if self.settled{Ok(S::Ready)}else{Err(ValueError::invariant("direct reference answer receipt requires retirement").into())}}
        if self.reference.is_none(){return Ok(if ReferenceCursor::receive(read,generation,revision,owner,preview,&mut self.reference,cx)?{S::Progress}else{S::Waiting})}
        let reference=self.reference.as_mut().expect("reference checked");
        match reference.status(){
            ReferenceStatus::Progress=>return Ok(if reference.advance(read,generation,revision,owner,preview,cx)?{S::Progress}else{S::Waiting}),
            ReferenceStatus::General=>return Ok(S::NeedGeneral),
            ReferenceStatus::Reference{..}=>{}
        }
        if self.membership.is_none(){return Ok(if reference.receive_membership(read,generation,revision,owner,preview,&mut self.membership,cx)?{S::Progress}else{S::Waiting})}
        let membership=self.membership.as_mut().expect("membership checked");
        if !membership.is_complete(){return Ok(if reference.advance_membership(read,generation,revision,owner,preview,membership,cx)?{S::Progress}else{S::Waiting})}
        if self.lookup.is_none(){return Ok(if ReferenceLookup::receive(read,generation,revision,owner,preview,reference,&mut self.lookup,cx)?{S::Progress}else{S::Waiting})}
        let lookup=self.lookup.as_mut().expect("lookup checked");
        if lookup.location()==ReferenceLocation::Progress{return Ok(if lookup.advance(read,generation,revision,owner,preview,reference,cx)?{S::Progress}else{S::Waiting})}
        if matches!(lookup.location(),ReferenceLocation::Cell(_)){
            if self.literal.is_none(){return Ok(if ReferenceLiteralCursor::receive(read,generation,revision,owner,preview,reference,lookup,&mut self.literal,cx)?{S::Progress}else{S::Waiting})}
            let literal=self.literal.as_mut().expect("literal checked");
            if literal.status()==ReferenceLiteral::Progress{return Ok(if literal.advance(read,generation,revision,owner,preview,reference,lookup,cx)?{S::Progress}else{S::Waiting})}
        }
        if self.evaluator.is_none(){
            let source=match self.literal.as_ref(){Some(literal)=>NumericDirectSource::Cell(lookup,literal),None=>NumericDirectSource::Missing(lookup)};
            return Ok(if NumericEvaluator::receive_direct(read,generation,revision,owner,preview,reference,membership,source,&mut self.evaluator,cx)?{S::Progress}else{S::Waiting})
        }
        if output.is_some(){return Err(ValueError::invariant("direct reference answer slot occupied").into())}
        let demand=Self::answer_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let answer=self.evaluator.as_ref().expect("evaluator checked").status_on(read,generation,revision,owner,cx)?;
            if answer==NumericEvaluationStatus::Progress{return Err(ValueError::invariant("direct reference answer incomplete"))}
            self.settled=false;self.published=true;*output=Some(answer);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if self.published{self.settled=true;Ok(S::Ready)}else{Ok(S::Waiting)}
    }
    fn authenticated_answer(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->Result<NumericEvaluationStatus,ValueError>{
        if !self.published||!self.settled{return Err(ValueError::invariant("direct reference answer is not settled"))}
        let reference=self.reference.as_ref().ok_or_else(||ValueError::invariant("direct reference absent"))?;
        let membership=self.membership.as_ref().ok_or_else(||ValueError::invariant("direct membership absent"))?;
        let lookup=self.lookup.as_ref().ok_or_else(||ValueError::invariant("direct lookup absent"))?;
        let authenticated=match self.literal.as_ref(){Some(literal)=>literal.resolved(read,generation,revision,owner,preview,reference,lookup,membership,cx)?,None=>lookup.resolved_missing(read,generation,revision,owner,preview,reference,membership,cx)?}.ok_or_else(||ValueError::invariant("direct reference answer is incomplete"))?;
        let result=authenticated.evaluation();
        if self.evaluator.as_ref().ok_or_else(||ValueError::invariant("direct evaluator absent"))?.status_on(read,generation,revision,owner,cx)?!=result{return Err(ValueError::invariant("direct evaluator answer changed"))}
        Ok(result)
    }
    /// 📏 Quotes the next reverse-order original retirement turn.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if let Some(evaluator)=self.evaluator.as_ref(){return if evaluator.terminal_is_empty(){Ok(NumericEvaluator::retirement_demand())}else{evaluator.close_demand()}}
        if self.literal.is_some(){return Ok(ReferenceLiteralCursor::retirement_demand())}
        if self.lookup.is_some(){return Ok(ReferenceLookup::retirement_demand())}
        if let Some(membership)=self.membership.as_ref(){return membership.close_demand()}
        if self.reference.is_some(){return Ok(ReferenceCursor::retirement_demand())}
        Ok(Default::default())
    }
    /// ♻️ Returns one owned decoder, backing, evaluator or cursor on the original retirement source.
    pub fn close_step(&mut self,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if let Some(evaluator)=self.evaluator.as_mut(){
            if evaluator.terminal_is_empty(){NumericEvaluator::retire(&mut self.evaluator,read,cx)?;}else{let mut ingress=None;evaluator.close_step(read,&mut ingress,cx)?;if ingress.is_some(){return Err(ValueError::invariant("direct evaluator returned unexpected ingress").into())}}
        }else if self.literal.is_some(){ReferenceLiteralCursor::retire(&mut self.literal,read,cx)?;}
        else if self.lookup.is_some(){ReferenceLookup::retire(&mut self.lookup,read,cx)?;}
        else if self.membership.is_some(){ReferenceMembership::close(&mut self.membership,read,cx)?;}
        else if self.reference.is_some(){ReferenceCursor::retire(&mut self.reference,read,cx)?;}
        Ok(self.is_empty())
    }
    /// ✅ Reports that every retained child has returned its original custody.
    pub fn is_empty(&self)->bool{self.reference.is_none()&&self.membership.is_none()&&self.lookup.is_none()&&self.literal.is_none()&&self.evaluator.is_none()}
}

#[path = "cache.rs"]
pub mod cache;

#[path = "singleton.rs"]
pub mod singleton;

#[path = "cell-revision.rs"]
pub mod cell_revision;

#[path = "cache-mutation.rs"]
pub mod cache_mutation;



use semio_s_artifact_stdio_xlsx_base_workbook_source::workbook_source;

#[path = "sheet-target.rs"]
pub mod sheet_target;

#[path = "sheet-groups.rs"]
pub mod sheet_groups;

#[path = "workbook-continuation.rs"]
pub mod workbook_continuation;

#[path = "group-inventory.rs"]
pub mod group_inventory;

#[path = "workbook-inventory.rs"]
pub mod workbook_inventory;

#[path = "sheet-cells.rs"]
pub mod sheet_cells;

#[path = "formula-cell.rs"]
pub mod formula_cell;

#[path = "shared-master.rs"]
pub mod shared_master;

#[path = "shared-reference.rs"]
pub mod shared_reference;

#[path = "shared-preview.rs"]
pub mod shared_preview;
