//! 🔌️ Extension invocation and command ingress of the reactor turn: the retained extension invocation with its receive and advance steps and the retained command ingress with its owner cursor, retirement, park and close steps. 

extern crate semio_os_kernel as store;
use semio_framework::kernel::{Effect, MessageEndpoint};
use semio_plugin_actor_host::requests;
use semio_plugin_extension::extension_invocation_failure::{ExtensionInvocationCause, RetainedExtensionFaultReply};
use semio_plugin_reactor_lifecycle::{instance_lifetime, life_reactor_close::reactor_close_fault};
use std::cell::{Cell, RefCell};

thread_local!{
    #[doc(hidden)]
    pub static RETAINED_EXTENSION_INVOCATIONS:RefCell<semio_framework_async::LazySlots<RetainedExtensionInvocation,{requests::REQUEST_SLOTS}>>=const{RefCell::new(semio_framework_async::LazySlots::new())};
    static RETAINED_EXTENSION_CURSOR:Cell<usize>=const{Cell::new(0)};
}
fn retired<T:semio_framework_value::RetireOwned>(cx:&mut semio_framework_job::StepContext<'_>,closing:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{let bytes=cx.retained_grant().maximum_copy_bytes;let demand=closing.selected_demand(bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|closing.step(bytes,effect))}

#[doc(hidden)]
pub struct RetainedExtensionInvocation{
    pub req:semio_framework::kernel::RequestId,
    pub source:Option<(String,Vec<u8>,String)>,
    origin_kind:u8,
    pub result:Option<semio_framework::kernel::RequestOutcome>,
    pub failure:Option<RetainedExtensionFaultReply>,
    refused_output:Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>,
    pub closing:Option<semio_framework_value::retirement::controlled::ControlledRetirement<(String,Vec<u8>,String)>>,
}

impl RetainedExtensionInvocation{
    pub fn new(req:semio_framework::kernel::RequestId,from:MessageEndpoint,capability:String,payload:Vec<u8>)->Self{
        let(origin_kind,origin)=match from{MessageEndpoint::Shell{instance}=>(0,instance.0),MessageEndpoint::Backbone{uri}=>(1,uri),MessageEndpoint::PluginInstance{id}=>(2,id.0),MessageEndpoint::Extension{id}=>(3,id),MessageEndpoint::Topic{name}=>(4,name)};
        Self{req,source:Some((capability,payload,origin)),origin_kind,result:None,failure:None,refused_output:None,closing:None}
    }

    pub async fn step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_framework::kernel::RequestOutcome>,semio_framework_job::OriginalTurnFailure>{
        self.step_with_document_query(cx, |_, _, _, _, _| DocumentQuery::Unhandled).await
    }

    async fn step_with_document_query(
        &mut self,
        cx: &mut semio_framework_job::StepContext<'_>,
        query: impl FnOnce(&mut semio_framework_job::StepContext<'_>, u32, &str, &[u8], &mut [u8]) -> DocumentQuery,
    ) -> Result<Option<semio_framework::kernel::RequestOutcome>, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield(){return Ok(None)}
        let grant=semio_framework_value::RetainedCloneGrant{maximum_items:cx.retained_grant().maximum_items.min(1),..cx.retained_grant()};
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        if let Some(closing)=self.refused_output.as_mut(){
            if closing.terminal_is_empty(){cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);self.refused_output=None;return Ok(None)}
            retired(cx,closing)?;
            return Ok(None)
        }
        if let Some(failure)=self.failure.as_mut(){
            if let Some(payload)=failure.advance(cx)?{self.result=Some(semio_framework::kernel::RequestOutcome::Err(payload));self.failure=None;}
            return Ok(None)
        }
        if let Some(closing)=self.closing.as_mut(){
            if !closing.terminal_is_empty(){retired(cx,closing)?;return Ok(None)}
            cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);self.closing=None;return Ok(self.result.take())
        }
        if self.result.is_some(){cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);self.begin_source_close();return Ok(None)}
        let Some((capability,payload,origin))=self.source.as_ref()else{return Ok(None)};
        if let Some(instance_id) = document_query_instance(self.origin_kind, origin) {
            let mut answer = [0; DOCUMENT_QUERY_OUTPUT_BYTES];
            match query(cx, instance_id, capability, payload, &mut answer) {
                DocumentQuery::Pending => return Ok(None),
                DocumentQuery::Unhandled => {}
                DocumentQuery::Ready(length) => {
                    let answer = answer.get(..length).ok_or_else(|| {
                        semio_framework_value::ValueError::invariant("document query output exceeds its fixed buffer")
                    })?;
                    if let Some(output) = fund_document_query_output(cx, answer)? {
                        self.result = Some(semio_framework::kernel::RequestOutcome::Ok(output));
                    }
                    return Ok(None);
                }
            }
        }
        let answer=match semio_plugin_extension::extension_runtime_lift::extension_invoke(capability,payload,cx).await{Ok(answer)=>answer,Err(cause)=>{self.failure=Some(RetainedExtensionFaultReply::new(ExtensionInvocationCause::Fault(cause)));return Ok(None)}};
        if let Some(cause)=answer.refusal{self.failure=Some(RetainedExtensionFaultReply::new(ExtensionInvocationCause::Turn(cause)));if let Some(payload)=answer.payload{self.refused_output=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(payload).unwrap_or_else(|_|unreachable!("original refused bytes declare typed retirement")))}return Ok(None)}
        let Some(payload)=answer.payload else{return Ok(None)};
        self.result=Some(semio_framework::kernel::RequestOutcome::Ok(payload));
        Ok(None)
    }
    fn begin_source_close(&mut self){let original=self.source.take().expect("original invocation retains caller fields until actual output");self.closing=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(original).unwrap_or_else(|_|unreachable!("original request fields declare complete typed retirement")));}
}

