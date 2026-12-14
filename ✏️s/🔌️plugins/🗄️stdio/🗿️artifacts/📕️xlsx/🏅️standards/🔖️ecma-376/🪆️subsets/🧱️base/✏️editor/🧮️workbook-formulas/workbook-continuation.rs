//! 📘 Movable original-issued workbook entry continuation.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use super::workbook_source::{WorkbookSource,WorkbookSourceStep,WorkbookEntryAuthority};
/// 🧷 Owns a workbook source and its held-entry authority without a self-borrow.
pub struct WorkbookEntryContinuation<'a>{binding:OriginalSourceBinding,source:Option<WorkbookSource<'a>>,entry:Option<WorkbookEntryAuthority<'a>>,acknowledging:bool,settled:bool}
impl<'a> WorkbookEntryContinuation<'a>{
    /// 📏 Quotes movement of the existing original source into the continuation.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<WorkbookSource<'a>>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Takes the original source without cloning its proof or path.
    pub fn receive(source:&mut Option<WorkbookSource<'a>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;source.as_ref().ok_or_else(||ValueError::invariant("workbook continuation source absent"))?.current(cx)?;if output.is_some(){return Err(ValueError::invariant("workbook continuation occupied").into())}let binding=OriginalSourceBinding::borrow(cx);let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{binding,source:source.take(),entry:None,acknowledging:false,settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<&WorkbookSource<'a>,ValueError>{if !self.settled||!self.binding.matches(cx){return Err(ValueError::invariant("workbook continuation receipt requires retirement"))}let source=self.source.as_ref().ok_or_else(||ValueError::invariant("workbook continuation source absent"))?;source.current(cx)?;if let Some(entry)=self.entry.as_ref(){if !entry.matches(source,cx)?{return Err(ValueError::invariant("workbook continuation entry changed"))}}Ok(source)}
    pub(super) fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !cx.original_retirement_active()||!self.binding.matches(cx){return Err(ValueError::invariant("workbook continuation retirement source changed"))}self.source.as_ref().ok_or_else(||ValueError::invariant("workbook continuation source absent"))?.retirement_read(cx)}
    /// 📏 Quotes the next physical workbook or entry-authority turn.
    pub fn demand(&self,cx:&StepContext<'_>)->Result<RetirementDemand,ValueError>{let source=self.current(cx)?;if self.entry.is_none()&&source.entry(cx)?.is_some(){Ok(WorkbookEntryAuthority::birth_demand())}else{Ok(WorkbookSource::demand())}}
    /// ⏭ Advances the workbook and captures a ready entry in a separate paid turn.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<WorkbookSourceStep,OriginalTurnFailure>{
        self.current(cx)?;if self.acknowledging{return Err(ValueError::invariant("workbook acknowledgement pending").into())}if self.entry.is_some(){return Ok(WorkbookSourceStep::Entry)}
        let source=self.source.as_mut().expect("source checked");if source.entry(cx)?.is_some(){return Ok(if source.capture_entry(&mut self.entry,cx)?{WorkbookSourceStep::Entry}else{WorkbookSourceStep::Waiting})}Ok(match source.advance(cx)?{WorkbookSourceStep::Entry=>WorkbookSourceStep::Progress,step=>step})
    }
    /// 🔁 Exchanges an undersized caller-funded workbook path without restarting discovery.
    pub fn exchange_path(&mut self,next:&mut Option<&'a mut [u8]>,old:&mut Option<&'a mut [u8]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;if self.entry.is_some()||self.acknowledging{return Err(ValueError::invariant("workbook continuation path is held").into())}self.source.as_mut().expect("source checked").exchange_path(next,old,cx)
    }
    /// 📍 Borrows an entry only after its movable authority has settled.
    pub fn entry<'b>(&'b self,cx:&StepContext<'_>)->Result<Option<(usize,&'b str,&'b str)>,ValueError>{let source=self.current(cx)?;if self.acknowledging{return Err(ValueError::invariant("workbook acknowledgement pending"))}if self.entry.is_none(){return Ok(None)}source.entry(cx)}
    /// 🔐 Borrows the paid entry identity without borrowing the contained source.
    pub fn authority(&self,cx:&StepContext<'_>)->Result<&WorkbookEntryAuthority<'a>,ValueError>{self.current(cx)?;if self.acknowledging{return Err(ValueError::invariant("workbook acknowledgement pending"))}self.entry.as_ref().ok_or_else(||ValueError::invariant("workbook continuation entry absent"))}
    /// 🔐 Borrows the current source for a child while retaining its authority.
    pub fn source(&self,cx:&StepContext<'_>)->Result<&WorkbookSource<'a>,ValueError>{let source=self.current(cx)?;if self.acknowledging||self.entry.is_none(){return Err(ValueError::invariant("workbook continuation entry absent"))}Ok(source)}
    /// 📏 Quotes the current acknowledgement phase.
    pub fn acknowledgement_demand(&self)->RetirementDemand{if self.acknowledging&&self.entry.is_some(){WorkbookSource::captured_acknowledgement_demand()}else{RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()}}}
    /// ➡️ Arms acknowledgement, retires the authority with the source entry, then disarms.
    pub fn acknowledge(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;
        if self.acknowledging {
            let source=self.source.as_mut().expect("source checked");if self.entry.is_some(){source.acknowledge_captured(&mut self.entry,cx)?;return Ok(false)}
        }else if self.entry.is_none(){return Err(ValueError::invariant("workbook continuation entry absent").into())}
        let demand=RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()};if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.acknowledging=!self.acknowledging;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(!self.acknowledging)
    }
    pub(super) fn raw_source(&self,cx:&StepContext<'_>)->Result<&WorkbookSource<'a>,ValueError>{self.current(cx)}
    pub(super) fn entry_acknowledged(&self,cx:&StepContext<'_>)->Result<bool,ValueError>{let source=self.current(cx)?;Ok(!self.acknowledging&&self.entry.is_none()&&source.entry(cx)?.is_none())}
    /// 📏 Quotes one authority, source or empty-frame retirement.
    pub fn close_demand(&self)->RetirementDemand{if self.entry.is_some(){WorkbookEntryAuthority::close_demand()}else if self.source.is_some(){WorkbookSource::close_demand()}else{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}}
    /// ♻️ Returns each owner to the original issuer, including after staleness.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_mut() else{return Ok(true)};if !cx.original_retirement_active()||!value.binding.matches(cx){return Err(ValueError::invariant("workbook continuation retirement source changed").into())}
        if value.entry.is_some(){WorkbookEntryAuthority::close(&mut value.entry,cx)?;return Ok(false)}if value.source.is_some(){WorkbookSource::close(&mut value.source,cx)?;return Ok(false)}
        let demand=value.close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
