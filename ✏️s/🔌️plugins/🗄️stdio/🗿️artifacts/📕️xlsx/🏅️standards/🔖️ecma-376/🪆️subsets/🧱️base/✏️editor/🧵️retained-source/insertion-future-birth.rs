//! 🏗️ Paid future storage for an original inserted worksheet revision.
use super::{future_layout,run,InsertionRevisionOutput,InsertionRevisionTarget,OriginalWorksheetRead,RevisionPollTurn,XmlNode};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{alloc::{alloc,dealloc,Layout},future::Future,mem::{ManuallyDrop,size_of},pin::Pin,ptr::NonNull,sync::{Arc,Mutex}};

pub type InsertionRevisionFuture=Pin<Box<dyn Future<Output=InsertionRevisionOutput>+Send>>;
type NodeSlot=Option<Box<Option<XmlNode>>>;
type ReadSlot=Option<OriginalWorksheetRead>;
type ControlSlot=Option<Arc<Mutex<RevisionPollTurn>>>;
type TargetSlot=Option<InsertionRevisionTarget>;

/// 📦️ A paid pinned future and its exact original source identities.
pub struct InsertionFutureCandidate {
    pub(super) future:ManuallyDrop<Option<InsertionRevisionFuture>>,
    pub(super) layout:Layout,
    pub(super) target:InsertionRevisionTarget,
    pub(super) node:usize,
    pub(super) control:usize,
}
impl Drop for InsertionFutureCandidate {
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none(),"insertion future candidate needs controlled custody")}
}

