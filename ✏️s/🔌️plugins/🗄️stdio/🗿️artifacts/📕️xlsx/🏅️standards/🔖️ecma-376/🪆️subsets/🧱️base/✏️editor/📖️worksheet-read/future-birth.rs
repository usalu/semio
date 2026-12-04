//! 🏗️ Paid vacant storage and sealed future publication for worksheet revision.
use super::{OriginalWorksheetRead,revision::{self,WorksheetRevisionFuture,WorksheetRevisionOutput}};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::revision::RevisionPollTurn};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use std::{alloc::{alloc,dealloc,Layout},future::Future,mem::{ManuallyDrop,size_of},pin::Pin,ptr::NonNull,sync::{Arc,Mutex}};

fn future_layout<F:Future<Output=WorksheetRevisionOutput>+Send+'static>(_:impl FnOnce(Box<WorksheetAddressCursor>,OriginalWorksheetRead,Arc<Mutex<RevisionPollTurn>>)->F)->Layout{Layout::new::<F>()}
fn write_future<F:Future<Output=WorksheetRevisionOutput>+Send+'static>(pointer:NonNull<u8>,factory:impl FnOnce()->F)->WorksheetRevisionFuture{
    let pointer=pointer.cast::<F>();unsafe{pointer.as_ptr().write(factory());}
    let concrete=unsafe{Box::from_raw(pointer.as_ptr())};
    let erased:Box<dyn Future<Output=WorksheetRevisionOutput>+Send>=concrete;
    unsafe{Pin::new_unchecked(erased)}
}
type CursorSlot=Option<Box<WorksheetAddressCursor>>;
type SourceSlot=Option<OriginalWorksheetRead>;
type ControlSlot=Option<Arc<Mutex<RevisionPollTurn>>>;

/// 📦 Seals one paid future allocation and its original source identities.
pub struct WorksheetFutureCandidate{
    pub(super) future:ManuallyDrop<Option<WorksheetRevisionFuture>>,
    pub(super) layout:Layout,pub(super) cursor:usize,pub(super) control:usize,
    pub(super) lease:(usize,u16,u64),pub(super) binding:OriginalSourceBinding,
}
impl Drop for WorksheetFutureCandidate{
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none(),"worksheet future candidate needs controlled custody");}
}

