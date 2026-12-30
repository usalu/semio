//! 👷️ Pure Work laws retain one authentic physical source for every close turn and root retirement.
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_job::{OriginalTurnFailure,OriginalTurnPrimary,StepContext,InteractiveJobCloseStep,OperationId,Generation,receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,ValueRefusalKind};
use semio_framework_value_native_owned::{NativeReceive,OriginalReceivingPrimary};
use semio_framework_value_native_receiving_original::NativeReceivingOriginal;
/// 🪙️ Runs one effect-shaped original action in the turn's own effect and settles its progress and performed work once.
fn settled<E:Into<OriginalTurnPrimary>>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,E>)->Result<RetainedCloneStep,OriginalTurnFailure>{
 let grant=cx.retained_grant();let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|run(effect))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};
 let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
 receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work:turn.work.max(performed)})
}
fn covers_original_grant(available:RetainedCloneGrant,original:RetainedCloneGrant)->bool{original.maximum_items<=available.maximum_items&&original.maximum_copy_bytes<=available.maximum_copy_bytes&&original.maximum_capacity_bytes<=available.maximum_capacity_bytes&&original.maximum_release_bytes<=available.maximum_release_bytes&&original.maximum_depth<=available.maximum_depth}
/// 🫴️ Advances one receiving scope of the turn and debits its quoted grant and work to the same caller.
fn receive_scope<I:semio_framework_value::retirement::RetireOwned+Sync+'static,T:NativeReceive<I>>(cx:&mut StepContext<'_>,owner:&mut NativeReceivingOriginal<I,T>,quote:&mut Option<(usize,u64,RetainedCloneGrant)>,native:&mut Option<semio_framework_value_native_owned::native_decoding::NativeReceivingFailure>)->Result<(),OriginalTurnFailure>{
 let issued=cx.retained_grant();let requested_units=cx.fuel_remaining();let mut scope=None;let mut stepped=None;
 let received=cx.with_native_receiving(&mut scope,|control,available|{let(body,units,grant)=quote.unwrap_or((available.maximum_copy_bytes,requested_units,available));if !covers_original_grant(available,grant){return Ok(())}stepped=Some(match control.source_witness(){Ok(witness)=>owner.advance(control,witness,body,units,grant),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})});*quote=owner.advance_pending().then_some((body,units,grant));Ok(())});
 let ready=match received{Ok(ready)=>ready,Err(error)=>{if let Some(RetainedWorkPoll::Complete(turn))=stepped.take(){if let Err(failure)=turn.result{*native=Some(failure)}}return Err(error)}};if !ready{return Ok(())}
 let refused=|message:&'static str|ValueError::literal(ValueRefusalKind::InvalidValue,message);
 let scope=scope.ok_or_else(||refused("original fixture receiving scope vanished"))?;
 if scope.source_refusal.is_some()||scope.call.is_err(){if let Some(RetainedWorkPoll::Complete(turn))=stepped.take(){if let Err(failure)=turn.result{*native=Some(failure)}}return Err(refused("original fixture receiving scope refused").with_retained_progress(scope.retained_progress()).into())}
 let Some(stepped)=stepped else{return Ok(())};
 let(progress,work)=match stepped{RetainedWorkPoll::Pending{work}=>(Default::default(),work),RetainedWorkPoll::Complete(turn)=>{let progress=match turn.result{Ok(step)=>step.progress(),Err(failure)=>{let progress=failure.retained_progress();*native=Some(failure);progress}};(progress,turn.work)}};
 let receipt=cx.consume_receiving_retained(issued,progress);cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));receipt.map_err(Into::into)
}
/// 🚦️ A receiving refusal keeps either its original turn failure or the complete native receiving failure owner with every retained cause; the caller retires it through [`OriginalWorkFixture::retire_owned`].
#[derive(Debug,semio_framework_value::RetireOwned)]
pub enum OriginalReceiveFailure{Turn(OriginalTurnFailure),Native(semio_framework_value_native_owned::native_decoding::NativeReceivingFailure),NativeAndTurn{native:semio_framework_value_native_owned::native_decoding::NativeReceivingFailure,turn:OriginalTurnFailure}}
impl From<OriginalTurnFailure> for OriginalReceiveFailure{fn from(failure:OriginalTurnFailure)->Self{Self::Turn(failure)}}
impl OriginalReceiveFailure{
 /// 📏️ The actual retained progress of whichever failure owner was kept.
 pub fn retained_progress(&self)->semio_framework_value::RetainedCloneProgress{match self{Self::Turn(failure)=>failure.retained_progress(),Self::Native(failure)=>failure.retained_progress(),Self::NativeAndTurn{native,..}=>native.retained_progress()}}
 /// 🛬️ Borrows the complete original receiving causes, when the failure selected that domain.
 pub fn receiving(&self)->Option<&OriginalReceivingPrimary>{match self{Self::Turn(failure)=>failure.primary_receiving(),Self::Native(failure)=>Some(failure.primary()),Self::NativeAndTurn{native,..}=>Some(native.primary())}}
}
/// 🎟️ One finite original fixture stock is held from initial work through terminal close.
pub struct OriginalWorkFixture{caller:OriginalJobFixtureCaller,decoder:semio_framework_job::OriginalJobDecodeOwner,source_stock:RetainedCloneGrant}
impl OriginalWorkFixture{
 pub const fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096}}
 pub fn new()->Self{Self::with_identity(OperationId(991),Generation(17))}
 pub fn with_identity(operation:OperationId,generation:Generation)->Self{Self::with_source(operation,generation,Self::stock(),||Some(1),u64::MAX,1<<20)}
 /// 🌐️ Models the browser host: every turn is issued the host Interactive lane's fresh fuel, and all turns together draw on one initiating-event lifetime stock (`HostLifetimeStock`) instead of the finite whole-operation stock of [`Self::new`], so a large document is bounded by per-turn fuel and not by a one-time allowance (the Source's own work ledger is that same lifetime stock); pass `HostLifetimeStock::FUEL` of the artifact laws as `lifetime_fuel`.
 pub fn hosted(lifetime_fuel:u64)->Self{let mut fixture=Self::with_source(OperationId(991),Generation(17),Self::stock(),||Some(1),u64::MAX,lifetime_fuel);fixture.caller.renew_each_turn(super::OriginalFixtureCaller::turn_fuel(),lifetime_fuel);fixture}
 /// 🧮️ The lifetime fuel a [`Self::hosted`] fixture has not yet spent.
 pub fn lifetime_fuel_remaining(&self)->Option<u64>{self.caller.lifetime_fuel_remaining()}
 /// 🏛️ Admits actual finite caller roots from independently authored fixture policy before any job step. The decoder prerequisites are admitted first, exactly as the production receiving turns find them.
 pub fn with_source(operation:OperationId,generation:Generation,source_stock:RetainedCloneGrant,clock:fn()->Option<u64>,deadline:u64,fuel:u64)->Self{let mut caller=OriginalJobFixtureCaller::admit(operation,generation,source_stock,clock,deadline,fuel);caller.retain_dispatch().expect("original fixture retains its Source dispatch");let decoder=caller.admitted_decoder();Self{caller,decoder,source_stock}}
 /// 🛑 Borrows the actual initiating cancellation root without creating an alias.
 pub fn cancel(&self)->&semio_framework_job::CancelToken{self.caller.cancel()}
 pub fn turn<T>(&mut self,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{self.caller.turn_with_decoder(grant,&mut self.decoder,run)}
 /// ⏱️ Narrows one authentic work loan without replacing its physical caller or spending future turn fuel.
 pub fn work_turn<T>(&mut self,grant:RetainedCloneGrant,fuel:u64,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{self.turn(grant,|cx|{let mut value=None;cx.with_original_work_loan(fuel,cx.deadline_us(),|cx|{value=Some(run(cx)?);Ok(())})?;Ok(value.unwrap())})}
 /// 🪙️ Runs one effect-shaped retained step inside a genuine original Source turn whose effect carries exactly `grant`; `None` when the turn did not fund the step.
 pub fn with_effect<R>(&mut self,grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Option<R>{self.turn(Self::stock(),|cx|Ok(cx.with_original_effect(grant,|_,effect|operation(effect))?.map(|(output,_)|output))).expect("original fixture turn")}
 pub fn close<A:semio_plugin_decl_app::ArtifactApp,W:semio_plugin_retained_command::ArtifactCommandWork<A>>(&mut self,work:&mut W,grant:RetainedCloneGrant)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{self.caller.retirement_turn_with_decoder(grant,&mut self.decoder,|cx|{
  use semio_plugin_ownership::bounded_ownership::{original_lifecycle_step,PluginLifecycleStep};
  let demand=semio_framework_value::RetirementDemand{copy_bytes:work.next_close_copy_byte_demand()?,capacity_bytes:work.next_close_capacity_byte_demand(cx.retained_grant().maximum_copy_bytes)?,release_bytes:work.next_close_release_byte_demand()?,depth:work.next_close_depth_demand()?};
  let loan=cx.retained_grant();let step=original_lifecycle_step(cx,loan,demand,|same,_|{let step=match work.close_step(same)?{InteractiveJobCloseStep::Pending{progress}=>PluginLifecycleStep::Progress(progress),InteractiveJobCloseStep::Complete{progress}=>PluginLifecycleStep::Complete(progress),InteractiveJobCloseStep::Blocked=>PluginLifecycleStep::Blocked{reason:"original Work fixture awaits retained child custody"}};Ok((step,work.terminal_is_empty()))})?;
  Ok(match step{PluginLifecycleStep::Progress(progress)=>InteractiveJobCloseStep::Pending{progress},PluginLifecycleStep::Complete(progress)=>InteractiveJobCloseStep::Complete{progress},PluginLifecycleStep::Blocked{..}|PluginLifecycleStep::AwaitingInput{..}=>InteractiveJobCloseStep::Blocked})
 })}
 /// ♻️ Retires an original fixture root through this caller's funded physical source.
 pub fn retire_owned<T:semio_framework_value::retirement::RetireOwned>(&mut self,value:T,grant:RetainedCloneGrant){
  use semio_framework_value::ErasedSnapshotRetirement;
  let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);let mut last_fuel=0;let mut last_grant=grant;
  for _ in 0..self.source_stock.maximum_items {
   if owner.terminal_is_empty(){break}
   self.turn(grant,|cx|{
    last_fuel=cx.fuel_remaining();last_grant=cx.retained_grant();let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.selected_demand(body)?;let birth=owner.requires_original_birth();let controlled=ErasedSnapshotRetirement::requires_original_control(&owner);
    if !birth&&!controlled{semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(body,effect))?;return Ok(())}
    if cx.retirement_should_yield()||!cx.retained_work_can_enter(demand){return Ok(())}
    let loan=cx.retained_grant();let Some((polled,_))=cx.with_original_source_effect(loan,|cx,effect|cx.with_native_retirement(|native|native.with_original_close(|original|Ok::<_,ValueError>(if birth{owner.step_original_birth(original,loan)}else{ErasedSnapshotRetirement::close_original_step(&mut owner,original,body,effect)}))))? else{return Ok(())};
    let turn=match polled?{RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},RetainedWorkPoll::Complete(turn)=>turn};semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())
   }).expect("original fixture root retirement");
  }
  assert!(owner.terminal_is_empty(),"finite original fixture source must fund root retirement: type={} demand={:?} work={:?} control={} birth={} grant={last_grant:?} fuel={last_fuel}",std::any::type_name::<T>(),owner.selected_demand(last_grant.maximum_copy_bytes),owner.next_computational_work(last_grant.maximum_copy_bytes),ErasedSnapshotRetirement::requires_original_control(&owner),owner.requires_original_birth());
 }
 /// ♻️ Retires the whole native receiver through its typed original-controlled retirement owner.
 pub fn retire_receiver<I,T>(&mut self,owner:NativeReceivingOriginal<I,T>,grant:RetainedCloneGrant) where I:semio_framework_value::retirement::RetireOwned+Sync,T:NativeReceive<I>{self.retire_owned(owner,grant)}
 /// 🛬️ Receives the caller's genuine original input with the same decoder, grants and funded cleanup.
 pub fn receive_native<I,T>(&mut self,input:I,grant:RetainedCloneGrant)->T where I:semio_framework_value::retirement::RetireOwned+Sync,T:NativeReceive<I>{
  self.try_receive_native(input,grant).unwrap_or_else(|failure|panic!("original native fixture receiving: {failure:?}"))
 }
 /// 🪪️ Admits the caller's genuine original input as a Source, driving its owner, projection and publication turns under the same decoder grants.
 pub fn admit_source<I:semio_framework_value::retirement::RetireOwned+Sync>(&mut self,input:I,grant:RetainedCloneGrant)->semio_framework_value::retained_clone::RetainedCloneSource<I>{
  let mut admission=semio_framework_value::retained_clone::RetainedCloneSource::<I>::admission_owned(input,());let mut source=None;
  for _ in 0..self.source_stock.maximum_items{if source.is_some()&&admission.terminal_is_empty(){break}self.turn(grant,|cx|{let phase=admission.phase();settled(cx,|effect|RetainedWorkPoll::Complete(match phase{"ready"=>admission.take_output(&mut source,effect),"projectionStart"=>admission.project_owned(effect),_=>admission.advance(effect)}))?;Ok(())}).expect("original native fixture source admission");}
  assert!(admission.terminal_is_empty());source.expect("original fixture source is admitted")
 }
 /// 🚦️ Returns the complete original receiving refusal after funding every partially constructed owner.
 pub fn try_receive_native<I,T>(&mut self,input:I,grant:RetainedCloneGrant)->Result<T,OriginalReceiveFailure> where I:semio_framework_value::retirement::RetireOwned+Sync,T:NativeReceive<I>{
  let source=self.admit_source(input,grant);let mut owner=NativeReceivingOriginal::<I,T>::new(source);
  let mut failure=None;let mut quote=None;
  for _ in 0..self.source_stock.maximum_items{
   if owner.output_ready()&&!owner.advance_pending(){break}
   let mut native=None;let result=self.turn(grant,|cx|receive_scope(cx,&mut owner,&mut quote,&mut native));
   if (native.is_some()||result.is_err())&&semio_framework_job::runtime_diagnostics_enabled(){eprintln!("original fixture receiving refusal: native={native:?}; turn={:?}; pending={}; ready={}; quote={quote:?}; owner={}",result.as_ref().err(),owner.advance_pending(),owner.output_ready(),owner.retirement_diagnostic());}
   match(native,result){(Some(native),Err(turn))=>{failure=Some(OriginalReceiveFailure::NativeAndTurn{native,turn});break},(Some(native),Ok(()))=>{failure=Some(OriginalReceiveFailure::Native(native));break},(None,Err(turn))=>{failure=Some(OriginalReceiveFailure::Turn(turn));break},(None,Ok(()))=>{}}
  }
  if failure.is_some(){for _ in 0..self.source_stock.maximum_items{if !owner.advance_pending(){break}let mut recovery_native=None;self.turn(grant,|cx|receive_scope(cx,&mut owner,&mut quote,&mut recovery_native)).expect("original fixture receiving failure recovery");if let Some(error)=recovery_native{self.retire_owned(error,grant);}}}
  assert!(!owner.advance_pending(),"original receiver action must settle before output take or close");
  let mut output=None;if failure.is_none(){assert!(owner.output_ready());for _ in 0..self.source_stock.maximum_items{if output.is_some(){break}if let Err(error)=self.turn(grant,|cx|{settled(cx,|effect|match owner.take(&mut output,effect){RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalTurnPrimary::Receiving),work:turn.work})})?;Ok(())}){failure=Some(error.into());break;}}}
  self.retire_receiver(owner,grant);
  if let Some(error)=failure{if let Some(value)=output{self.retire_owned(value,grant);}Err(error)}else{Ok(output.expect("original fixture output transferred"))}
 }
 /// 🧳️ The real typed instance closes under this caller's existing source, preserving both borrowed and original failure owners.
 pub fn close_instance_owner_turn<O:semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner+'static>(&mut self,handle:&semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle,loan:RetainedCloneGrant)->Result<bool,OriginalTurnFailure>{
  handle.with_mut::<O,_>(|owner|Ok(self.turn(loan,|cx|{let demand=owner.retirement_demands(loan.maximum_copy_bytes)?;semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,loan,demand,|same,grant|{let step=owner.close_step(same,grant)?;Ok((step,owner.terminal_is_empty()))})?;Ok(owner.terminal_is_empty())}))).map_err(OriginalTurnFailure::from)?
 }
 pub fn finish(mut self){for _ in 0..self.source_stock.maximum_items{if self.decoder.terminal_is_empty(){break}self.caller.turn(self.source_stock,|cx|cx.with_original_retirement(|cx|{let demand=self.decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;self.decoder.close_on_source(cx)?;Ok(())})).expect("same original fixture decoder close");}assert!(self.decoder.terminal_is_empty(),"finite original fixture source must fund its decoder close");self.caller.retire(self.source_stock);}
}