const DOCUMENT_QUERY_OUTPUT_BYTES: usize = 2048;

fn document_query_instance(origin_kind: u8, origin: &str) -> Option<u32> {
    match (origin_kind, origin.parse::<u32>().ok()?) {
        (0, id) if id != 0 => Some(id),
        (2, 0) => Some(0),
        _ => None,
    }
}


enum DocumentQuery {
    Pending,
    Unhandled,
    Ready(usize),
}

fn document_query<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    id: u32,
    capability: &str,
    payload: &[u8],
    answer: &mut [u8],
    cx: &mut semio_framework_job::StepContext<'_>,
) -> DocumentQuery {
    if runtime.live_instance_key(id).is_err() {
        return DocumentQuery::Unhandled;
    }
    let Ok(instances) = runtime.instances.try_borrow() else { return DocumentQuery::Pending };
    let Some(cell) = instances.get(id) else { return DocumentQuery::Unhandled };
    let query = match cell.instance.try_lock() {
        Ok(instance) => {
            let mut deferred = false;
            let maximum_reply = answer.len();
            let mut admit = |work: u64| {
                let grant = cx.retained_grant();
                let fits = !cx.is_cancelled() && !cx.should_yield()
                    && cx.fuel_remaining() > work
                    && grant.maximum_copy_bytes >= maximum_reply
                    && grant.maximum_capacity_bytes >= maximum_reply;
                deferred = !fits;
                if fits && work > 0 {
                    cx.consume_fuel(work);
                }
                fits
            };
            let result = instance.app.document_query(capability, payload, answer, &mut admit);
            if deferred {
                DocumentQuery::Pending
            } else {
                result.map_or(DocumentQuery::Unhandled, DocumentQuery::Ready)
            }
        },
        Err(std::sync::TryLockError::WouldBlock) => DocumentQuery::Pending,
        Err(std::sync::TryLockError::Poisoned(_)) => DocumentQuery::Unhandled,
    };
    query
}

fn fund_document_query_output(
    cx: &mut semio_framework_job::StepContext<'_>,
    answer: &[u8],
) -> Result<Option<Vec<u8>>, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};

    let grant = cx.retained_grant();
    let mut progress = RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: answer.len(),
        retained_capacity_bytes: answer.len(),
        ..Default::default()
    };
    if cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_depth == 0 || !progress.fits(grant) {
        return Ok(None);
    }
    cx.retained_progress().checked_add(progress)?;
    cx.consume_fuel(1);
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(answer.len()).map_err(|_| {
        ValueError::literal(ValueRefusalKind::AllocationFailed, "document query output reserve refused")
    })?;
    progress.retained_capacity_bytes = bytes.capacity();
    cx.consume_retained(progress)?;
    bytes.extend_from_slice(answer);
    Ok(Some(bytes))
}

/// 🔌️ How many extension invocations still own their caller fields or output: a settled reactor holds none, and a thread must not end while one still owns a controlled retirement.
pub fn retained_extension_invocation_occupancy()->usize{
    RETAINED_EXTENSION_INVOCATIONS.with(|owners|owners.borrow().resident_slots().iter().filter(|owner|owner.is_some()).count())
}

pub async fn advance_retained_extension_invocation<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<Option<Effect>, semio_framework_job::OriginalTurnFailure> {
    let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
    let start=RETAINED_EXTENSION_CURSOR.get();let selected=RETAINED_EXTENSION_INVOCATIONS.with(|owners|owners.borrow_mut().take_next_occupied_slot(start));
    let Some((index,mut owner))=selected else{return Ok(None)};let result=owner.step_with_document_query(cx, |cx, id, capability, payload, answer| {
        document_query(runtime, id, capability, payload, answer, cx)
    }).await;RETAINED_EXTENSION_CURSOR.set((index+1)%requests::REQUEST_SLOTS);
    receive_retained_extension_invocation(index,owner,result)
}

#[doc(hidden)]
pub fn receive_retained_extension_invocation(index:usize,owner:RetainedExtensionInvocation,result:Result<Option<semio_framework::kernel::RequestOutcome>,semio_framework_job::OriginalTurnFailure>)->Result<Option<Effect>,semio_framework_job::OriginalTurnFailure>{
    match result{Ok(Some(result))=>Ok(Some(Effect::Respond{req:owner.req,result})),result=>{RETAINED_EXTENSION_INVOCATIONS.with(|owners|owners.borrow_mut()[index]=Some(owner));result.map(|_|None)}}
}

