//! 📣️ Field-borrowed original host-event routing and retirement.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::{ActionMeta, HostEvent};
use semio_plugin_instance_history::history_components::HostEvents;
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_instance_stores::stores_components::InstanceStores;
/// 🎟️ The original source binding and its decoder and retirement recipient identities.
pub type SourceScope = Option<(semio_framework_job::OriginalSourceBinding, (semio_framework_value::retained_clone::NativeAllocationIdentity, u64))>;
/// 🪪️ Births the caller's actual decoder receipt through one funded empty native receive, so a lane that has not received yet claims under its real decoder identity instead of none; `Ok(())` while the receive is still being admitted.
fn bind_decoder(cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{let mut outcome=None;if !cx.with_native_receiving(&mut outcome,|_,_|Ok(()))?{return Ok(())}let outcome=outcome.ok_or_else(||semio_framework_value::ValueError::invariant("original command scope decoder binding left no result"))?;if outcome.source_refusal.is_some()||outcome.call.is_err(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original command scope decoder binding refused").with_retained_progress(outcome.retained_progress()).into())}semio_framework_job::receive_original_receiving_work(cx,semio_framework_value::RetainedWorkOutcome{result:Ok::<_,semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())),work:0}).map(drop)}
fn claim_scope(scope:&mut SourceScope,pending:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if (*scope).is_some_and(|(scope,decoder)|scope.matches(cx)&&cx.native_receiving_identity()==Some(decoder)){return Ok(true)}if pending{return Ok(false)}if cx.native_receiving_identity().is_none(){bind_decoder(cx)?;return Ok(false)}let binding=semio_framework_job::OriginalSourceBinding::borrow(cx);let bytes=2*std::mem::size_of::<Option<(semio_framework_job::OriginalSourceBinding,(semio_framework_value::retained_clone::NativeAllocationIdentity,u64))>>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if !cx.is_cancelled()&&!cx.should_yield()&&cx.fuel_remaining()>=1&&p.fits(cx.retained_grant()){cx.consume_retained(p)?;cx.consume_fuel(1);let decoder=cx.native_receiving_identity().ok_or_else(||semio_framework_value::ValueError::invariant("original command scope requires its actual decoder recipient"))?;*scope=Some((binding,decoder));}Ok(false)}
/// 🪢️ Who blocks a lane of the command scope, printable without allocating: `holder=self|other|none queued=<position>|none waiting=<count> source_pending=<bool>`.
#[derive(Clone,Copy)]
pub struct OwnerChain{holder:&'static str,position:Option<usize>,waiting:usize,pending:bool}
impl std::fmt::Display for OwnerChain{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"holder={} queued=",self.holder)?;match self.position{Some(at)=>write!(f,"{at}")?,None=>f.write_str("none")?}write!(f," waiting={} source_pending={}",self.waiting,self.pending)}}
/// 🔐️ The number of lanes that may queue for the command scope: one per claiming lane.
pub const COMMAND_LEASE_WAITERS:usize=8;
/// 🪪️ The original caller binding with its decoder and retirement recipient identities: one lane of the reactor.
pub type LeaseKey=(semio_framework_job::OriginalSourceBinding,(semio_framework_value::retained_clone::NativeAllocationIdentity,u64));
/// 🔐️ The shared command scope as a held lease: a non-owner queues in arrival order and never overwrites the holder, the holder keeps it until its lane releases it, and the head of the queue is granted next. See `🧪️tests/🔣️.json`.
#[derive(Clone,Copy)]
pub struct Lease<K>{holder:Option<K>,armed:bool,waiters:[Option<K>;COMMAND_LEASE_WAITERS]}
/// 🔐️ The command scope lease keyed by the actual caller and decoder.
pub type CommandLease=Lease<LeaseKey>;
impl<K:Copy> Default for Lease<K>{fn default()->Self{Self{holder:None,armed:false,waiters:[None;COMMAND_LEASE_WAITERS]}}}
impl<K:Copy+PartialEq> Lease<K>{
 /// 🔓️ True once no lane holds or awaits the lease.
 pub fn is_idle(&self)->bool{self.holder.is_none()&&self.waiters[0].is_none()}
 /// 🔐️ True while this key holds the lease.
 pub fn holds(&self,key:K)->bool{self.holder==Some(key)}
 /// ⏳️ True while this key is queued for the lease.
 pub fn queued(&self,key:K)->bool{self.waiters.contains(&Some(key))}
 /// 🔓️ Releases the lease held by this key and drops its queue slot; returns whether anything changed.
 pub fn leave(&mut self,key:K)->bool{let mut changed=false;if self.holder==Some(key){self.holder=None;self.armed=false;changed=true}if let Some(at)=self.waiters.iter().position(|waiter|*waiter==Some(key)){self.waiters.copy_within(at+1..,at);self.waiters[COMMAND_LEASE_WAITERS-1]=None;changed=true}changed}
 /// 🛡️ Idle publication releases only a lane whose command source has settled and whose grant its own claim has already used: the granting turn answers false, so a grant that no claim has yet confirmed has no source to settle and must survive until the lane returns for it.
 pub fn leave_if_idle(&mut self,key:K,command_source_pending:bool)->bool{
  !command_source_pending&&!(self.armed&&self.holder==Some(key))&&self.leave(key)
 }
 /// 🔓️ Drops every holder and waiter.
 pub fn clear(&mut self){*self=Self::default()}
 /// 🧭️ Names why `key` does not hold the lease yet, for the silent-gate trace of a parked command.
 pub fn wait_reason(&self,key:K,pending:bool)->&'static str{if self.holds(key){"lease-held"}else if self.holder.is_some(){if self.queued(key){"lease-other-holder-queued"}else{"lease-other-holder"}}else if pending{"lease-source-pending"}else if self.waiters[0].is_some_and(|head|head!=key){"lease-behind-queue-head"}else{"lease-unpaid"}}
 /// 🪢️ Names the owner chain blocking `key` for a silent-gate report: who holds the lease, the position of `key` in the queue, how many lanes wait and whether the command source is pending.
 pub fn owner_chain(&self,key:K,pending:bool)->OwnerChain{
  let holder=if self.holds(key){"self"}else if self.holder.is_some(){"other"}else{"none"};
  OwnerChain{holder,position:self.waiters.iter().position(|waiter|*waiter==Some(key)),waiting:self.waiters.iter().flatten().count(),pending}
 }
 /// 🎟️ True once this key holds the lease. A free lease is granted to the head of the queue only; every other key queues once. A grant or a queueing is committed only when `pay` affords it, and the granting turn itself answers false.
 pub fn arbitrate<E>(&mut self,key:K,pending:bool,pay:impl FnOnce()->Result<bool,E>)->Result<bool,E>{
  if self.holds(key){self.armed=false;return Ok(true)}
  let queued=self.queued(key);let head=self.waiters[0];
  let free=self.holder.is_none()&&!pending&&(head.is_none()||head==Some(key));
  if !free&&queued||!pay()?{return Ok(false)}
  if free{if head==Some(key){self.waiters.copy_within(1..,0);self.waiters[COMMAND_LEASE_WAITERS-1]=None}self.holder=Some(key);self.armed=true}else if let Some(slot)=self.waiters.iter_mut().find(|waiter|waiter.is_none()){*slot=Some(key)}
  Ok(false)
 }
}
impl CommandLease{
 fn key(cx:&semio_framework_job::StepContext<'_>)->Option<LeaseKey>{cx.native_receiving_identity().map(|decoder|(semio_framework_job::OriginalSourceBinding::borrow(cx),decoder))}
 fn pay(cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let bytes=2*std::mem::size_of::<SourceScope>();let p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<1||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_retained(p)?;cx.consume_fuel(1);cx.native_receiving_identity().ok_or_else(||semio_framework_value::ValueError::invariant("original command scope requires its actual decoder recipient"))?;Ok(true)}
 /// 🔐️ True while this caller holds the lease.
 pub fn owns(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(cx).is_some_and(|key|self.holds(key))}
 /// ⏳️ True while this caller is queued for the lease.
 pub fn waits(&self,cx:&semio_framework_job::StepContext<'_>)->bool{Self::key(cx).is_some_and(|key|self.queued(key))}
 /// 🔓️ Releases the lease held or awaited by this caller; returns whether anything changed.
 pub fn release(&mut self,cx:&semio_framework_job::StepContext<'_>)->bool{self.release_idle(cx,false)}
 /// 🧯️ Retains the caller's lease or queue slot while its original command source is still pending.
 pub fn release_idle(&mut self,cx:&semio_framework_job::StepContext<'_>,command_source_pending:bool)->bool{
  Self::key(cx).is_some_and(|key|self.leave_if_idle(key,command_source_pending))
 }
 /// 🎟️ True once this caller holds the lease; see [`Lease::arbitrate`].
 pub fn claim(&mut self,pending:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let Some(key)=Self::key(cx)else{bind_decoder(cx)?;return Ok(false)};
  self.arbitrate(key,pending,||Self::pay(cx))
 }
}
/// 📣️ Borrows the original routing owners without transferring their authority.
pub struct HostEventRoutingCtx<'a, A: ArtifactApp> {
 pub host_events: &'a mut HostEvents,
 pub tools: &'a mut ToolOperations<A>,
 pub stores: &'a mut InstanceStores<A>,
 pub original_host_event_command: &'a mut semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>,
 pub original_host_event_scope: &'a mut SourceScope,
 pub original_command_scope: &'a mut CommandLease,
 pub shared_pending: bool,
}
impl<A: ArtifactApp> HostEventRoutingCtx<'_, A> {
 pub fn action_host_event_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{if !self.host_events.action_delivery.terminal_is_empty(){return self.host_events.action_delivery.close_demands(body)}Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<HostEvent>>()+4*std::mem::size_of::<bool>(),depth:1,..Default::default()})}
 pub fn close_action_host_events(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{if !self.host_events.action_delivery.terminal_is_empty(){self.host_events.action_delivery.close_step(cx)?;return Ok(())}let d=self.action_host_event_close_demands(cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_turn(cx,d,|_|{if self.host_events.queue.is_empty(){self.host_events.delivering=false;self.host_events.reply=false;self.host_events.action_event_complete=false;self.host_events.action_event_removed=false;}else{*self.host_events.action_delivery.event=self.host_events.queue.pop_front();}semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work:1}})?;Ok(())})}
 pub fn claim_original_host_event_scope(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let pending=self.original_host_event_command.pending()||self.host_events.routes.delivering||!self.host_events.routes.delivery_is_empty();claim_scope(&mut self.original_host_event_scope,pending,cx)}
 pub fn close_original_host_event_source(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_value::RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{if self.original_host_event_command.pending(){return crate::dispatch_runtime_command::close_original_typed_source(&mut self.original_host_event_command,&mut self.tools.typed_operation_reservations,&mut self.host_events.host_event_operations,cx)}let before=cx.retained_progress();if !self.host_events.routes.delivery_is_empty(){self.host_events.routes.close_delivery(cx)?;}else{self.host_events.routes.finish_cancelled(cx)?;}Ok(semio_framework_value::RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}
 pub fn claim_original_command_scope(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let pending=self.shared_pending;self.original_command_scope.claim(pending,cx)}
 /// 🔓️ Releases the command scope held or awaited by this lane; a lane calls it on every completion, error and close.
 pub fn release_original_command_scope(&mut self,cx:&semio_framework_job::StepContext<'_>)->bool{self.original_command_scope.release(cx)}
 pub fn capture_original_host_event_route(&mut self,meta:Option<&ActionMeta>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if !self.claim_original_command_scope(cx)?{let reason=match CommandLease::key(cx){Some(key)=>self.original_command_scope.wait_reason(key,self.shared_pending),None=>"lease-decoder-unbound"};cx.note_silent_gate(reason,None);if let Some(key)=CommandLease::key(cx){semio_framework_job::StepContext::note_silent_gate_owners(format_args!("{}",self.original_command_scope.owner_chain(key,self.shared_pending)))}return Ok(false)}
  if self.host_events.routes.delivering{return Ok(true)}let Some(meta)=meta.filter(|meta|meta.view_state.is_some())else{return Ok(true)};if self.tools.live_runtime_instance_id!=Some(meta.instance_id)||meta.actor.as_str()!=self.stores.store.local_actor_id().0.as_str(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"host event routing requires its actual mounted actor and instance").into())}let captured=self.host_events.routes.capture(meta,cx)?;if !captured{cx.note_silent_gate("host-route#capture-pending",None)}Ok(captured)
 }
}

/// 🔎 Borrows original host-event state for retirement quotation.
pub struct HostEventRoutingRef<'a, A: ArtifactApp> { pub host_events: &'a HostEvents, pub original_host_event_command: &'a semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>, pub original_host_event_scope: &'a SourceScope, pub original_command_scope: &'a CommandLease }
impl<A: ArtifactApp> HostEventRoutingRef<'_, A> {
 pub fn action_host_event_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{if !self.host_events.action_delivery.terminal_is_empty(){return self.host_events.action_delivery.close_demands(body)}Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<HostEvent>>()+4*std::mem::size_of::<bool>(),depth:1,..Default::default()})}
 pub fn original_host_event_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{if self.original_host_event_command.pending(){return crate::dispatch_runtime_command::original_typed_source_close_demands(&self.original_host_event_command,body)}if !self.host_events.routes.delivery_is_empty(){return self.host_events.routes.delivery_close_demands(body)}Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<(bool,bool,u64)>(),depth:1,..Default::default()})}
 pub fn owns_original_command_scope(&self,cx:&semio_framework_job::StepContext<'_>)->bool{self.original_command_scope.owns(cx)}
 pub fn awaits_original_command_scope(&self,cx:&semio_framework_job::StepContext<'_>)->bool{self.original_command_scope.waits(cx)}
 pub fn owns_original_host_event_source(&self,cx:&semio_framework_job::StepContext<'_>)->bool{self.original_host_event_scope.is_some_and(|(scope,decoder)|scope.matches(cx)&&cx.native_receiving_identity()==Some(decoder))&&(self.original_host_event_command.pending()||self.host_events.routes.delivering||!self.host_events.routes.delivery_is_empty())}
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
