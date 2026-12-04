//! 🔗 Original-source control birth, handback and retirement for the cell revision driver.
use super::{CellRevisionInput,CellRevisionOutput,CellRevisionTurnOutput,RevisionPollTurn,birth::{CellRevisionBirth,CellFutureCandidate},driver::CellRevisionDriver};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::control::{ControlBirth,ControlClose,clone_control,clone_control_demand};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use std::{mem::size_of,sync::{Arc,Mutex}};

type Control=Arc<Mutex<RevisionPollTurn>>;
/// 🧷 Keeps the original framework control birth and both aliases in paid custody.
pub struct CellRevisionControl<'a>{
    authority:CellRevisionInput<'a>,birth:Option<ControlBirth>,original:Option<Control>,alias:Option<Control>,closing:Option<ControlClose>,
    settled:bool,close_only:bool,recovery:Option<RetainedCloneProgress>,
}
impl Drop for CellRevisionControl<'_>{
    fn drop(&mut self){assert!(std::thread::panicking()||self.birth.is_none()&&self.original.is_none()&&self.alias.is_none()&&self.closing.is_none()&&self.recovery.is_none(),"cell control needs original retirement")}
}
impl<'a> CellRevisionControl<'a>{
    /// 📏 Quotes fixed original control-frame admission.
    pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds control custody to the exact authenticated cell request.
    pub fn receive(input:&CellRevisionInput<'a>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;input.current(cx)?;
        if output.is_some(){return Err(ValueError::invariant("cell control frame occupied").into())}
        let demand=Self::receive_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}input.current(cx)?;
            *output=Some(Self{authority:*input,birth:None,original:None,alias:None,closing:None,settled:false,close_only:false,recovery:None});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<&super::OriginalWorksheetRead,ValueError>{
        if !self.settled||self.close_only||self.recovery.is_some(){return Err(ValueError::invariant("cell control requires original retirement"))}self.authority.current(cx)
    }
    /// 🌱 Starts the existing original-source shared-control birth.
    pub fn receive_birth(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;let authority=self.authority;let read=authority.current(cx)?;ControlBirth::receive(read,&mut self.birth,cx)
    }
    /// 📏 Quotes the current real shared-control construction phase.
    pub fn birth_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        self.birth.as_ref().ok_or_else(||ValueError::invariant("cell control birth absent"))?.demand()
    }
    /// ⏭️ Advances one original framework allocation or publication phase.
    pub fn advance_birth(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;let authority=self.authority;let read=authority.current(cx)?;self.birth.as_mut().ok_or_else(||ValueError::invariant("cell control birth absent"))?.step(read,cx)
    }
    /// 📤 Transfers the original published Arc into this frame.
    pub fn take_original(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;let authority=self.authority;let read=authority.current(cx)?;self.birth.as_mut().ok_or_else(||ValueError::invariant("cell control birth absent"))?.take_output(read,cx,&mut self.original)
    }
    /// 🪢 Creates exactly one separately funded control alias.
    pub fn clone_alias(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;let authority=self.authority;let read=authority.current(cx)?;let birth=self.birth.as_ref().ok_or_else(||ValueError::invariant("cell control birth absent"))?;
        let original=self.original.as_ref().ok_or_else(||ValueError::invariant("cell original control absent"))?;clone_control(birth,read,original,&mut self.alias,cx)
    }
    /// 📏 Quotes the separately funded original alias.
    pub fn alias_demand()->RetirementDemand{clone_control_demand()}
    /// 🏗️ Reserves future storage without moving the original control.
    pub fn allocate_future(&mut self,birth:&mut CellRevisionBirth<'a>,input:&Option<CellRevisionInput<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;if input.as_ref().is_none_or(|value|!self.authority.same_source(value)){return Err(ValueError::invariant("cell control request changed").into())}birth.allocate(input,&self.original,cx)
    }
    /// 📤 Moves the exact original control into the prepaid future.
    pub fn publish_future(&mut self,birth:&mut CellRevisionBirth<'a>,input:&mut Option<CellRevisionInput<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.current(cx)?;if input.as_ref().is_none_or(|value|!self.authority.same_source(value)){return Err(ValueError::invariant("cell control request changed").into())}birth.publish(input,&mut self.original,cx)
    }
    /// 📥 Admits the exact separately funded alias to its original driver.
    pub fn receive_driver(&mut self,candidate:&mut Option<CellFutureCandidate<'a>>,driver:&mut Option<CellRevisionDriver<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settled||self.recovery.is_some(){return Err(ValueError::invariant("cell control receipt requires recovery").into())}if cx.original_retirement_active(){self.authority.proof.retirement_read(cx)?;}else{self.current(cx)?;}CellRevisionDriver::receive(candidate,&mut self.alias,driver,cx)
    }
    /// 📤 Receives the driver's exact alias on original retirement.
    pub fn return_alias(&mut self,driver:&mut CellRevisionDriver<'a>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.authority.proof.retirement_read(cx)?;driver.take_control(&mut self.alias,cx)
    }
    /// 📤 Splits the returned proof and the future's original control owner.
    pub fn split_result(&mut self,result:&mut Option<CellRevisionTurnOutput<'a>>,proof:&mut Option<CellRevisionOutput<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.authority.proof.retirement_read(cx)?;
        if !self.settled||self.recovery.is_some()||self.original.is_some()||proof.is_some(){return Err(ValueError::invariant("cell result handback slots changed").into())}
        let Some(value)=result.as_ref() else{return Ok(false)};
        if !value.proof.input.same_source(&self.authority)||self.alias.as_ref().is_none_or(|alias|!Arc::ptr_eq(alias,&value.control)){return Err(ValueError::invariant("cell result handback source changed").into())}
        let mut demand=CellRevisionTurnOutput::split_demand();demand.copy_bytes+=2*size_of::<bool>();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result_turn,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.settled=false;let value=result.take().expect("cell result checked");*proof=Some(value.proof);self.original=Some(value.control);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result:result_turn,work:units})?;self.settled=true;Ok(result.is_none())
    }
    /// ♻️ Reconciles a refused driver metadata turn against the retained alias.
    pub fn recover_driver_metadata(&mut self,driver:&mut CellRevisionDriver<'a>,result:&Option<CellRevisionTurnOutput<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.authority.proof.retirement_read(cx)?;driver.recover_metadata_for_close(result,&self.alias,cx)
    }
    /// 📏 Quotes acknowledgement of a refused control-frame handoff.
    pub fn recovery_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<RetainedCloneProgress>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Reconciles an already recorded frame receipt and permits only close.
    pub fn recover_for_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.authority.proof.retirement_read(cx)?;
        if self.settled&&self.recovery.is_none(){return Ok(true)}
        let demand=Self::recovery_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.close_only=true;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;self.settled=true;Ok(true)
    }
    /// 📏 Quotes one partial birth, returned alias or empty owner retirement.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        if !self.settled||self.recovery.is_some(){return Ok(Self::recovery_demand())}
        if !self.close_only{return Ok(RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()})}
        if let Some(close)=self.closing.as_ref(){return if close.is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlClose>>()+2*size_of::<bool>(),depth:1,..Default::default()})}else{Ok(close.demand())}}
        let Some(birth)=self.birth.as_ref() else{return Ok(Default::default())};
        if birth.recovery_demand().copy_bytes!=0{return Ok(birth.recovery_demand())}
        if birth.is_published(){return Ok(ControlBirth::output_demand())}
        if self.original.is_some()||self.alias.is_some(){return Ok(ControlClose::receive_demand())}
        if birth.is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlBirth>>()+2*size_of::<bool>(),depth:1,..Default::default()})}
        let demand=birth.close_demand()?;if demand.copy_bytes==0&&demand.release_bytes==0{return Err(ValueError::invariant("cell controls have not returned"))}Ok(demand)
    }
    /// ♻️ Retires one actual framework control owner or allocation.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let proof=self.authority.proof;let read=proof.retirement_read(cx)?;
        if !self.settled||self.recovery.is_some(){self.recover_for_close(cx)?;return Ok(false)}
        if !self.close_only{
            let demand=self.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
            let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;self.close_only=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.settled=true;return Ok(false)
        }
        if self.closing.as_ref().is_some_and(|value|!value.is_empty()){self.closing.as_mut().expect("control close checked").step(cx)?;return Ok(false)}
        if self.closing.is_some(){
            let demand=self.close_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
            let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;drop(self.closing.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.settled=true;return Ok(false)
        }
        let Some(birth)=self.birth.as_mut() else{return Ok(true)};
        if birth.recovery_demand().copy_bytes!=0{birth.recover_for_close(cx)?;return Ok(false)}
        if birth.is_published(){birth.take_output_for_close(read,cx,&mut self.original)?;return Ok(false)}
        if self.original.is_some()||self.alias.is_some(){
            if self.original.is_some(){ControlClose::receive(birth,read,&mut self.original,&mut self.alias,&mut self.closing,cx)?;}
            else{ControlClose::receive(birth,read,&mut self.alias,&mut self.original,&mut self.closing,cx)?;}
            return Ok(false)
        }
        if !birth.is_empty(){let done=birth.close_step(cx)?;if done&&!birth.is_empty(){return Err(ValueError::invariant("cell controls have not returned").into())}return Ok(false)}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<ControlBirth>>()+2*size_of::<bool>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;drop(self.birth.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.settled=true;Ok(self.birth.is_none())
    }
    /// 📏 Quotes the final empty control frame.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Returns the empty frame to its original issuer.
    pub fn retire(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.authority.proof.retirement_read(cx)?;
        if value.birth.is_some()||value.original.is_some()||value.alias.is_some()||value.closing.is_some()||!value.settled||value.recovery.is_some(){return Err(ValueError::invariant("cell control retirement incomplete").into())}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}drop(output.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}
