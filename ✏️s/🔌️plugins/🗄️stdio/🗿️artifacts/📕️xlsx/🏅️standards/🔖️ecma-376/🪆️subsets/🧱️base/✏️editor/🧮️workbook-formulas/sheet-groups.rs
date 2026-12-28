//! 🧮 Validated one-group-at-a-time inventory for an issued worksheet target.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::sheet_target::WorksheetTarget;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::{ArrayCreationVacancyCursor,ArrayGroupStatus,OverlapStorage};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{rectangle_overlap::growth::OverlapGrowth,revision::MaterializedRevisionView};

/// 🚦 The first pass validates all ranges; only the second pass exposes groups.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SheetGroupStep{Waiting,Progress,Ready,Complete}
/// 📍 One physical array anchor in the held authored worksheet.
pub struct SheetGroupRef<'a>{pub sheet_index:usize,pub sheet_name:&'a str,pub ordinal:usize,pub path:[usize;3],pub bounds:[u32;4]}
/// 📚 Retains both scan passes and all funded overlap backing under the original target.
pub struct SheetGroupWork<'a,'b,'c>{
    target:&'a WorksheetTarget<'b,'c>,cursor:ArrayCreationVacancyCursor,pending:Option<OverlapStorage>,growth:Option<OverlapGrowth>,ordinal:usize,phase:u8,settled:bool,
}
impl Drop for SheetGroupWork<'_, '_, '_>{fn drop(&mut self){assert!(std::thread::panicking()||self.growth.is_none()&&self.cursor.next_release_bytes()==0,"sheet group backing requires original retirement")}}
impl<'a,'b,'c> SheetGroupWork<'a,'b,'c>{
    /// 📏 Quotes fixed source-bound scan admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds both scans to one exact issued worksheet target.
    pub fn receive(target:&'a WorksheetTarget<'b,'c>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if target.target(cx)?.is_none()||output.is_some(){return Err(ValueError::invariant("sheet group target absent").into())}let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{target,cursor:ArrayCreationVacancyCursor::new((1,0,1,0)),pending:None,growth:None,ordinal:0,phase:0,settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||self.phase>=6||self.target.target(cx)?.is_none(){return Err(ValueError::invariant("sheet group source changed"))}Ok(())}
    pub(super) fn same_workbook(&self,authority:&super::workbook_source::WorkbookEntryAuthority<'c>,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;self.target.same_workbook(authority,cx)}
    pub(super) fn completed(&self,cx:&StepContext<'_>)->Result<Option<(usize,usize)>,ValueError>{self.current(cx)?;if self.phase!=5{return Ok(None)}let target=self.target.target(cx)?.ok_or_else(||ValueError::invariant("sheet group target absent"))?;Ok(Some((target.sheet_index,self.ordinal)))}
    /// 📏 Quotes the next scan, allocation, validation cleanup or held group acknowledgement.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.settled||self.phase>=6{return Err(ValueError::invariant("sheet group requires retirement"))}
        if let Some(growth)=self.growth.as_ref(){if !growth.is_complete(){let mut d=self.cursor.growth_demand(growth)?;d.copy_bytes+=size_of::<bool>();return Ok(d)}return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<Option<OverlapStorage>>()+size_of::<bool>(),depth:1,..Default::default()})}
        if self.pending.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<bool>(),depth:1,..Default::default()})}
        if self.phase==2{let release=self.cursor.next_release_bytes();return Ok(if release>0{RetirementDemand{copy_bytes:self.cursor.next_release_copy_bytes()+size_of::<bool>(),release_bytes:release,depth:1,..Default::default()}}else{RetirementDemand{copy_bytes:size_of::<ArrayCreationVacancyCursor>()+size_of::<u8>()+size_of::<bool>(),depth:1,..Default::default()}})}
        Ok(RetirementDemand{copy_bytes:size_of::<ArrayCreationVacancyCursor>()+size_of::<Option<OverlapStorage>>()+size_of::<usize>()+size_of::<u8>()+size_of::<bool>(),depth:1,..Default::default()})
    }
    /// 📍 Borrows a group only after the whole effective worksheet has validated.
    pub fn group<'d>(&'d self,cx:&StepContext<'_>)->Result<Option<SheetGroupRef<'d>>,ValueError>{
        self.current(cx)?;if self.phase!=4{return Ok(None)}let Some((position,bounds))=self.cursor.ready_group() else{return Ok(None)};let target=self.target.target(cx)?.ok_or_else(||ValueError::invariant("sheet group target absent"))?;Ok(Some(SheetGroupRef{sheet_index:target.sheet_index,sheet_name:target.name,ordinal:self.ordinal,path:position.path,bounds}))
    }
    /// 🔐 Checks membership against the same held worksheet target and validated group.
    pub(super) fn contains_held_cell(&self,cell:&super::sheet_cells::SheetCellWork<'_,'_,'_>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        self.current(cx)?;
        if !std::ptr::eq(self.target as *const _ as *const (),cell.target as *const _ as *const ()){return Ok(false)}
        let group=self.group(cx)?.ok_or_else(||ValueError::invariant("sheet group is not held"))?;
        let cell=cell.cell(cx)?.ok_or_else(||ValueError::invariant("sheet cell is not held"))?;
        let [first_row,first_col,last_row,last_col]=group.bounds;
        Ok((first_row..=last_row).contains(&cell.position.row)&&(first_col..=last_col).contains(&cell.position.col))
    }
    /// ➡️ Advances only after the caller has consumed the held group.
    pub fn acknowledge(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.phase!=4||self.cursor.ready_group().is_none(){return Err(ValueError::invariant("sheet group absent").into())}let next=self.ordinal.checked_add(1).ok_or_else(||ValueError::invariant("sheet group ordinal overflow"))?;let demand=self.demand()?;if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.cursor.acknowledge_group();self.ordinal=next;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// ⏭ Performs one paid scan, growth or validation-retirement step.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<SheetGroupStep,OriginalTurnFailure>{
        use SheetGroupStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.phase==5{return Ok(S::Complete)}if self.phase==4&&self.cursor.ready_group().is_some(){return Ok(S::Ready)}
        let target=self.target.target(cx)?.ok_or_else(||ValueError::invariant("sheet group target absent"))?;let insertion=self.target.insertion_view(cx)?;let demand=self.demand()?;if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((mut turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|{
            if self.growth.as_ref().is_some_and(|g|!g.is_complete()){
                let mut turn=self.cursor.advance_growth(self.growth.as_mut().expect("growth checked"),effect);if turn.work>0{self.settled=false;match &mut turn.result{Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p.copied_bytes+=size_of::<bool>(),Err(error)=>{let mut p=error.retained_progress();p.copied_items=1;p.copied_bytes+=size_of::<bool>();*error=std::mem::replace(error,ValueError::invariant("sheet group growth failed")).with_retained_progress(p)}}}return turn
            }
            let result=(||->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                if self.growth.is_some(){self.growth=None;self.pending=None}
                else if let Some(storage)=self.pending{self.growth=Some(self.cursor.select_growth(storage).map_err(|error|error.with_retained_progress(progress))?)}
                else if self.phase==1{self.cursor.begin_retirement();self.phase=2}
                else if self.phase==2{let release=self.cursor.next_release_bytes();if release>0{progress.released_bytes=self.cursor.release_storage(release);if progress.released_bytes!=release{return Err(ValueError::invariant("sheet group release changed").with_retained_progress(progress))}}else if !self.cursor.retirement_ready(){self.cursor.take_retirement_diagnostic();}else{self.cursor=ArrayCreationVacancyCursor::new_streaming();self.phase=4}}
                else{let (_,status)=match insertion.as_ref(){Some(view)=>self.cursor.advance_membership_in(view,1),None=>self.cursor.advance_membership_in(&MaterializedRevisionView::new(target.root),1)}.map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;
                    match status{ArrayGroupStatus::NeedStorage(storage)=>self.pending=Some(storage),ArrayGroupStatus::Complete=>self.phase=if self.phase==0{1}else{5},ArrayGroupStatus::Progress|ArrayGroupStatus::NeedBudget(_)=>{}}}
                Ok(RetainedCloneStep::Complete(progress))})();RetainedWorkOutcome{result,work:0}
        })? else{return Ok(S::Waiting)};turn.work=turn.work.max(work);receive_original_retained_work(cx,turn)?;self.settled=true;if self.phase==5{Ok(S::Complete)}else if self.phase==4&&self.cursor.ready_group().is_some(){Ok(S::Ready)}else{Ok(S::Progress)}
    }
    /// 📏 Quotes one cancellation, scratch release or final frame handback.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if let Some(growth)=self.growth.as_ref(){if !growth.terminal_is_empty(){let mut d=growth.close_demand()?;d.copy_bytes+=size_of::<bool>();return Ok(d)}return Ok(RetirementDemand{copy_bytes:size_of::<Option<OverlapGrowth>>()+size_of::<bool>(),depth:1,..Default::default()})}
        if !self.cursor.is_retiring(){return Ok(RetirementDemand{copy_bytes:size_of::<ArrayCreationVacancyCursor>()+size_of::<u8>()+size_of::<bool>(),depth:1,..Default::default()})}
        let release=self.cursor.next_release_bytes();if release>0{return Ok(RetirementDemand{copy_bytes:self.cursor.next_release_copy_bytes()+size_of::<bool>(),release_bytes:release,depth:1,..Default::default()})}
        if !self.cursor.retirement_ready(){return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<&'static str>>()+size_of::<bool>(),depth:1,..Default::default()})}Ok(RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()})
    }
    /// ♻️ Returns one owned allocation or the empty frame under the original stale-safe issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.target.retirement_read(cx)?;let demand=value.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((mut turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|{
            if output.as_ref().expect("sheet group checked").growth.as_ref().is_some_and(|g|!g.terminal_is_empty()){let value=output.as_mut().expect("sheet group checked");let mut turn=value.growth.as_mut().expect("growth checked").close_step(effect);if turn.work>0{value.settled=false;match &mut turn.result{Ok(RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p))=>p.copied_bytes+=size_of::<bool>(),Err(error)=>{let mut p=error.retained_progress();p.copied_items=1;p.copied_bytes+=size_of::<bool>();*error=std::mem::replace(error,ValueError::invariant("sheet group close failed")).with_retained_progress(p)}}}return turn}
            let result=(||->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let value=output.as_mut().expect("sheet group checked");value.settled=false;let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                if value.growth.is_some(){value.growth=None}else if !value.cursor.is_retiring(){value.cursor.begin_retirement();value.phase=6}else if demand.release_bytes>0{progress.released_bytes=value.cursor.release_storage(demand.release_bytes);if progress.released_bytes!=demand.release_bytes{return Err(ValueError::invariant("sheet group release changed").with_retained_progress(progress))}}else if !value.cursor.retirement_ready(){value.cursor.take_retirement_diagnostic();}else{*output=None}Ok(RetainedCloneStep::Complete(progress))})();RetainedWorkOutcome{result,work:0}
        })? else{return Ok(false)};turn.work=turn.work.max(work);receive_original_retained_work(cx,turn)?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_none())
    }
}
