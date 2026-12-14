//! 📋 Source-authenticated physical cell frontier for workbook formula projection.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::{sheet_target::WorksheetTarget,workbook_inventory::WorkbookInventoryContinuation};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{MaterializedRevisionView,XmlNode};

/// 🚦 A cell remains held until explicitly acknowledged.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SheetCellStep{Waiting,Progress,Ready,Complete}
/// 📍 Authenticated effective coordinate and original worksheet before-image.
pub struct SheetCellRef<'a>{pub sheet_index:usize,pub sheet_name:&'a str,pub part_index:usize,pub part_path:&'a [u8],pub position:WorksheetCellPosition,pub original_root:&'a XmlNode}
/// 🌳 Distinguishes an original held cell from a virtual insertion view.
pub enum SheetCellView<'a>{Missing,Staged,Materialized(SheetCellRef<'a>)}
/// 🧷 Holds the exact completed workbook inventory and an issued worksheet target.
pub struct SheetCellWork<'a,'b,'c>{inventory:&'a WorkbookInventoryContinuation<'c>,pub(super) target:&'a WorksheetTarget<'b,'c>,pub(super) cursor:WorksheetCellCursor,ready:Option<WorksheetCellPosition>,complete:bool,settled:bool}
impl<'a,'b,'c> SheetCellWork<'a,'b,'c>{
    /// 📏 Quotes custody of the original target and checked cursor.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds to a certified complete inventory and the same original issued worksheet.
    pub fn receive(inventory:&'a WorkbookInventoryContinuation<'c>,target:&'a WorksheetTarget<'b,'c>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if output.is_some()||target.target(cx)?.is_none()||!inventory.authorizes_target(target,cx)?{return Err(ValueError::invariant("sheet cell source changed").into())}let d=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{inventory,target,cursor:Default::default(),ready:None,complete:false,settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||!self.inventory.authorizes_target(self.target,cx)?||self.target.target(cx)?.is_none(){return Err(ValueError::invariant("sheet cell source changed"))}Ok(())}
    /// 📏 Quotes one checked worksheet cursor transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetCellCursor>()+size_of::<Option<WorksheetCellPosition>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Advances in effective physical order under one original work unit.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<SheetCellStep,OriginalTurnFailure>{
        use SheetCellStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.ready.is_some(){return Ok(S::Ready)}if self.complete{return Ok(S::Complete)}let target=self.target.target(cx)?.ok_or_else(||ValueError::invariant("sheet cell target absent"))?;let insertion=self.target.insertion_view(cx)?;let d=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};let (_,status)=match insertion.as_ref(){Some(view)=>self.cursor.advance_in(view,1),None=>self.cursor.advance_in(&MaterializedRevisionView::new(target.root),1)}.map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;match status{WorksheetCellStatus::Cell(position)=>self.ready=Some(position),WorksheetCellStatus::Complete=>self.complete=true,_=>{}}Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(S::Waiting)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(if self.ready.is_some(){S::Ready}else if self.complete{S::Complete}else{S::Progress})
    }
    /// 🔎 Borrows the held coordinate and exact original worksheet before-image.
    pub fn cell(&self,cx:&StepContext<'_>)->Result<Option<SheetCellRef<'_>>,ValueError>{self.current(cx)?;let Some(position)=self.ready else{return Ok(None)};let target=self.target.target(cx)?.ok_or_else(||ValueError::invariant("sheet cell target absent"))?;Ok(Some(SheetCellRef{sheet_index:target.sheet_index,sheet_name:target.name,part_index:target.part_index,part_path:target.path,position,original_root:target.root}))}
    /// 🔐 Borrows a held cell only when its path is in this exact materialized Original read.
    pub fn materialized_cell(&self,read:&super::OriginalWorksheetRead,cx:&StepContext<'_>)->Result<SheetCellView<'_>,ValueError>{
        self.current(cx)?;if !self.target.matches_read(read,cx)?{return Err(ValueError::invariant("sheet cell Original read changed"))}
        let Some(cell)=self.cell(cx)? else{return Ok(SheetCellView::Missing)};
        if self.target.insertion_view(cx)?.is_some(){return Ok(SheetCellView::Staged)}
        let root=read.snapshot().xml_parts.get(cell.part_index).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("sheet cell Original root absent"))?;
        if !std::ptr::eq(root,cell.original_root){return Err(ValueError::invariant("sheet cell Original root changed"))}Ok(SheetCellView::Materialized(cell))
    }
    /// ♻️ Verifies the held cell's original issuer for stale-safe retirement.
    pub fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.target.retirement_read(cx)}
    /// ➡️ Releases exactly one held cell after its consumer has processed it.
    pub fn acknowledge(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.current(cx)?;if self.ready.is_none(){return Err(ValueError::invariant("sheet cell absent").into())}let d=RetirementDemand{copy_bytes:size_of::<Option<WorksheetCellPosition>>()+size_of::<bool>(),depth:1,..Default::default()};if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.ready=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)}
    /// ♻️ Returns the allocation-free frontier on its original retirement issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.target.retirement_read(cx)?;let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(d)?{return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())}
}