/// 📋️ Test fixtures supply finite original source policy before receiving their ordered persistent rows.
pub fn receive_persistent_fixture<T>(input:semio_framework_value::DslValue,source_stock:RetainedCloneGrant)->semio_framework_value::persistent::PersistentList<T> where T:NativeReceive<semio_framework_value::DslValue>+Sync{
 let mut fixture=OriginalWorkFixture::with_source(OperationId(992),Generation(17),source_stock,||Some(1),u64::MAX,source_stock.maximum_items as u64*16);
 let grant=RetainedCloneGrant {maximum_items:source_stock.maximum_items.min(64),maximum_copy_bytes:source_stock.maximum_copy_bytes.min(32768),maximum_capacity_bytes:source_stock.maximum_capacity_bytes.min(1<<20),maximum_release_bytes:source_stock.maximum_release_bytes.min(1<<20),maximum_depth:source_stock.maximum_depth};
 let output=fixture.receive_native(input,grant);fixture.finish();output
}

/// 🪟️ A fixture donates its actual view body through native Arc admission before sharing metadata.
pub fn receive_view_fixture(view:semio_framework::ViewModel,source_stock:RetainedCloneGrant)->std::sync::Arc<semio_framework::ViewModel>{
 let mut fixture=OriginalWorkFixture::with_source(OperationId(993),Generation(17),source_stock,||Some(1),u64::MAX,source_stock.maximum_items as u64*16);
 let grant=RetainedCloneGrant{maximum_items:source_stock.maximum_items.min(64),maximum_copy_bytes:source_stock.maximum_copy_bytes.min(32768),maximum_capacity_bytes:source_stock.maximum_capacity_bytes.min(1<<20),maximum_release_bytes:source_stock.maximum_release_bytes.min(1<<20),maximum_depth:source_stock.maximum_depth};
  let mut original=Some(view);let mut output=None;let mut frame=semio_framework_value::native_decoding::NativeSharedAdmission::default();
  for _ in 0..source_stock.maximum_items{if output.is_some(){break}fixture.turn(grant,|cx|semio_plugin_decl_emission::ActionMeta::admit_view_root(&mut original,&mut output,&mut frame,cx)).expect("original fixture view admission");}
 assert!(original.is_none(),"finite original fixture source must fund its view root");fixture.finish();output.expect("original fixture view transferred")
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod receiving_tests;
