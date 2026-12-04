//! 🏗️ Paid stable storage for the original staged-cell revision future.
use super::{CellRevisionInput,CellRevisionTurnOutput,RevisionPollTurn,future_layout,run};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use std::{alloc::{alloc,dealloc,Layout},future::Future,mem::{ManuallyDrop,size_of},pin::Pin,ptr::NonNull,sync::{Arc,Mutex}};

/// 🧷 A sealed future borrows only the immutable, externally pinned source proofs.
pub type CellRevisionFuture<'a>=Pin<Box<dyn Future<Output=CellRevisionTurnOutput<'a>>+Send+'a>>;
type Control=Arc<Mutex<RevisionPollTurn>>;

/// 📦 Retains the exact future allocation and its original shared-control identity.
pub struct CellFutureCandidate<'a>{
    pub(super) future:ManuallyDrop<Option<CellRevisionFuture<'a>>>,pub(super) authority:CellRevisionInput<'a>,
    pub(super) layout:Layout,pub(super) control:usize,pub(super) settled:bool,pub(super) close_only:bool,
}
impl Drop for CellFutureCandidate<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none(),"cell future candidate needs paid return")}}
/// 🧷 Reserves storage before moving any source or control owner.
pub struct CellRevisionBirth<'a>{
    vacant:Option<NonNull<u8>>,layout:Option<Layout>,authority:Option<CellRevisionInput<'a>>,input:usize,control:usize,
    future:ManuallyDrop<Option<CellRevisionFuture<'a>>>,unsettled:Option<RetainedCloneProgress>,recovery:Option<RetainedCloneProgress>,close_only:bool,output_outstanding:bool,
}
impl Default for CellRevisionBirth<'_>{fn default()->Self{Self{vacant:None,layout:None,authority:None,input:0,control:0,future:ManuallyDrop::new(None),unsettled:None,recovery:None,close_only:false,output_outstanding:false}}}
unsafe impl Send for CellRevisionBirth<'_>{}
impl Drop for CellRevisionBirth<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.vacant.is_none()&&self.future.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()&&!self.output_outstanding,"cell future birth needs paid retirement")}}
impl<'a> CellRevisionBirth<'a>{
    pub fn is_vacant(&self)->bool{self.vacant.is_some()}
    pub fn is_published(&self)->bool{self.future.is_some()}
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref().or(self.recovery.as_ref())}
    /// 📏 Quotes the exact uninitialized future storage and fixed original identities.
    pub fn allocation_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<CellRevisionInput<'a>>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),capacity_bytes:future_layout().size(),depth:1,..Default::default()}}
    /// 🎟️ Reserves the original future storage without moving the request or control.
    pub fn allocate(&mut self,input:&Option<CellRevisionInput<'a>>,control:&Option<Control>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.close_only||self.unsettled.is_some()||self.recovery.is_some()||self.future.is_some(){return Err(ValueError::invariant("cell future birth requires retirement").into())}
        let request=input.as_ref().ok_or_else(||ValueError::invariant("cell revision request absent"))?;request.current(cx)?;
        let control=control.as_ref().ok_or_else(||ValueError::invariant("cell revision control absent"))?;let input_id=std::ptr::from_ref(request) as usize;let control_id=Arc::as_ptr(control) as usize;
        if self.vacant.is_some(){if self.authority.as_ref().is_none_or(|value|!value.same_source(request))||self.input!=input_id||self.control!=control_id{return Err(ValueError::invariant("cell future owners changed").into())}return Ok(true)}
        let layout=future_layout();let demand=Self::allocation_demand();if layout.size()==0{return Err(ValueError::invariant("cell future layout is empty").into())}
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if effect.actual().is_some(){return Err(ValueError::invariant("cell future allocation marker occupied"))}
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}request.current(cx)?;
            *effect.actual()=Some(0);let pointer=NonNull::new(unsafe{alloc(layout)}).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"cell future allocation failed"))?;
            *effect.actual()=Some(layout.size());self.vacant=Some(pointer);self.layout=Some(layout);self.authority=Some(*request);self.input=input_id;self.control=control_id;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.unsettled=None;Ok(self.vacant.is_some())
    }
    /// 📏 Quotes initializing the already reserved allocation and moving both original headers.
    pub fn publication_demand(&self)->Result<RetirementDemand,ValueError>{
        let layout=self.layout.ok_or_else(||ValueError::invariant("cell future layout absent"))?;
        let copy=layout.size().checked_mul(2).and_then(|n|n.checked_add(size_of::<Option<CellRevisionInput<'a>>>()+size_of::<Option<Control>>()+size_of::<Option<CellRevisionFuture<'a>>>()+size_of::<Option<NonNull<u8>>>()+2*size_of::<Option<RetainedCloneProgress>>())).ok_or_else(||ValueError::invariant("cell future publication quote overflow"))?;
        Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})
    }
    /// 📤 Initializes the future in its exact paid allocation.
    pub fn publish(&mut self,input:&mut Option<CellRevisionInput<'a>>,control:&mut Option<Control>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.close_only||self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("cell future receipt requires retirement").into())}
        if self.future.is_some(){return Ok(true)}
        let request=input.as_ref().ok_or_else(||ValueError::invariant("cell revision request absent"))?;request.current(cx)?;
        let original=control.as_ref().ok_or_else(||ValueError::invariant("cell revision control absent"))?;
        if self.authority.as_ref().is_none_or(|value|!value.same_source(request))||self.input!=std::ptr::from_ref(request) as usize||self.control!=Arc::as_ptr(original) as usize||self.layout!=Some(future_layout())||self.vacant.is_none(){return Err(ValueError::invariant("cell future original owners changed").into())}
        let demand=self.publication_demand()?;if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            input.as_ref().expect("request checked").current(cx)?;
            let pointer=self.vacant.take().expect("future storage checked");
            fn write<'a,F:Future<Output=CellRevisionTurnOutput<'a>>+Send+'a>(pointer:NonNull<u8>,future:F)->CellRevisionFuture<'a>{
                let pointer=pointer.cast::<F>();unsafe{pointer.as_ptr().write(future)}
                let concrete=unsafe{Box::from_raw(pointer.as_ptr())};let erased:Box<dyn Future<Output=CellRevisionTurnOutput<'a>>+Send+'a>=concrete;unsafe{Pin::new_unchecked(erased)}
            }
            *self.future=Some(write(pointer,run(input.take().expect("request checked"),control.take().expect("control checked"))));
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.unsettled=None;Ok(self.future.is_some())
    }
    /// 📏 Quotes movement of the sealed worker into its candidate slot.
    pub fn output_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<CellRevisionFuture<'a>>>()+size_of::<Option<CellFutureCandidate<'a>>>()+size_of::<Option<Layout>>()+size_of::<Option<CellRevisionInput<'a>>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📦 Returns the sealed future without reallocating its storage.
    pub fn take_output(&mut self,output:&mut Option<CellFutureCandidate<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("cell future receipt requires recovery").into())}
        if output.is_some(){return Err(ValueError::invariant("cell future candidate occupied").into())}if self.future.is_none(){return Ok(false)}
        let authority=self.authority.ok_or_else(||ValueError::invariant("cell future authority absent"))?;
        if self.close_only{authority.proof.retirement_read(cx)?;}else{authority.current(cx)?;}
        let demand=Self::output_demand();let retiring=cx.original_retirement_active();
        if self.close_only&&!retiring{return Err(ValueError::invariant("cell future needs retirement").into())}
        if if retiring{cx.retirement_should_yield()||!cx.admit_work_step(demand)?}else{cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand)}{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=Some(CellFutureCandidate{future:ManuallyDrop::new(self.future.take()),authority,layout:self.layout.take().expect("layout checked"),control:self.control,settled:false,close_only:self.close_only});
            self.output_outstanding=true;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.unsettled=None;self.authority=None;self.input=0;self.control=0;self.output_outstanding=false;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// 📏 Quotes a new close-only acknowledgement without replaying the old effect.
    pub fn recovery_demand(&self)->RetirementDemand{if self.unsettled.is_none()&&self.recovery.is_none(){return RetirementDemand::default()}RetirementDemand{copy_bytes:3*size_of::<Option<RetainedCloneProgress>>()+4*size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Reconciles an already-recorded effect and permits only original retirement.
    pub fn recover_for_close(&mut self,candidate:&mut Option<CellFutureCandidate<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.unsettled.is_none()&&self.recovery.is_none(){return Ok(true)}
        let authority=self.authority.ok_or_else(||ValueError::invariant("cell future recovery authority absent"))?;authority.proof.retirement_read(cx)?;
        if self.output_outstanding&&candidate.is_none(){return Err(ValueError::invariant("cell future recovery candidate absent").into())}
        if let Some(value)=candidate.as_ref(){if !self.output_outstanding||value.control!=self.control||!value.authority.same_source(&authority){return Err(ValueError::invariant("cell future recovery candidate changed").into())}}
        let demand=self.recovery_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.close_only=true;self.unsettled=None;if let Some(value)=candidate.as_mut(){value.close_only=true}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;if let Some(value)=candidate.as_mut(){value.settled=true}if self.future.is_none()&&self.vacant.is_none(){self.authority=None;self.input=0;self.control=0;self.output_outstanding=false}Ok(true)
    }
    /// 📏 Quotes release of only the still-empty allocation.
    pub fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.future.is_some(){return Err(ValueError::invariant("published cell future needs polling"))}let Some(layout)=self.layout else{return Ok(Default::default())};
        Ok(RetirementDemand{copy_bytes:size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<CellRevisionInput<'a>>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),release_bytes:layout.size(),depth:1,..Default::default()})
    }
    /// ♻️ Releases vacant storage without touching request or control custody.
    pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("cell future receipt requires recovery").into())}
        if self.future.is_some(){return Err(ValueError::invariant("published cell future needs polling").into())}
        let Some(pointer)=self.vacant else{return Ok(true)};let authority=self.authority.ok_or_else(||ValueError::invariant("cell future authority absent"))?;authority.proof.retirement_read(cx)?;
        let layout=self.layout.ok_or_else(||ValueError::invariant("cell future layout absent"))?;let demand=self.cancel_demand()?;if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            unsafe{dealloc(pointer.as_ptr(),layout)}self.vacant=None;self.layout=None;self.input=0;self.control=0;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:layout.size(),..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.unsettled=None;self.authority=None;Ok(self.vacant.is_none())
    }
}
