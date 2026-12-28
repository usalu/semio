//! 🔎 Source-bound discovery of the first shared-formula master.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::formula_cell::{FormulaCellKind,FormulaCellWork,FormulaScan};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{MaterializedRevisionView,XmlRevisionView};

/// 🚦 The first matching physical master is held, or exhaustion proves an orphan.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SharedMasterStep{Waiting,Progress,Ready,Missing}
/// 🧷 Retains the exact follower and enumerates its complete effective worksheet from the start.
pub struct SharedMasterWork<'a,'b,'c,'d,'e>{pub(super) follower:&'a FormulaCellWork<'b,'c,'d,'e>,cursor:WorksheetCellCursor,candidate:Option<WorksheetCellPosition>,pub(super) scan:FormulaScan,offset:usize,master:Option<WorksheetCellPosition>,complete:bool,settled:bool}
impl<'a,'b,'c,'d,'e> SharedMasterWork<'a,'b,'c,'d,'e>{
    /// 📏 Quotes fixed discovery custody.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds to an indexed shared follower under its original issuer.
    pub fn receive(follower:&'a FormulaCellWork<'b,'c,'d,'e>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if output.is_some()||follower.kind(cx)?!=Some(FormulaCellKind::SharedFollower){return Err(ValueError::invariant("shared follower absent").into())}let d=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{follower,cursor:Default::default(),candidate:None,scan:Default::default(),offset:0,master:None,complete:false,settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||self.follower.kind(cx)?!=Some(FormulaCellKind::SharedFollower){return Err(ValueError::invariant("shared follower source changed"))}Ok(())}
    fn scan_in<V:XmlRevisionView>(&mut self,view:&V,path:[usize;3],expected:&str)->Result<(),&'static str>{
        let Some(candidate)=self.candidate else{match self.cursor.advance_in(view,1)?.1{WorksheetCellStatus::Cell(position)=>self.candidate=Some(position),WorksheetCellStatus::Complete=>self.complete=true,_=>{}}return Ok(())};
        if self.scan.result().is_none(){self.scan.advance(view,candidate.path,expected)?;return Ok(())}if self.scan.result()!=Some(FormulaCellKind::SharedMaster){self.candidate=None;self.scan=Default::default();return Ok(())}
        let wanted=self.follower.scan.index_in(view,path)?.ok_or("shared follower index absent")?;let actual=self.scan.index_in(view,candidate.path)?.ok_or("shared master index absent")?;
        if wanted.len()!=actual.len(){self.candidate=None;self.scan=Default::default();self.offset=0;return Ok(())}if self.offset<wanted.len(){if wanted.as_bytes()[self.offset]!=actual.as_bytes()[self.offset]{self.candidate=None;self.scan=Default::default();self.offset=0;return Ok(())}self.offset+=1}if self.offset==wanted.len(){self.master=Some(candidate);self.complete=true}Ok(())
    }
    /// 📏 Quotes one cursor, formula, or index-byte transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<FormulaScan>()+2*size_of::<Option<WorksheetCellPosition>>()+size_of::<usize>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Scans the original effective worksheet in physical order, including cells after the follower.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<SharedMasterStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.complete{return Ok(if self.master.is_some(){SharedMasterStep::Ready}else{SharedMasterStep::Missing})}let cell=self.follower.cell.cell(cx)?.ok_or_else(||ValueError::invariant("shared follower absent"))?;let expected=self.follower.cell.cursor.namespace(cell.original_root).ok_or_else(||ValueError::invariant("worksheet namespace absent"))?;let insertion=self.follower.cell.target.insertion_view(cx)?;let d=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(SharedMasterStep::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};match insertion.as_ref(){Some(view)=>self.scan_in(view,cell.position.path,expected),None=>self.scan_in(&MaterializedRevisionView::new(cell.original_root),cell.position.path,expected)}.map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(SharedMasterStep::Waiting)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(if self.complete{if self.master.is_some(){SharedMasterStep::Ready}else{SharedMasterStep::Missing}}else{SharedMasterStep::Progress})
    }
    /// 📍 Borrows the authenticated physical master position after discovery.
    pub fn master(&self,cx:&StepContext<'_>)->Result<Option<WorksheetCellPosition>,ValueError>{self.current(cx)?;Ok(self.master)}
    /// ♻️ Returns the allocation-free discovery frame under the original issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.follower.cell.target.retirement_read(cx)?;let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(d)?{return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())}
}