#[doc(hidden)]
pub enum CommandIngressOwner {
    Presence { cursor:semio_framework::kernel::CommandPageCursor,publication_generation:u64,pending_page:Option<(semio_framework::kernel::CommandPageCursor,semio_framework::kernel::FixedCommandPage)>,exchange:Option<semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState>,exchange_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState>>,construction:semio_framework_job::OriginalConstructionAdmission,construction_failure:Option<semio_framework_job::OriginalConstructionFailure>,construction_failure_close:Option<Box<dyn store::ErasedSnapshotRetirement>>,closing:bool,terminal:bool,terminal_fault:Option<Vec<u8>> },
    ClosingPresencePage { cursor:semio_framework::kernel::CommandPageCursor,page:Option<semio_framework::kernel::FixedCommandPage>,retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework::kernel::FixedCommandPage>>,fault:Option<Vec<u8>> },
    ClosingPresenceFault { cursor:semio_framework::kernel::CommandPageCursor,fault:Option<Vec<u8>>,retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>> },
    GenericAssembly { cursor: semio_framework::kernel::CommandPageCursor, pages: semio_framework::kernel::CommandPageSet },
    ClosingAssembly { cursor:semio_framework::kernel::CommandPageCursor,pages:Option<semio_framework::kernel::CommandPageSet>,retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework::kernel::CommandPageSet>> },
    Generic { cursor:semio_framework::kernel::CommandPageCursor,command:Option<(u64,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress)>,exchange:Option<semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState>,exchange_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState>>,output:Option<semio_plugin_runtime_ops::ops_ingress::PluginExchangeOutput>,output_close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin_runtime_ops::ops_ingress::PluginExchangeOutput>> },
}

impl CommandIngressOwner {
    /// 🛑️ Whether a retained generic command may still run its exchange: never once its instance closes or its output retirement has begun, because the retirement ladder then owns every member and replacing the state would drop a live controlled retirement before terminal emptiness. See [`retire_command_ingress`].
    #[doc(hidden)]
    pub fn exchange_may_run(&self,closing_instances:&[u32])->bool{
        matches!(self,Self::Generic{cursor,output_close:None,..} if !closing_instances.contains(&cursor.instance))
    }
}

#[doc(hidden)]
pub struct RetainedCommandIngress {
    pub key: instance_lifetime::NativeCloseKey,
    pub state: Option<CommandIngressOwner>,
    retirement: Option<retirement_witness::RetirementWitness<instance_lifetime::NativeCloseKey, semio_framework::kernel::CommandPageCursor>>,
}

#[path="🧾️retirement-witness/🦀️.rs"]
mod retirement_witness;

pub struct IngressLane {
 pub slot:instance_lifetime::OriginalActorReturnSlot<Box<RetainedCommandIngress>>,
 donor:Option<Box<RetainedCommandIngress>>,
 acquired:bool,
}
impl IngressLane {
 const fn new()->Self{Self{slot:instance_lifetime::OriginalActorReturnSlot::empty(),donor:None,acquired:false}}
}