/// 🧷 Holds only empty storage until the original owners move on a later paid turn.
pub struct WorksheetFutureBirth{
    vacant:Option<NonNull<u8>>,layout:Option<Layout>,binding:Option<OriginalSourceBinding>,
    generation:u64,revision:[u8;32],owner:usize,lease:Option<(usize,u16,u64)>,cursor:usize,control:usize,
    output:ManuallyDrop<Option<WorksheetRevisionFuture>>,unsettled:Option<RetainedCloneProgress>,
}
/// 🧵 The vacant allocation is exclusively owned and the published future is Send.
unsafe impl Send for WorksheetFutureBirth{}
impl Default for WorksheetFutureBirth{
    fn default()->Self{Self{vacant:None,layout:None,binding:None,generation:0,revision:[0;32],owner:0,lease:None,cursor:0,control:0,output:ManuallyDrop::new(None),unsettled:None}}
}
impl Drop for WorksheetFutureBirth{
    fn drop(&mut self){assert!(std::thread::panicking()||self.vacant.is_none()&&self.output.is_none()&&self.unsettled.is_none(),"worksheet future birth needs controlled completion");}
}
impl WorksheetFutureBirth{
    fn layout()->Layout{future_layout(revision::run)}
    fn check(&self,source:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool{
        source.matches_turn(cx)&&source.matches(generation,revision,owner)&&self.binding.is_some_and(|binding|binding.matches(cx))&&
        self.generation==generation&&self.revision==revision&&self.owner==Arc::as_ptr(owner) as usize&&self.lease==source.lease()
    }
    /// 📍 Reports whether the funded future storage remains vacant.
    pub fn is_vacant(&self)->bool{self.vacant.is_some()}
    /// 📌 Reports whether the original owners reside in a published future.
    pub fn is_published(&self)->bool{self.output.is_some()}
    /// 🧾 Borrows an allocation or publication receipt awaiting original recovery.
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref()}
    /// 📏 Quotes the empty allocation without moving any original owner.
    pub fn allocation_demand(cursor:&CursorSlot,source:&SourceSlot,control:&ControlSlot)->Result<RetirementDemand,ValueError>{
        if cursor.is_none()||source.is_none()||control.is_none(){return Err(ValueError::invariant("worksheet future inputs absent"));}
        let layout=Self::layout();
        if layout.size()==0{return Err(ValueError::invariant("worksheet future layout is empty"));}
        Ok(RetirementDemand{copy_bytes:2*size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<(usize,u16,u64)>>()+size_of::<u64>()+32+3*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>(),capacity_bytes:layout.size(),depth:1,..Default::default()})
    }
    /// 🎟️ Allocates stable vacant storage while the real cursor, Store read and control stay in place.
    pub fn allocate(&mut self,cursor:&mut CursorSlot,source:&mut SourceSlot,control:&mut ControlSlot,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet future birth receipt requires recovery").into());}
        if self.vacant.is_some(){return Ok(true);}
        if self.output.is_some(){return Err(ValueError::invariant("worksheet future already published").into());}
        let source_ref=source.as_ref().ok_or_else(||ValueError::invariant("worksheet future source absent"))?;
        if !source_ref.matches_turn(cx)||!source_ref.matches(generation,revision,owner){return Err(ValueError::invariant("worksheet future source changed").into());}
        let lease=source_ref.lease().ok_or_else(||ValueError::invariant("worksheet future lease absent"))?;
        let cursor_identity=std::ptr::from_ref(cursor.as_ref().ok_or_else(||ValueError::invariant("worksheet cursor absent"))?.as_ref()) as usize;
        let control_identity=Arc::as_ptr(control.as_ref().ok_or_else(||ValueError::invariant("worksheet control absent"))?) as usize;
        let demand=Self::allocation_demand(cursor,source,control)?;let layout=Self::layout();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if effect.actual().is_some(){return Err(ValueError::invariant("worksheet future allocation marker occupied"));}
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *effect.actual()=Some(0);
            let pointer=NonNull::new(unsafe{alloc(layout)}).ok_or_else(||ValueError::literal(ValueRefusalKind::AllocationFailed,"worksheet future allocation failed"))?;
            *effect.actual()=Some(layout.size());self.vacant=Some(pointer);self.layout=Some(layout);self.binding=Some(binding);
            self.generation=generation;self.revision=revision;self.owner=Arc::as_ptr(owner) as usize;self.lease=Some(lease);self.cursor=cursor_identity;self.control=control_identity;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.vacant.is_some())
    }
    /// 📏 Quotes initialization and both owner slot transfers without another allocation.
    pub fn publication_demand(&self)->Result<RetirementDemand,ValueError>{
        let layout=self.layout.ok_or_else(||ValueError::invariant("worksheet future layout missing"))?;
        let copy=layout.size().checked_mul(2).and_then(|n|n.checked_add(size_of::<CursorSlot>()+size_of::<SourceSlot>()+size_of::<ControlSlot>()+size_of::<Option<WorksheetRevisionFuture>>()+2*size_of::<Option<RetainedCloneProgress>>() + size_of::<Option<NonNull<u8>>>())).ok_or_else(||ValueError::invariant("worksheet future publication quote overflow"))?;
        Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})
    }
    /// 📤 Creates only the sealed live revision future after publication is funded.
    pub fn publish(&mut self,cursor:&mut CursorSlot,source:&mut SourceSlot,control:&mut ControlSlot,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet future birth receipt requires recovery").into());}
        if self.output.is_some(){return Ok(true);}
        let source_ref=source.as_ref().ok_or_else(||ValueError::invariant("worksheet future source absent"))?;
        if !self.check(source_ref,generation,revision,owner,cx){return Err(ValueError::invariant("worksheet future source changed").into());}
        if self.vacant.is_none()||cursor.is_none()||control.is_none(){return Err(ValueError::invariant("worksheet future owners absent").into());}
        if std::ptr::from_ref(cursor.as_ref().expect("checked worksheet cursor").as_ref()) as usize!=self.cursor||
            Arc::as_ptr(control.as_ref().expect("checked worksheet control")) as usize!=self.control{
            return Err(ValueError::invariant("worksheet future cursor or control changed").into());
        }
        let layout=Self::layout();
        if self.layout!=Some(layout){return Err(ValueError::invariant("worksheet future allocation layout changed").into());}
        let demand=self.publication_demand()?;
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let pointer=self.vacant.take().expect("funded vacant future");
            let factory=||revision::run(cursor.take().expect("funded cursor"),source.take().expect("funded source"),control.take().expect("funded control"));
            *self.output=Some(write_future(pointer,factory));
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.output.is_some())
    }
    /// 📏 Quotes release of vacant future storage during retirement.
    pub fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.output.is_some(){return Err(ValueError::invariant("published worksheet future must run to close"));}
        if self.vacant.is_none(){return Ok(RetirementDemand::default());}
        let layout=self.layout.ok_or_else(||ValueError::invariant("worksheet future layout missing"))?;
        let copy=size_of::<Option<NonNull<u8>>>()+size_of::<Option<Layout>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<(usize,u16,u64)>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>();
        Ok(RetirementDemand{copy_bytes:copy,release_bytes:layout.size(),depth:1,..Default::default()})
    }
    /// ♻️ Returns vacant storage without moving the original owners.
    pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet future birth receipt requires recovery").into());}
        if self.output.is_some(){return Err(ValueError::invariant("published worksheet future must run to close").into());}
        let Some(pointer)=self.vacant else{return Ok(true);};
        if !cx.original_retirement_active()||!self.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("worksheet vacant storage source changed").into());}
        let layout=self.layout.ok_or_else(||ValueError::invariant("worksheet future layout missing"))?;
        let demand=self.cancel_demand()?;let copy=demand.copy_bytes;
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            unsafe{dealloc(pointer.as_ptr(),layout);}self.vacant=None;self.layout=None;self.binding=None;self.lease=None;self.cursor=0;self.control=0;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,released_bytes:layout.size(),..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.vacant.is_none())
    }
    /// 📏 Quotes the funded transfer of a published future.
    pub fn output_demand()->RetirementDemand{
        let copy=size_of::<Option<WorksheetRevisionFuture>>()+size_of::<Option<WorksheetFutureCandidate>>()+size_of::<Option<Layout>>()+size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<(usize,u16,u64)>>()+2*size_of::<usize>()+2*size_of::<Option<RetainedCloneProgress>>();
        RetirementDemand{copy_bytes:copy,depth:1,..Default::default()}
    }
    /// 📦 Moves the completed candidate and real Layout into one caller-owned result slot.
    pub fn take_output(&mut self,output:&mut Option<WorksheetFutureCandidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.transfer_output(output,cx,false)
    }
    /// ♻️ Returns a published future for closing on its original retirement source.
    pub fn take_output_for_close(&mut self,output:&mut Option<WorksheetFutureCandidate>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.transfer_output(output,cx,true)
    }
    fn transfer_output(&mut self,output:&mut Option<WorksheetFutureCandidate>,cx:&mut StepContext<'_>,closing:bool)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if closing&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet future output needs original retirement").into());}
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet future birth receipt requires recovery").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet future result slot occupied").into());}
        if self.output.is_none(){return Ok(false);}
        if !self.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("worksheet future output source changed").into());}
        let demand=Self::output_demand();let copy=demand.copy_bytes;
        if if closing{cx.retirement_should_yield()}else{cx.is_cancelled()||cx.should_yield()}{return Ok(false);}
        if closing{if !cx.admit_work_step(demand)?{return Ok(false);}}else if !cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=Some(WorksheetFutureCandidate{future:ManuallyDrop::new(self.output.take()),layout:self.layout.take().expect("funded future layout"),cursor:self.cursor,control:self.control,lease:self.lease.take().expect("funded source lease"),binding:self.binding.take().expect("funded source binding")});
            self.cursor=0;self.control=0;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(output.is_some())
    }
}