/// 🧷️ Keeps vacant future storage separate from its original owners until publication.
#[derive(Default)]
pub struct InsertionFutureBirth {
    vacant:Option<NonNull<u8>>,
    layout:Option<Layout>,
    target:Option<InsertionRevisionTarget>,
    node:usize,
    control:usize,
    future:ManuallyDrop<Option<InsertionRevisionFuture>>,
    unsettled:Option<RetainedCloneProgress>,
    recovery:Option<RetainedCloneProgress>,
    closing_only:bool,
}
unsafe impl Send for InsertionFutureBirth {}
impl Drop for InsertionFutureBirth {
    fn drop(&mut self){assert!(std::thread::panicking()||self.vacant.is_none()&&self.future.is_none()&&self.unsettled.is_none()&&self.recovery.is_none(),"insertion future birth needs controlled completion")}
}
impl InsertionFutureBirth {
    pub fn is_vacant(&self)->bool{self.vacant.is_some()}
    pub fn is_published(&self)->bool{self.future.is_some()}
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref().or(self.recovery.as_ref())}
    pub fn is_close_only(&self)->bool{self.closing_only}
    /// 📏️ Quotes the exact uninitialized future storage and source metadata.
    pub fn allocation_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:2*size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<InsertionRevisionTarget>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),capacity_bytes:future_layout().size(),depth:1,..Default::default()}
    }
    /// 🎟️ Reserves future storage without moving the staged node or issued read.
    pub(crate) fn allocate(&mut self,target:&TargetSlot,source:&ReadSlot,node:&NodeSlot,control:&ControlSlot,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("insertion future receipt requires recovery").into())}
        if self.closing_only{return Err(ValueError::invariant("insertion future requires retirement").into())}
        if self.future.is_some(){return Err(ValueError::invariant("insertion future already published").into())}
        let target=target.as_ref().ok_or_else(||ValueError::invariant("insertion target absent"))?;
        let source=source.as_ref().ok_or_else(||ValueError::invariant("insertion Store read absent"))?;
        if !target.matches(source,generation,revision,owner,cx){return Err(ValueError::invariant("insertion future source changed").into())}
        let node=node.as_ref().filter(|node|node.is_some()).ok_or_else(||ValueError::invariant("staged insertion node absent"))?;
        let control=control.as_ref().ok_or_else(||ValueError::invariant("insertion control absent"))?;
        let node_id=std::ptr::from_ref(node.as_ref()) as usize;let control_id=Arc::as_ptr(control) as usize;
        if self.vacant.is_some(){if self.target.as_ref()!=Some(target)||self.node!=node_id||self.control!=control_id{return Err(ValueError::invariant("insertion future original owners changed").into())}return Ok(true)}
        let demand=Self::allocation_demand();let layout=future_layout();
        if layout.size()==0{return Err(ValueError::invariant("insertion future layout is empty").into())}
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if effect.actual().is_some(){return Err(ValueError::invariant("insertion future allocation marker occupied"))}
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *effect.actual()=Some(0);
            let pointer=NonNull::new(unsafe{alloc(layout)}).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"insertion future allocation failed"))?;
            *effect.actual()=Some(layout.size());self.vacant=Some(pointer);self.layout=Some(layout);self.target=Some(*target);self.node=node_id;self.control=control_id;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.vacant.is_some())
    }
    /// 📏️ Quotes initialization and transfer of all original headers into the reserved future.
    pub fn publication_demand(&self)->Result<RetirementDemand,ValueError>{
        let layout=self.layout.ok_or_else(||ValueError::invariant("insertion future layout absent"))?;
        let copy=layout.size().checked_mul(2).and_then(|n|n.checked_add(size_of::<TargetSlot>()+size_of::<ReadSlot>()+size_of::<NodeSlot>()+size_of::<ControlSlot>()+size_of::<Option<InsertionRevisionFuture>>()+size_of::<Option<NonNull<u8>>>()+2*size_of::<Option<RetainedCloneProgress>>())).ok_or_else(||ValueError::invariant("insertion future publication extent overflow"))?;
        Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})
    }
    /// 📤️ Initializes the pinned future only after the same original owners are admitted.
    pub(crate) fn publish(&mut self,target:&mut TargetSlot,source:&mut ReadSlot,node:&mut NodeSlot,control:&mut ControlSlot,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("insertion future receipt requires recovery").into())}
        if self.closing_only{return Err(ValueError::invariant("insertion future requires retirement").into())}
        if self.future.is_some(){let target=self.target.as_ref().ok_or_else(||ValueError::invariant("insertion target absent"))?;if !target.binding.matches(cx)||target.generation!=generation||target.revision!=revision||target.owner!=Arc::as_ptr(owner) as usize{return Err(ValueError::invariant("insertion future source changed").into())}return Ok(true)}
        let selected=target.as_ref().ok_or_else(||ValueError::invariant("insertion target absent"))?;
        let read=source.as_ref().ok_or_else(||ValueError::invariant("insertion Store read absent"))?;
        let current_node=node.as_ref().filter(|node|node.is_some()).ok_or_else(||ValueError::invariant("staged insertion node absent"))?;
        let current_control=control.as_ref().ok_or_else(||ValueError::invariant("insertion control absent"))?;
        if self.target.as_ref()!=Some(selected)||!selected.matches(read,generation,revision,owner,cx)||std::ptr::from_ref(current_node.as_ref()) as usize!=self.node||Arc::as_ptr(current_control) as usize!=self.control{return Err(ValueError::invariant("insertion future original owners changed").into())}
        let layout=future_layout();
        if self.layout!=Some(layout)||self.vacant.is_none(){return Err(ValueError::invariant("insertion future storage absent or changed").into())}
        let demand=self.publication_demand()?;
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let pointer=self.vacant.take().expect("funded insertion future storage");
            fn write<F:Future<Output=InsertionRevisionOutput>+Send+'static>(pointer:NonNull<u8>,future:F)->InsertionRevisionFuture{
                let pointer=pointer.cast::<F>();unsafe{pointer.as_ptr().write(future)}
                let concrete=unsafe{Box::from_raw(pointer.as_ptr())};let erased:Box<dyn Future<Output=InsertionRevisionOutput>+Send>=concrete;
                unsafe{Pin::new_unchecked(erased)}
            }
            *self.future=Some(write(pointer,run(target.take().expect("funded target"),source.take().expect("funded read"),node.take().expect("funded node"),control.take().expect("funded control"))));
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.future.is_some())
    }
    /// 📏️ Quotes a fresh close-only acknowledgement without replaying the refused physical receipt.
    pub fn recovery_demand(&self)->RetirementDemand {
        if self.unsettled.is_none()&&self.recovery.is_none(){return RetirementDemand::default()}
        RetirementDemand{copy_bytes:3*size_of::<Option<RetainedCloneProgress>>()+size_of::<Option<InsertionRevisionTarget>>()+size_of::<bool>(),depth:1,..Default::default()}
    }
    /// ♻️ Acknowledges an already-posted effect once and permits only original-source retirement.
    pub fn recover_for_close(&mut self,candidate:Option<&InsertionFutureCandidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_none()&&self.recovery.is_none(){return Ok(true)}
        let target=self.target.as_ref().or_else(||candidate.map(|value|&value.target)).ok_or_else(||ValueError::invariant("insertion recovery target absent"))?;
        if candidate.is_some_and(|value|&value.target!=target){return Err(ValueError::invariant("insertion recovery candidate changed").into())}
        if !cx.original_retirement_active()||!target.binding.matches(cx){return Err(ValueError::invariant("insertion recovery source changed").into())}
        let demand=self.recovery_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.closing_only=true;self.unsettled=None;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;if self.vacant.is_none()&&self.future.is_none(){self.target=None;}Ok(true)
    }
    /// 📏️ Quotes cancellation of still-empty storage without moving source owners.
    pub fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.future.is_some(){return Err(ValueError::invariant("published insertion future needs polling"))}
        if self.vacant.is_none(){return Ok(Default::default())}
        let layout=self.layout.ok_or_else(||ValueError::invariant("insertion future layout absent"))?;
        Ok(RetirementDemand{copy_bytes:size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<InsertionRevisionTarget>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),release_bytes:layout.size(),depth:1,..Default::default()})
    }
    /// ♻️ Returns only vacant storage on its original retirement source.
    pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("insertion future receipt requires recovery").into())}
        if self.future.is_some(){return Err(ValueError::invariant("published insertion future needs polling").into())}
        let Some(pointer)=self.vacant else{return Ok(true)};
        let target=self.target.as_ref().ok_or_else(||ValueError::invariant("insertion target missing"))?;
        if !cx.original_retirement_active()||!target.binding.matches(cx){return Err(ValueError::invariant("insertion future retirement source changed").into())}
        let layout=self.layout.ok_or_else(||ValueError::invariant("insertion future layout missing"))?;let demand=self.cancel_demand()?;
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            unsafe{dealloc(pointer.as_ptr(),layout)}self.vacant=None;self.layout=None;self.node=0;self.control=0;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:layout.size(),..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;if self.vacant.is_none(){self.target=None;}Ok(self.vacant.is_none())
    }
    /// 📏️ Quotes transferring the published future to its resident candidate.
    pub fn output_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:size_of::<Option<InsertionRevisionFuture>>()+size_of::<Option<InsertionFutureCandidate>>()+size_of::<Option<Layout>>()+size_of::<Option<InsertionRevisionTarget>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),depth:1,..Default::default()}
    }
    /// 📦️ Moves the sealed worker to its caller without reallocating its future.
    pub fn take_output(&mut self,output:&mut Option<InsertionFutureCandidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("insertion future receipt requires recovery").into())}
        if output.is_some(){return Err(ValueError::invariant("insertion future candidate occupied").into())}
        if self.future.is_none(){return Ok(false)}
        let target=self.target.as_ref().ok_or_else(||ValueError::invariant("insertion target absent"))?;
        if !target.binding.matches(cx){return Err(ValueError::invariant("insertion future original source changed").into())}
        let demand=Self::output_demand();let closing=cx.original_retirement_active();
        if self.closing_only&&!closing{return Err(ValueError::invariant("insertion future requires retirement").into())}
        if if closing{cx.retirement_should_yield()}else{cx.is_cancelled()||cx.should_yield()}{return Ok(false)}
        if closing{if !cx.admit_work_step(demand)?{return Ok(false)}}else if !cx.retained_work_can_enter(demand){return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=Some(InsertionFutureCandidate{future:ManuallyDrop::new(self.future.take()),layout:self.layout.take().expect("funded layout"),target:*self.target.as_ref().expect("funded target"),node:self.node,control:self.control});
            self.node=0;self.control=0;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;if output.is_some(){self.target=None;}Ok(output.is_some())
    }
}