#[path="🛑️control-response/🦀️.rs"]
mod control_frame;
#[path="🛑️control-event/🦀️.rs"]
mod control_event;
/// 📌️ Pinned reactor-local ingress homes retained by the actor for its full lifetime.
pub struct ReactorTurnState {
 lanes:[RefCell<IngressLane>;2],
 control_response:RefCell<semio_plugin_commit_witness::commit_witness_control_response::ControlResponseSlot>,
 control_close_key:RefCell<Option<instance_lifetime::NativeCloseKey>>,
 control_frame:RefCell<control_frame::ControlFrameHome>,
 control_event:RefCell<control_event::ControlEventHome>,
 _pinned:std::marker::PhantomPinned,
}
impl ReactorTurnState {
 pub const fn new()->Self{Self{lanes:[const{RefCell::new(IngressLane::new())};2],control_response:RefCell::new(semio_plugin_commit_witness::commit_witness_control_response::ControlResponseSlot::new()),control_close_key:RefCell::new(None),control_frame:RefCell::new(control_frame::ControlFrameHome::new()),control_event:RefCell::new(control_event::ControlEventHome::new()),_pinned:std::marker::PhantomPinned}}
 pub fn control_response(self:std::pin::Pin<&Self>)->Result<std::cell::RefMut<'_,semio_plugin_commit_witness::commit_witness_control_response::ControlResponseSlot>,semio_framework_job::OriginalTurnFailure>{self.get_ref().control_response.try_borrow_mut().map_err(|_|reactor_close_fault("control response authority is busy").into())}
 /// 🪪️ Checks the exact retained instance lifetime and allocation.
 pub fn control_close_matches(self:std::pin::Pin<&Self>,key:instance_lifetime::NativeCloseKey)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(self.get_ref().control_close_key.try_borrow().map_err(|_|reactor_close_fault("control close authority is busy"))?.as_ref()==Some(&key))}
 /// 🔁️ Admits a duplicate request without rerunning its frozen operation outcome.
 pub fn replay_control_response(self:std::pin::Pin<&Self>,key:semio_plugin_commit_witness::commit_witness_control_response::ControlKey,close_key:instance_lifetime::NativeCloseKey,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.control_close_matches(close_key)?||cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}let mut slot=self.control_response()?;let grant=cx.retained_grant();let d=slot.offer_demands();let quoted=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};if grant.maximum_depth==0||!quoted.fits(grant){return Ok(false)}cx.retained_progress().checked_add(quoted)?;let step=slot.replay(key,grant);let progress=step.progress();cx.consume_retained(progress)?;if progress.copied_items!=0{cx.consume_fuel(1)}Ok(matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)))
 }
 /// 🎟️ Reserves the exact response owner before its input event is taken.
 pub fn reserve_control_response(self:std::pin::Pin<&Self>,key:semio_plugin_commit_witness::commit_witness_control_response::ControlKey,close_key:instance_lifetime::NativeCloseKey,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  if key.receiver!=close_key.instance(){return Ok(false)}let mut close=self.get_ref().control_close_key.try_borrow_mut().map_err(|_|reactor_close_fault("control close authority is busy"))?;if close.is_some(){return Ok(false)}let mut slot=self.control_response()?;let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<instance_lifetime::NativeCloseKey>>();let demand=slot.reservation_demands();let quoted=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes+bytes,..Default::default()};if grant.maximum_depth==0||!quoted.fits(grant){return Ok(false)}cx.retained_progress().checked_add(quoted)?;let step=slot.reserve(key,grant);let mut progress=step.progress();if matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)){*close=Some(close_key);progress.copied_bytes+=bytes}cx.consume_retained(progress)?;if progress.copied_items!=0{cx.consume_fuel(1)}Ok(matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)))
 }
 /// ♻️ Retires one pending control response under the closing actor Source.
 pub fn close_control_response(self:std::pin::Pin<&Self>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.close_control_frame(cx)?{return Ok(false)}
  let mut slot=self.control_response()?;let Some(key)=slot.owner()else{return Ok(true)};let mut close=self.get_ref().control_close_key.try_borrow_mut().map_err(|_|reactor_close_fault("control close authority is busy"))?;let bytes=std::mem::size_of::<Option<instance_lifetime::NativeCloseKey>>();let mut demand=slot.retirement_demands();demand.copy_bytes+=bytes;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|grant|{let child=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant};let step=slot.retire(key,child);let mut progress=step.progress();if matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)){*close=None;progress.copied_bytes+=bytes}semio_framework_value::RetainedWorkOutcome{work:u128::from(progress.copied_items!=0),result:Ok(semio_framework_value::RetainedCloneStep::Progress(progress))}})?;Ok(())})?;Ok(slot.terminal_is_empty())
 }
 pub fn checkout(self:std::pin::Pin<&Self>,index:usize)->Result<PinnedIngressLoan<'_>,semio_framework_job::OriginalTurnFailure>{
  let lane=self.get_ref().lanes[index].try_borrow_mut().map_err(|_|reactor_close_fault("command ingress lane is busy"))?;
  Ok(PinnedIngressLoan{lane})
 }
 pub fn settle(self:std::pin::Pin<&Self>,index:usize,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  self.get_ref().lanes[index].try_borrow_mut().map_err(|_|reactor_close_fault("command ingress lane is busy"))?.slot.settle_step(cx)
 }
 pub fn terminal_is_empty(self:std::pin::Pin<&Self>)->bool{self.get_ref().lanes.iter().all(|lane|lane.try_borrow().is_ok_and(|lane|lane.slot.terminal_is_empty()))&&self.get_ref().control_response.try_borrow().is_ok_and(|slot|slot.terminal_is_empty())&&self.get_ref().control_close_key.try_borrow().is_ok_and(|key|key.is_none())&&self.get_ref().control_frame.try_borrow().is_ok_and(|frame|frame.empty())&&self.control_event_empty()}
 /// 🔦️ Excludes a settled response that only waits for an external confirmation.
 pub fn has_runnable_work(self:std::pin::Pin<&Self>)->bool{if !self.control_event_empty()||self.get_ref().lanes.iter().any(|lane|lane.try_borrow().map_or(true,|lane|!lane.slot.terminal_is_empty())){return true}if self.get_ref().control_frame.try_borrow().map_or(true,|frame|!frame.empty()){return true}self.get_ref().control_response.try_borrow().map_or(true,|slot|slot.release_requested()||slot.needs_offer())}
}
pub struct PinnedIngressLoan<'a>{pub lane:std::cell::RefMut<'a,IngressLane>}
impl PinnedIngressLoan<'_>{
 pub fn lend(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let lane=&mut*self.lane;lane.slot.lend_step(&mut lane.donor,&mut lane.acquired,cx)}
}
impl Drop for PinnedIngressLoan<'_>{fn drop(&mut self){let lane=&mut*self.lane;if lane.acquired{lane.slot.return_owner(&mut lane.donor).expect("pinned ingress donor retains its preissued return");lane.acquired=false;}}}
pub fn close_exchange_owner<T:semio_framework_value::RetireOwned>(owner:&mut Option<T>,closing:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 if owner.is_none()&&closing.is_none(){return Ok(true)}let bytes=cx.retained_grant().maximum_copy_bytes;let demand=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(owner,closing,bytes)?;cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(owner,closing,effect)).map(|_|()))?;Ok(owner.is_none()&&closing.is_none())
}
fn close_presence_construction(construction:&mut semio_framework_job::OriginalConstructionAdmission,failure:&mut Option<semio_framework_job::OriginalConstructionFailure>,active:&mut Option<Box<dyn store::ErasedSnapshotRetirement>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 if construction.failure_untaken(){construction.take_failure_into_step(failure,cx)?;return Ok(false)}
 if let Some(owner)=active.as_ref(){let demand=store::os_store::snapshot_read::artifact_retirement_box_demands(owner,cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=store::os_store::snapshot_read::settle_close_poll(store::os_store::snapshot_read::artifact_retirement_box_close_step(active,effect.grant().maximum_copy_bytes,effect));let work=effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step|step.progress()!=Default::default())));semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:result.map_err(semio_framework_value::OriginalRetirementFailure::from),work})}).map(|_|()))?;return Ok(false)}
 if failure.is_some(){let demand=store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(failure)?;cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=store::os_store::snapshot_read::artifact_retirement_admit_owned(failure,active,effect).result;let work=effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step|step.progress()!=Default::default())));semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:result.map_err(semio_framework_value::OriginalRetirementFailure::from),work})}).map(|_|()))?;return Ok(false)}
 if !construction.terminal_is_empty(){construction.close_step(cx)?;return Ok(false)}Ok(true)
}

