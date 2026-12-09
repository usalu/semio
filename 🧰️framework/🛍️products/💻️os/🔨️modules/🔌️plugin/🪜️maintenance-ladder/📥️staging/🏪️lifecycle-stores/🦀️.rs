//! 🪯️ Staged slice of the `lifecycle-stores` band of the mounted artifact instance: its `instance-ladders` members (WP6 step S0 of the instance family).
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::{ArtifactDisposal, ArtifactOwnedDisposer};
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use crate::ladder_bundle::{LadderCtx, LadderRef};
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_ui_contract::*;

/// 🧮️ The work a store close rung charges its caller: the metered work, and at least one unit when the rung physically moved or released anything the child did not meter, because the mounted owner refuses fresh physical progress without a work debit (`original lifecycle receipt differs from its caller authority`).
#[doc(hidden)]
pub fn original_close_work(performed:u128,progress:&RetainedCloneProgress)->u128{performed.max(u128::from(*progress!=RetainedCloneProgress::default()))}

/// 🏪️ Original store disposal keeps body, concrete frame and stage advance on separate grants.
#[doc(hidden)]
pub const ORIGINAL_STORE_LANES:[&str;8]=["document","config","draft","presence","transient","interaction","windowConfig","windowTransient"];

#[doc(hidden)]
pub fn original_disposal_demands<T>(slot:&ArtifactDisposal<T>,owner:&T,body:usize)->Result<RetirementDemand,ValueError>{
 let disposer=slot.as_ref().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"store close has no original disposal authority"))?;
 if disposer.terminal_is_empty(owner){return Ok(RetirementDemand{release_bytes:{let bytes=disposer.terminal_frame_release_bytes().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"terminal disposer has no original physical frame authority"))?;if bytes!=size_of_val(&**disposer){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"terminal disposer changed its declared original Box extent"));}bytes},depth:1,..Default::default()});}
 disposer.retirement_demands(owner,body)
}

#[doc(hidden)]
pub fn original_disposal_step<T>(slot:&mut ArtifactDisposal<T>,owner:&mut T,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(PluginLifecycleStep,bool),Fault>{
 let grant=effect.grant();
 let demand=original_disposal_demands(slot,owner,grant.maximum_copy_bytes).map_err(|error|Fault::from(error.into_message()))?;
 if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok((PluginLifecycleStep::Progress(Default::default()),false));}
 let disposer=slot.as_mut().expect("quoted original disposer");
 if disposer.terminal_is_empty(owner){let bytes=demand.release_bytes;slot.take();return Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}),true));}
 let step=disposer.close_step(owner,effect)?;
 if matches!(step,PluginLifecycleStep::Complete(_))&&!disposer.terminal_is_empty(owner){return Err(Fault::from("store disposer claimed a false original terminal witness"));}
 Ok((match step{PluginLifecycleStep::Complete(progress)=>PluginLifecycleStep::Progress(progress),other=>other},false))
}

#[doc(hidden)]
pub fn original_disposal_step_cold<T>(slot:&mut ArtifactDisposal<T>,owner:&mut T,grant:RetainedCloneGrant)->Result<(PluginLifecycleStep,bool),Fault>{
 let mut wallet=semio_framework_value::AuthoringWallet::new(grant,64);
 match wallet.run(grant,64,|effect|original_disposal_step(slot,owner,effect)).map_err(|error|Fault::from(error.into_message()))?{Some(done)=>done.output,None=>Ok((PluginLifecycleStep::Progress(Default::default()),false))}
}

