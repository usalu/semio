//! 🧮 Source-bound classification of a held physical worksheet cell.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::sheet_cells::SheetCellWork;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{revision::MaterializedRevisionView};

pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::FormulaCellKind;
pub(super) use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::FormulaScan;
/// 🚦 A completed result stays held while the original cell remains held.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FormulaCellStep{Waiting,Progress,Ready}
/// 🧷 Borrows a held cell for every scan and prevents its acknowledgement until close.
pub struct FormulaCellWork<'a,'b,'c,'d>{pub(super) cell:&'a SheetCellWork<'b,'c,'d>,pub(super) scan:FormulaScan,settled:bool}
impl<'a,'b,'c,'d> FormulaCellWork<'a,'b,'c,'d>{
    /// 📏 Quotes fixed classification custody.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds classification to one held, source-authenticated cell.
    pub fn receive(cell:&'a SheetCellWork<'b,'c,'d>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if cell.cell(cx)?.is_none()||output.is_some(){return Err(ValueError::invariant("formula cell absent").into())}let d=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{cell,scan:Default::default(),settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||self.cell.cell(cx)?.is_none(){return Err(ValueError::invariant("formula cell source changed"))}Ok(())}
    /// 📏 Quotes one fixed cursor transition.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<FormulaScan>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// ⏭️ Scans one element, namespace unit, attribute or formula-text child.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<FormulaCellStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.scan.result().is_some(){return Ok(FormulaCellStep::Ready)}let cell=self.cell.cell(cx)?.ok_or_else(||ValueError::invariant("formula cell absent"))?;let expected=self.cell.cursor.namespace(cell.original_root).ok_or_else(||ValueError::invariant("formula worksheet namespace absent"))?;let insertion=self.cell.target.insertion_view(cx)?;let d=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(d){return Ok(FormulaCellStep::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};match insertion.as_ref(){Some(view)=>self.scan.advance(view,cell.position.path,expected),None=>self.scan.advance(&MaterializedRevisionView::new(cell.original_root),cell.position.path,expected)}.map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(FormulaCellStep::Waiting)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(if self.scan.result().is_some(){FormulaCellStep::Ready}else{FormulaCellStep::Progress})
    }
    /// 🔎 Reports only formula shape; cached values never replace a formula.
    pub fn kind(&self,cx:&StepContext<'_>)->Result<Option<FormulaCellKind>,ValueError>{self.current(cx)?;Ok(self.scan.result())}
    /// ♻️ Returns the allocation-free classifier on its original retirement issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.cell.target.retirement_read(cx)?;let d=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(d)?{return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())}
}