pub type CommandIngressLoan<'a>=PinnedIngressLoan<'a>;
impl PinnedIngressLoan<'_>{
 pub fn restore(&mut self)->Result<(),semio_framework_job::OriginalTurnFailure>{let lane=&mut*self.lane;if lane.acquired{lane.slot.return_owner(&mut lane.donor)?;lane.acquired=false}Ok(())}
 pub fn state(&self)->Option<&CommandIngressOwner>{self.lane.donor.as_ref().and_then(|entry|entry.state.as_ref())}
 pub fn state_mut(&mut self)->Option<&mut CommandIngressOwner>{self.lane.donor.as_mut().and_then(|entry|entry.state.as_mut())}
 pub fn state_slot(&mut self)->Option<&mut Option<CommandIngressOwner>>{self.lane.donor.as_mut().map(|entry|&mut entry.state)}
 pub fn take_state(&mut self)->Option<CommandIngressOwner>{self.lane.donor.as_mut().and_then(|entry|entry.state.take())}
 pub fn put_state(&mut self,state:Option<CommandIngressOwner>){if let Some(entry)=self.lane.donor.as_mut(){entry.state=state}else{assert!(state.is_none(),"command state retains its admitted entry")}}
 pub fn key(&self)->Option<instance_lifetime::NativeCloseKey>{self.lane.donor.as_ref().map(|entry|entry.key)}
 pub fn admit_entry(&mut self,key:instance_lifetime::NativeCloseKey,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if let Some(entry)=self.lane.donor.as_ref(){return Ok(entry.key==key)}let bytes=std::mem::size_of::<Option<Box<RetainedCommandIngress>>>();let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}self.lane.donor=Some(Box::new(RetainedCommandIngress{key,state:None,retirement:None}));cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
 pub fn clear_empty_entry(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{if self.lane.donor.as_ref().is_none_or(|entry|entry.state.is_some()){return Ok(())}let bytes=std::mem::size_of::<Option<Box<RetainedCommandIngress>>>();let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(())}self.lane.donor.take();cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())}
}

/// 📥️ The cursor the retained owner is holding, whatever shape it holds it in — the one answer
/// [`command_ingress_never_idle_while_owned`](crate::plugin::reactor::turn) needs to turn "this turn
/// advanced nothing" into "this command is still mine", which is the difference between a host that
/// keeps driving and a host that spins on `Idle` for a thousand crossings.
/// 📥️ The law a turn that still OWNS a command ingress answers by: `Idle` means "no owner", and
/// nothing else, so an owner that advanced nothing this turn says `CommandPending` rather than going
/// silent. Without it the host's drain cannot tell "still mine, working" from "gone", and the only
/// bound left is a crossing count — which is how `command ingress did not complete within 1024
/// continuations (observed statuses: idle)` came to be the whole diagnosis.
#[doc(hidden)]
pub fn command_ingress_while_owned(status: semio_framework::kernel::CommandIngressStatus, owner: Option<semio_framework::kernel::CommandPageCursor>) -> semio_framework::kernel::CommandIngressStatus {
    match (status, owner) {
        (semio_framework::kernel::CommandIngressStatus::Idle, Some(cursor)) => semio_framework::kernel::CommandIngressStatus::CommandPending(cursor),
        (status, _) => status,
    }
}

pub fn command_ingress_owner_cursor(owner: &CommandIngressOwner) -> semio_framework::kernel::CommandPageCursor {
    match owner {
        CommandIngressOwner::Presence { cursor, pending_page, .. } => pending_page.as_ref().map_or_else(||cursor.clone(),|(pending,_)|pending.clone()),
        CommandIngressOwner::ClosingPresencePage { cursor, .. }
        | CommandIngressOwner::ClosingPresenceFault { cursor, .. }
        | CommandIngressOwner::GenericAssembly { cursor, .. }
        | CommandIngressOwner::ClosingAssembly { cursor, .. }
        | CommandIngressOwner::Generic { cursor, .. } => cursor.clone(),
    }
}