impl<'ctx, A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static, X: InstanceExtension> LadderCtx<'ctx, A, M, X> {
 pub fn close_owned_stores_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<PluginLifecycleStep,Fault>{
  let grant=effect.grant();
  let demand=self.shared().close_owned_stores_demands(grant.maximum_copy_bytes).map_err(|error|Fault::from(error.into_message()))?;
  if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{semio_framework_job::StepContext::note_silent_gate_unscoped("close-owned-stores:demand-unfunded",grant,||semio_plugin_ownership::bounded_ownership::plugin_grant_demand_text(demand,grant));return Ok(PluginLifecycleStep::Progress(Default::default()));}
  if self.close.close_owned_advance_ready{let step=match self.close.close_owned_stage{0 if !self.stores.store.terminal_is_empty()=>Some(self.stores.store.box_close_step(grant)),1 if !self.stores.config_store.terminal_is_empty()=>Some(self.stores.config_store.box_close_step(grant)),2 if !self.stores.draft_store.terminal_is_empty()=>Some(self.stores.draft_store.box_close_step(grant)),5 if !self.stores.interaction_store.terminal_is_empty()=>Some(self.stores.interaction_store.box_close_step(grant)),_=>None};if let Some(step)=step{return step.map(|step|PluginLifecycleStep::Progress(step.progress())).map_err(ValueError::into_fault)}self.close.close_owned_stage += 1;self.close.close_owned_advance_ready=false;return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
  let (step,ready)=match self.close.close_owned_stage{
   0=>{original_disposal_step(&mut self.close.close_document_disposer,&mut self.stores.store,effect)?},
   1=>{original_disposal_step(&mut self.close.close_config_disposer,&mut self.stores.config_store,effect)?},
   2=>{original_disposal_step(&mut self.close.close_draft_disposer,&mut self.stores.draft_store,effect)?},
   3=>{original_disposal_step(&mut self.close.close_presence_disposer,&mut self.stores.presence_store,effect)?},
   4=>{original_disposal_step(&mut self.close.close_transient_disposer,&mut self.stores.transient_store,effect)?},
   5=>{original_disposal_step(&mut self.close.close_interaction_disposer,&mut self.stores.interaction_store,effect)?},
   6=>{if self.stores.window_config_store.terminal_is_empty(){(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}),true)}else{(self.stores.window_config_store.close_step(effect)?,false)}},
   7=>{if self.stores.window_transient_store.terminal_is_empty(){(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}),true)}else{(self.stores.window_transient_store.close_step(effect)?,false)}},
   _=>return Ok(PluginLifecycleStep::Complete(Default::default())),
  };
  self.close.close_owned_advance_ready=ready;Ok(match step{PluginLifecycleStep::Complete(progress)=>PluginLifecycleStep::Progress(progress),other=>other})
 }
}

impl<'v, A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static, X: InstanceExtension> LadderRef<'v, A, M, X> {
 pub fn close_owned_stores_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.close.close_owned_advance_ready{return Ok(match self.close.close_owned_stage{0 if !self.stores.store.terminal_is_empty()=>self.stores.store.box_close_demands(),1 if !self.stores.config_store.terminal_is_empty()=>self.stores.config_store.box_close_demands(),2 if !self.stores.draft_store.terminal_is_empty()=>self.stores.draft_store.box_close_demands(),5 if !self.stores.interaction_store.terminal_is_empty()=>self.stores.interaction_store.box_close_demands(),_=>RetirementDemand{depth:1,..Default::default()}});}
  match self.close.close_owned_stage{
   0=>original_disposal_demands(&self.close.close_document_disposer,&self.stores.store,body),
   1=>original_disposal_demands(&self.close.close_config_disposer,&self.stores.config_store,body),
   2=>original_disposal_demands(&self.close.close_draft_disposer,&self.stores.draft_store,body),
   3=>original_disposal_demands(&self.close.close_presence_disposer,&self.stores.presence_store,body),
   4=>original_disposal_demands(&self.close.close_transient_disposer,&self.stores.transient_store,body),
   5=>original_disposal_demands(&self.close.close_interaction_disposer,&self.stores.interaction_store,body),
   6=>if self.stores.window_config_store.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{self.stores.window_config_store.retirement_demands(body)},
   7=>if self.stores.window_transient_store.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{self.stores.window_transient_store.retirement_demands(body)},
   _=>Ok(Default::default()),
  }
 }
}

