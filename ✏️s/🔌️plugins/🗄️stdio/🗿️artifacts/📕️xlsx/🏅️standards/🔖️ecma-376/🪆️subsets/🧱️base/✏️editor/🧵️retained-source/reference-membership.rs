//! 🧮 Original Store-bound membership of a direct worksheet reference.
use super::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::rectangle_overlap::{OverlapStorage,growth::OverlapGrowth}};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{recalculation::ArrayCreationPreview,cell_address::array_groups::{ArrayCreationVacancyCursor,ArrayGroupStatus,validate_array_creation_bounds}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{XmlRevisionView,MaterializedRevisionView,WorksheetInsertionView,WorksheetChildInsertion};
use super::insertion_revision::InsertionRevisionOutput;
use std::{mem::size_of,sync::Arc};

#[derive(Clone,Copy,PartialEq,Eq)]
enum MembershipView{Stored,Insertion{root:usize,node:usize,site:WorksheetChildInsertion}}

/// 📚 Retains group-scan scratch and the exact original worksheet authority.
pub struct ReferenceMembership {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),snapshot:usize,part:usize,formula:(usize,usize),row:u32,col:u32,
    view:Option<MembershipView>,cursor:ArrayCreationVacancyCursor,pending:Option<OverlapStorage>,growth:Option<OverlapGrowth>,result:Option<bool>,settled:bool,closing:bool,
}
impl Drop for ReferenceMembership {
    fn drop(&mut self){assert!(std::thread::panicking()||self.growth.is_none()&&self.cursor.next_release_bytes()==0,"reference membership needs paid retirement")}
}
impl ReferenceMembership {
    /// 📏 Quotes the resident original-source cursor.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds a coordinate to the original preview and Store read.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,row:u32,col:u32,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some()||!read.matches_turn(cx)||!read.matches(generation,revision,owner)||!preview.matches_snapshot(owner){return Err(ValueError::invariant("reference membership source changed").into())}
        validate_array_creation_bounds((row,col,row,col)).map_err(ValueError::invariant)?;
        let part=preview.worksheet_part(read.snapshot()).ok_or_else(||ValueError::invariant("reference membership worksheet absent"))?;
        let formula=preview.formula().ok_or_else(||ValueError::invariant("reference membership formula absent"))?;let formula=(formula.as_ptr() as usize,formula.len());
        let lease=read.lease().ok_or_else(||ValueError::invariant("reference membership lease absent"))?;let binding=OriginalSourceBinding::borrow(cx);let snapshot=std::ptr::from_ref(read.snapshot()) as usize;let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=Some(Self{binding,lease,snapshot,part,formula,row,col,view:None,cursor:ArrayCreationVacancyCursor::new((row,col,row,col)),pending:None,growth:None,result:None,settled:false,closing:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,cx:&StepContext<'_>)->bool{
        self.settled&&!self.closing&&self.binding.matches(cx)&&read.matches_turn(cx)&&read.lease()==Some(self.lease)&&read.matches(generation,revision,owner)&&std::ptr::from_ref(read.snapshot()) as usize==self.snapshot&&preview.matches_snapshot(owner)&&preview.worksheet_part(read.snapshot())==Some(self.part)&&preview.formula().is_some_and(|s|(s.as_ptr() as usize,s.len())==self.formula)
    }
    /// 📍 Borrows a completed result only from the same current original source.
    pub fn result(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,cx:&StepContext<'_>)->Result<Option<(u32,u32,bool)>,ValueError>{
        if !self.current(read,generation,revision,owner,preview,cx)||self.view.is_some_and(|v|v!=MembershipView::Stored){return Err(ValueError::invariant("reference membership source changed"))}
        Ok(self.result.map(|value|(self.row,self.col,value)))
    }
    /// 🔐 Returns membership only for the same proved insertion and issued read.
    pub fn result_insertion(&self,proof:&InsertionRevisionOutput,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,cx:&StepContext<'_>)->Result<Option<(u32,u32,bool)>,ValueError>{
        if !self.current(read,generation,revision,owner,preview,cx)||!std::ptr::eq(read,proof.authenticated_read(generation,revision,owner,cx)?){return Err(ValueError::invariant("reference membership source changed"))}
        let (root,node)=proof.cell_revision_tree().ok_or_else(||ValueError::invariant("reference membership insertion absent"))?;let (_,_,site)=proof.authenticate(generation,revision,owner,cx)?;
        if self.view.is_none(){return Ok(None)}
        if self.view!=Some(MembershipView::Insertion{root:root as *const _ as usize,node:node as *const _ as usize,site}){return Err(ValueError::invariant("reference membership view changed"))}
        Ok(self.result.map(|value|(self.row,self.col,value)))
    }
    /// ✅ Reports completion without exposing an unauthenticated result.
    pub fn is_complete(&self)->bool{self.settled&&!self.closing&&self.result.is_some()}
    /// 📏 Quotes one scan, growth admission, replacement step or empty-owner return.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.closing||!self.settled{return Err(ValueError::invariant("reference membership requires retirement"))}
        if self.result.is_some(){return Ok(Default::default())}
        if let Some(growth)=self.growth.as_ref(){
            if growth.is_complete(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<Option<OverlapStorage>>()+size_of::<bool>(),depth:1,..Default::default()})}
            let mut demand=self.cursor.growth_demand(growth)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(||ValueError::invariant("reference membership quote overflow"))?;return Ok(demand)
        }
        if self.pending.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<bool>(),depth:1,..Default::default()})}
        Ok(RetirementDemand{copy_bytes:size_of::<ArrayCreationVacancyCursor>()+size_of::<Option<MembershipView>>()+size_of::<Option<OverlapStorage>>()+size_of::<Option<bool>>()+size_of::<bool>(),depth:1,..Default::default()})
    }
    /// ⏭️ Performs one paid scan or actual overlap-backing growth step.
    pub fn advance(&mut self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.current(read,generation,revision,owner,preview,cx){return Err(ValueError::invariant("reference membership source changed").into())}
        if self.result.is_some(){return Ok(false)}
        let root=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("reference membership worksheet absent"))?;
        self.advance_view(&MaterializedRevisionView::new(root),MembershipView::Stored,cx)
    }
    /// 🌳 Advances membership using the exact authenticated staged insertion.
    pub fn advance_insertion(&mut self,proof:&InsertionRevisionOutput,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.current(read,generation,revision,owner,preview,cx){return Err(ValueError::invariant("reference membership source changed").into())}
        let bound=proof.authenticated_read(generation,revision,owner,cx)?;if !std::ptr::eq(read,bound){return Err(ValueError::invariant("reference membership issued read changed").into())}
        let (root,node)=proof.cell_revision_tree().ok_or_else(||ValueError::invariant("reference membership insertion absent"))?;let (_,_,site)=proof.authenticate(generation,revision,owner,cx)?;
        let expected=read.snapshot().xml_parts.get(self.part).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("reference membership worksheet absent"))?;
        if !std::ptr::eq(root,expected){return Err(ValueError::invariant("reference membership worksheet changed").into())}
        let binding=MembershipView::Insertion{root:root as *const _ as usize,node:node as *const _ as usize,site};
        let view=WorksheetInsertionView::new(root,node,site).map_err(ValueError::invariant)?;self.advance_view(&view,binding,cx)
    }
    fn advance_view<V:XmlRevisionView>(&mut self,view:&V,binding:MembershipView,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.view.is_some_and(|value|value!=binding){return Err(ValueError::invariant("reference membership view changed").into())}
        if self.result.is_some(){return Ok(false)}let demand=self.demand()?;
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((mut turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|{
            if self.growth.as_ref().is_some_and(|g|!g.is_complete()){
                let mut turn=self.cursor.advance_growth(self.growth.as_mut().expect("growth checked"),effect);
                if turn.work>0{self.settled=false;match &mut turn.result{
                    Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p.copied_bytes+=size_of::<bool>(),
                    Err(error)=>{let mut p=error.retained_progress();p.copied_items=1;p.copied_bytes+=size_of::<bool>();*error=std::mem::replace(error,ValueError::invariant("reference membership growth failed")).with_retained_progress(p);}
                }}return turn
            }
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                self.settled=false;if self.view.is_none(){self.view=Some(binding)}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                if self.growth.is_some(){self.growth=None;self.pending=None}
                else if let Some(storage)=self.pending{self.growth=Some(self.cursor.select_growth(storage).map_err(|error|error.with_retained_progress(progress))?)}
                else{
                    let (_,status)=self.cursor.advance_membership_in(view,1).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;
                    match status{ArrayGroupStatus::NeedStorage(storage)=>self.pending=Some(storage),ArrayGroupStatus::Complete=>self.result=self.cursor.membership(),ArrayGroupStatus::Progress|ArrayGroupStatus::NeedBudget(_)=>{}}
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();RetainedWorkOutcome{result,work:0}
        })? else{return Ok(false)};
        turn.work=turn.work.max(work);let step=receive_original_retained_work(cx,turn)?;
        if matches!(step,RetainedCloneStep::Complete(_)|RetainedCloneStep::Progress(_))&&work>0{self.settled=true;return Ok(true)}Ok(false)
    }
    /// 📏 Quotes cancellation or one retained allocation's release.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if let Some(growth)=self.growth.as_ref(){
            if growth.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<bool>(),depth:1,..Default::default()})}
            let mut demand=growth.close_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(||ValueError::invariant("reference membership close quote overflow"))?;return Ok(demand)
        }
        if !self.closing{return Ok(RetirementDemand{copy_bytes:4*size_of::<bool>(),depth:1,..Default::default()})}
        let release=self.cursor.next_release_bytes();
        if release>0{return Ok(RetirementDemand{copy_bytes:self.cursor.next_release_copy_bytes()+size_of::<bool>(),release_bytes:release,depth:1,..Default::default()})}
        if !self.cursor.retirement_ready(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<&'static str>>()+size_of::<bool>(),depth:1,..Default::default()})}
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()})
    }
    /// ♻️ Returns one replacement, sweep backing or final metadata on the original retirement source.
    pub fn close(output:&mut Option<Self>,read:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};
        if !cx.original_retirement_active()||!value.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||read.lease()!=Some(value.lease)||std::ptr::from_ref(read.snapshot()) as usize!=value.snapshot{return Err(ValueError::invariant("reference membership retirement source changed").into())}
        let demand=value.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((mut turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|{
            let value=output.as_mut().expect("membership checked");
            if value.growth.as_ref().is_some_and(|g|!g.terminal_is_empty()){
                let mut turn=value.growth.as_mut().expect("growth checked").close_step(effect);
                if turn.work>0{value.settled=false;match &mut turn.result{Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p.copied_bytes+=size_of::<bool>(),Err(error)=>{let mut p=error.retained_progress();p.copied_items=1;p.copied_bytes+=size_of::<bool>();*error=std::mem::replace(error,ValueError::invariant("reference membership growth close failed")).with_retained_progress(p)}}}return turn
            }
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                let value=output.as_mut().expect("membership checked");value.settled=false;
                let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                if value.growth.is_some(){value.growth=None}
                else if !value.closing{value.closing=true;value.cursor.begin_retirement()}
                else if demand.release_bytes>0{progress.released_bytes=value.cursor.release_storage(demand.release_bytes);if progress.released_bytes!=demand.release_bytes{return Err(ValueError::invariant("reference membership release changed").with_retained_progress(progress))}}
                else if !value.cursor.retirement_ready(){value.cursor.take_retirement_diagnostic();}
                else{*output=None}
                Ok(RetainedCloneStep::Complete(progress))
            })();RetainedWorkOutcome{result,work:0}
        })? else{return Ok(false)};
        turn.work=turn.work.max(work);receive_original_retained_work(cx,turn)?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_none())
    }
}