pub fn retire_command_ingress(slot:&mut Option<CommandIngressOwner>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
    if matches!(slot,Some(CommandIngressOwner::GenericAssembly{..})){
        let bytes=std::mem::size_of::<Option<CommandIngressOwner>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;
        let Some(CommandIngressOwner::GenericAssembly{cursor,pages})=slot.take()else{unreachable!()};*slot=Some(CommandIngressOwner::ClosingAssembly{cursor,pages:Some(pages),retirement:None});let posted=cx.consume_retained(p);cx.consume_fuel(1);posted?;return Ok(())
    }
    if let Some(CommandIngressOwner::ClosingAssembly{pages,retirement,..})=slot.as_mut(){if !close_exchange_owner(pages,retirement,cx)?{return Ok(())}let bytes=std::mem::size_of::<Option<CommandIngressOwner>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;slot.take();let posted=cx.consume_retained(p);cx.consume_fuel(1);posted?;return Ok(())}
    if let Some(CommandIngressOwner::Presence{closing,..})=slot.as_mut(){if !*closing{let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;*closing=true;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(())}}
    if let Some(CommandIngressOwner::Presence{exchange,exchange_close,construction,construction_failure,construction_failure_close,..})=slot.as_mut(){if !close_exchange_owner(exchange,exchange_close,cx)?{return Ok(())}if !close_presence_construction(construction,construction_failure,construction_failure_close,cx)?{return Ok(())}}
    if matches!(slot,Some(CommandIngressOwner::Presence{..})){
        let bytes=std::mem::size_of::<Option<CommandIngressOwner>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;
        *slot=match slot.take().expect("presence owner is selected"){
            CommandIngressOwner::Presence{pending_page:Some((pending,page)),terminal_fault,..}=>Some(CommandIngressOwner::ClosingPresencePage{cursor:pending,page:Some(page),retirement:None,fault:terminal_fault}),
            CommandIngressOwner::Presence{cursor,pending_page:None,terminal_fault,..}=>Some(CommandIngressOwner::ClosingPresenceFault{cursor,fault:terminal_fault,retirement:None}),
            _=>unreachable!(),
        };cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(())
    }
    if let Some(CommandIngressOwner::ClosingPresencePage{page,retirement,..})=slot.as_mut(){if !close_exchange_owner(page,retirement,cx)?{return Ok(())}let bytes=std::mem::size_of::<Option<CommandIngressOwner>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;let Some(CommandIngressOwner::ClosingPresencePage{cursor,fault,..})=slot.take()else{unreachable!()};*slot=Some(CommandIngressOwner::ClosingPresenceFault{cursor,fault,retirement:None});cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(())}
    if let Some(CommandIngressOwner::ClosingPresenceFault{fault,retirement,..})=slot.as_mut(){if !close_exchange_owner(fault,retirement,cx)?{return Ok(())}}
    if matches!(slot,Some(CommandIngressOwner::ClosingPresenceFault{..})){
        let bytes=std::mem::size_of::<Option<CommandIngressOwner>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(())}cx.retained_progress().checked_add(p)?;slot.take();cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(())
    }
    if let Some(CommandIngressOwner::Generic{exchange,exchange_close,output,output_close,..})=slot.as_mut(){if !close_exchange_owner(output,output_close,cx)?||!close_exchange_owner(exchange,exchange_close,cx)?{return Ok(())}}
    let Some(state)=slot.take()else{return Ok(())};*slot=match state {
        CommandIngressOwner::Presence{..}|CommandIngressOwner::ClosingPresencePage{..}|CommandIngressOwner::ClosingPresenceFault{..}=>unreachable!("presence Source retirement precedes owner extraction"),
        CommandIngressOwner::GenericAssembly{..}|CommandIngressOwner::ClosingAssembly{..}=>unreachable!("assembly Source retirement precedes owner extraction"),
        CommandIngressOwner::Generic { cursor, command:Some((seq,command)),exchange,exchange_close,output,output_close } if matches!(command,semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::FailedDecoded{..}) => match command.retire_failed_step_on_original(cx){
            semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Refused{owner,failure}=>{*slot=Some(CommandIngressOwner::Generic{cursor,command:Some((seq,owner)),exchange,exchange_close,output,output_close});return Err(failure)},semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Pending(command)=>Some(CommandIngressOwner::Generic{cursor,command:Some((seq,command)),exchange,exchange_close,output,output_close}),
            semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Failed(failure)=>return Err(failure),
            semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Closed=>None,
        },
        CommandIngressOwner::Generic { cursor, command:Some((seq,command)),exchange,exchange_close,output,output_close } => match command.retire_original(cx){semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Refused{owner,failure}=>{*slot=Some(CommandIngressOwner::Generic{cursor,command:Some((seq,owner)),exchange,exchange_close,output,output_close});return Err(failure)},semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Pending(command)=>Some(CommandIngressOwner::Generic{cursor,command:Some((seq,command)),exchange,exchange_close,output,output_close}),semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Failed(failure)=>return Err(failure),semio_plugin_runtime_ops::ops_ingress::OriginalCommandIngressRetirement::Closed=>None},
        CommandIngressOwner::Generic{command:None,..}=>None,
    };Ok(())
}

/// 📥️ Which of the guest's two fixed ingress slots holds the owner the host is DRIVING, and which
/// holds one it has stopped driving.
///
/// The host drives ONE command per instance at a time and keeps a `kernel::CommandBatchDriver` alive
/// for exactly as long as that command is in flight; there is no message on this wire that tells the
/// guest a command was abandoned. The only evidence the guest ever gets is a page that names a
/// DIFFERENT command on the same instance — at which point the retained owner is provably not being
/// driven any more. It cannot simply be dropped (its pages and its decoder are released one bounded
/// step at a time, like every other close ladder here), so it moves to the retiring lane, where it
/// closes on its own budget and is invisible to this turn's ingress status. The live lane is then
/// free for the command the host IS driving.
///
/// Before this, a superseded owner sat in the one used slot forever: every page for the new command
/// answered `Backpressure` and every turn that carried no page answered `CommandPending` with the
/// STALE cursor, which the host's `validate_cursor` correctly refused with
/// `plugin.command-cursor-mismatch` (ticket 26/09/18 slice A2 §6.1, slice R2).
#[doc(hidden)]
pub const COMMAND_INGRESS_LIVE_SLOT: usize = 1;

#[doc(hidden)]
pub const COMMAND_INGRESS_RETIRING_SLOT: usize = 0;

/// 🧹️ One bounded close step for a superseded owner. It owns no ingress status: the host has no
/// driver left for it, so anything this lane said would name a command the host cannot acknowledge.
#[doc(hidden)]
pub fn step_retiring_command_ingress(state:std::pin::Pin<&ReactorTurnState>,keep_partial:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
 if !keep_partial&&retiring_command_ingress_is_free(state){state.settle(COMMAND_INGRESS_RETIRING_SLOT,cx)?;return Ok(())}
 retire_command_slot(state,COMMAND_INGRESS_RETIRING_SLOT,cx)
}
fn retire_command_slot(state:std::pin::Pin<&ReactorTurnState>,index:usize,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
 let mut loan=state.checkout(index)?;
 if loan.lane.slot.return_is_pending()&&!loan.lane.slot.settle_step(cx)?{return Ok(())}
 if loan.lane.slot.peek().is_none(){return Ok(())}
 if !loan.lend(cx)?{return Ok(())}
 if let Some(entry)=loan.lane.donor.as_ref(){if let (Some(witness),Some(owner))=(&entry.retirement,&entry.state){if !witness.matches(&entry.key,&command_ingress_owner_cursor(owner)){return Err(reactor_close_fault("retiring command identity changed").into())}}}
 let had_owner=loan.state().is_some();if let Some(owner)=loan.state_slot(){retire_command_ingress(owner,cx)?;}
 if had_owner{if let Some(entry)=loan.lane.donor.as_mut(){if entry.state.is_none(){if let Some(witness)=entry.retirement.as_mut(){if !witness.closed(){let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};if !cx.retirement_should_yield()&&cx.fuel_remaining()!=0&&cx.retained_grant().maximum_depth!=0&&p.fits(cx.retained_grant()){cx.retained_progress().checked_add(p)?;witness.observe_closed(true);cx.consume_retained(p)?;cx.consume_fuel(1);}}}}}}
 loan.clear_empty_entry(cx)?;loan.restore()
}
pub fn retiring_command_ingress_is_free(state:std::pin::Pin<&ReactorTurnState>)->bool{state.get_ref().lanes[COMMAND_INGRESS_RETIRING_SLOT].try_borrow().is_ok_and(|lane|lane.slot.peek().is_none())}
pub fn park_retiring_command_ingress(state:std::pin::Pin<&ReactorTurnState>,key:instance_lifetime::NativeCloseKey,owner:&mut Option<CommandIngressOwner>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 let mut loan=state.checkout(COMMAND_INGRESS_RETIRING_SLOT)?;
 if loan.lane.slot.return_is_pending()&&!loan.lane.slot.settle_step(cx)?{return Ok(false)}
 if loan.lane.slot.peek().is_some_and(|entry|entry.key!=key||entry.state.is_some()||entry.retirement.is_some()){return Ok(false)}if !loan.lend(cx)?||!loan.admit_entry(key,cx)?{return Ok(false)}
 let bytes=2*std::mem::size_of::<Option<CommandIngressOwner>>()+std::mem::size_of::<Option<retirement_witness::RetirementWitness<instance_lifetime::NativeCloseKey,semio_framework::kernel::CommandPageCursor>>>();let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()<2||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
 let witness=owner.as_ref().map(|value|retirement_witness::RetirementWitness::new(key,command_ingress_owner_cursor(value)));loan.put_state(owner.take());loan.lane.donor.as_mut().expect("retiring entry is admitted").retirement=witness;cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(2);loan.restore()?;Ok(true)
}
#[doc(hidden)]
pub fn close_command_ingress_step(state:std::pin::Pin<&ReactorTurnState>,key:instance_lifetime::NativeCloseKey,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 if state.control_event_matches(key)?&&!state.close_control_event(cx)?{return Ok(false)}
 let owns_control=state.get_ref().control_close_key.try_borrow().map_err(|_|reactor_close_fault("control close authority is busy"))?.as_ref()==Some(&key);if owns_control&&!state.close_control_response(cx)?{return Ok(false)}
 for index in 0..2{let selected=state.get_ref().lanes[index].try_borrow().map_err(|_|reactor_close_fault("command ingress lane is busy"))?.slot.peek().is_some_and(|entry|entry.key==key);if selected{retire_command_slot(state,index,cx)?;}else{state.settle(index,cx)?;}}
 Ok(state.get_ref().lanes.iter().all(|lane|lane.try_borrow().is_ok_and(|lane|match lane.slot.peek(){Some(entry)=>entry.key!=key,None=>lane.slot.terminal_is_empty()})))
}
/// 🧹️ Retires both exact ingress lanes before their actor Source closes.
pub fn close_all_command_ingress_step(state:std::pin::Pin<&ReactorTurnState>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 if !state.close_control_event(cx)?{return Ok(false)}
 state.close_control_response(cx)?;
 for index in 0..2{
  let occupied=state.get_ref().lanes[index].try_borrow().map_err(|_|reactor_close_fault("command ingress lane is busy"))?.slot.peek().is_some();
  if occupied{retire_command_slot(state,index,cx)?;}else{state.settle(index,cx)?;}
 }
 Ok(state.terminal_is_empty())
}
/// 🧾️ Whether both ingress slots hold no owner and no unsettled Source return — the state a thread may exit in.
#[doc(hidden)]
pub fn command_ingress_terminal_is_empty(state:std::pin::Pin<&ReactorTurnState>)->bool{state.terminal_is_empty()}
pub fn retained_command_ingress_occupancy(state:std::pin::Pin<&ReactorTurnState>)->usize{state.get_ref().lanes.iter().filter(|lane|lane.try_borrow().is_ok_and(|lane|lane.slot.peek().is_some())).count()}

/// 🔌️ Advances the retained extension invocation and the extension retirement under the mounted close policy; reports whether extension retirement still has work.
///
/// ↩️ One `Effect::Respond` per inbound `Event::Request` this turn served — kept apart from the
/// document-backbone effects so the answer's ordering against them is explicit rather than
/// incidental (answers trail, so a request that also wrote the document publishes the write first).
///
/// 📥️ The exact shell-origin document may answer through its read-only query hook. Other
/// requests are handled by the installed extension bundle, which supplies its own typed refusals.
pub async fn drive_extension_turn<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, effects: &mut Vec<Effect>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if let Some(effect)=advance_retained_extension_invocation(runtime, cx).await?{effects.push(effect);}
    let original_extension_grant = runtime.mounted_owner_policy().close;
    let remaining=cx.retained_grant();
    let extension_grant = semio_framework_value::RetainedCloneGrant { maximum_items: original_extension_grant.maximum_items.min(remaining.maximum_items),maximum_copy_bytes:original_extension_grant.maximum_copy_bytes.min(remaining.maximum_copy_bytes),maximum_capacity_bytes:original_extension_grant.maximum_capacity_bytes.min(remaining.maximum_capacity_bytes),maximum_release_bytes:original_extension_grant.maximum_release_bytes.min(remaining.maximum_release_bytes),maximum_depth:original_extension_grant.maximum_depth.min(remaining.maximum_depth) };
    let (extension_retirement_work, _) = cx.with_retained_loan(extension_grant,|same|semio_plugin_extension::extension_runtime_lift::extension_retirement_turn(same))?;
    Ok(extension_retirement_work)
}

#[cfg(feature = "original-actor-context-testing")]
#[path = "../🧪️tests/⚖️invocation-failure/fixture.rs"]
pub mod invocation_failure_fixture;

#[cfg(test)]
mod mounted_exchange_retirement_tests {
 use super::*;
 use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
 use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1)}
 #[test]
 fn document_query_origin_uses_exact_mounted_instance() {
     assert_eq!(document_query_instance(0, "9"), Some(9));
     assert_eq!(document_query_instance(0, "0"), None);
     assert_eq!(document_query_instance(2, "0"), Some(0));
     assert_eq!(document_query_instance(2, "9"), None);
     assert_eq!(document_query_instance(0, "plugin#9"), None);
     assert_eq!(document_query_instance(1, "9"), None);
 }
 #[test]
 fn mounted_origin_retires_with_the_real_exchange_owner(){
  let stock=RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(7),Generation(11),stock,clock,600000000,1000000);
  let mut owner=Some(semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty());
  let cursor=semio_framework::kernel::CommandPageCursor{owner:17,generation:21,command_index:2,command_count:4,instance:3,seq:45,kind:1,page_index:0,page_count:1,item_count:1,metadata:0};
  caller.turn(stock,|cx|{assert!(owner.as_mut().unwrap().admit_mounted_origin(&cursor,cx)?);Ok(())}).unwrap();
  let mut closing=None;let mut spent=0;
  for _ in 0..1000{let done=caller.turn(stock,|cx|{let done=close_exchange_owner(&mut owner,&mut closing,cx)?;spent+=cx.retained_progress().copied_items+cx.retained_progress().released_bytes;Ok(done)}).unwrap();if done{break}}
  assert!(owner.is_none()&&closing.is_none());assert!(spent>0);
 }
}
