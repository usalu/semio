//! 🔐️ Exact admission, borrowing and retirement of an owned tool context.
use crate::ArtifactApp;
use crate::tool_contract::ArtifactOwnedToolJobContext;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,retirement::{RetirementCursor,RetirementStep,RetireOwned,controlled::ControlledRetirement},shared_issuance::{SealedShared,SharedIssuer},retained_clone::RetainedCloneProgress};
use semio_framework_job::StepContext;
use std::mem::ManuallyDrop;
#[path="../📸️fields/🦀️.rs"]
mod original_fields;
pub use original_fields::{ContextViewLease,ContextOwnedFields,ContextOriginalResidual,ContextRetirementParts,ContextToolRunMetadata,ContextToolRunSources};

#[path="../../../👷️job/🎯️completion-and-owned-context/📥️provisional/🦀️.rs"]
mod original_provisional;

/// 🔐️ No raw Arc, Weak or infallible alias cloning escapes the original context issuer.
pub struct ArtifactOwnedContextHandle<A:ArtifactApp>{
 source:ManuallyDrop<Option<SealedShared<ArtifactOwnedToolJobContext<A>>>>,
}
impl<A:ArtifactApp> ArtifactOwnedContextHandle<A>{
 pub fn get(&self)->&ArtifactOwnedToolJobContext<A>{
  self.source.as_ref().expect("original context already transferred").get()
 }
 /// 🪜️ Stages the captured original context into its sealed handle under the paid Source grant, handing the untouched original back while the grant is short.
 pub fn stage_original_step(original:&mut Option<ArtifactOwnedToolJobContext<A>>,sealed:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if sealed.is_some() {
   return Ok(true);
  }
  if original.is_none() || cx.should_yield() || cx.fuel_remaining() < SealedShared::<ArtifactOwnedToolJobContext<A>>::source_admission_work_demand() {
   return Ok(false);
  }
  let grant = cx.retained_grant();
  let demand = SealedShared::<ArtifactOwnedToolJobContext<A>>::source_admission_demand()?;
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
   return Ok(false);
  }
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  let turn = cx.with_original_effect(grant, |_, effect| {
   let mut output = None;
   let mut turn = SealedShared::<ArtifactOwnedToolJobContext<A>>::admit_from(original, SharedIssuer::owned(), &mut output, effect);
   if let Some(source) = output {
    *sealed = Some(Self { source: ManuallyDrop::new(Some(source)) });
   } else if let Err(error) = &turn.result {
    if error.kind == ValueRefusalKind::WorkLimit {
     turn.result = Ok(semio_framework_value::RetainedCloneStep::Progress(error.retained_progress()));
    }
   }
   turn
  })?;
  let Some((turn, _)) = turn else { return Ok(false) };
  semio_framework_job::receive_original_retained_work(cx, turn)?;
  Ok(sealed.is_some())
 }
 /// 🪪️ Completes admission once the sealed handle holds every original source issuer.
 pub fn advance_admission(&mut self,_cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.source_issuers_ready(){Ok(true)}else{Err(unadmitted().into())}
 }
 pub fn source_issuers_ready(&self)->bool{self.get().source_issuers_ready()}
 pub fn try_duplicate(&self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(Self,RetainedCloneProgress)>{
  match self.source.as_ref(){
   Some(source)=>{let turn=source.try_duplicate(effect);RetainedWorkOutcome{result:turn.result.map(|(source,progress)|(Self{source:ManuallyDrop::new(Some(source))},progress)),work:turn.work}},
   _=>RetainedWorkOutcome{result:Err(unadmitted()),work:0}
  }
 }
}
impl<A:ArtifactApp> std::ops::Deref for ArtifactOwnedContextHandle<A>{type Target=ArtifactOwnedToolJobContext<A>;fn deref(&self)->&Self::Target{self.get()}}
impl<A:ArtifactApp> AsRef<ArtifactOwnedToolJobContext<A>> for ArtifactOwnedContextHandle<A>{fn as_ref(&self)->&ArtifactOwnedToolJobContext<A>{self.get()}}
impl<A:ArtifactApp> Drop for ArtifactOwnedContextHandle<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.source.is_none(),"captured original context requires granted issuer handback");}}

fn unadmitted()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"captured context retains original child, peer, tool-run and gesture issuers")}
pub struct Cursor<A:ArtifactApp>{source:ArtifactOwnedContextHandle<A>,owner:Option<ControlledRetirement<SealedShared<ArtifactOwnedToolJobContext<A>>>>}
impl<A:ArtifactApp> Cursor<A>{fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{match self.source.source.as_ref(){Some(_)=>Ok(RetirementDemand{depth:1,..Default::default()}),None=>self.owner.as_ref().map_or(Ok(Default::default()),|owner|owner.next_demand(body))}}}
impl<A:ArtifactApp> RetireOwned for ArtifactOwnedContextHandle<A>{type RetirementCursor=Cursor<A>;fn retirement_seed(self)->Self::RetirementCursor{Cursor{source:self,owner:None}}fn controlled_retirement_supported()->bool{true}}
impl<A:ArtifactApp> Cursor<A>{
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{
  let grant=effect.grant();
  if self.terminal_is_empty(){return RetirementStep::Complete(0);}
  if grant.maximum_items==0{return RetirementStep::BudgetExhausted;}
  match self.source.source.as_ref(){Some(_)=>{if grant.maximum_depth==0{return RetirementStep::BudgetExhausted;}if let Err(error)=semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect){return RetirementStep::Failure(error.into(),effect.performed_work())}let Some(source)=self.source.source.take()else{unreachable!()};self.owner=Some(ControlledRetirement::retain(source));return RetirementStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()},effect.performed_work());},None=>{}}
  let Some(owner)=self.owner.as_mut()else{return RetirementStep::Failure(ValueError::literal(ValueRefusalKind::InvariantViolated,"captured context owner is absent").into(),0)};
  let step=match owner.step(body,effect){RetainedWorkPoll::Pending{work}=>RetirementStep::Pending(work),RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(step)=>RetirementStep::Progress(step.progress(),turn.work),Err(error)=>RetirementStep::Failure(error,turn.work)}};
  if owner.terminal_is_empty(){self.owner.take();}
  step
 }
}
impl<A:ArtifactApp> RetirementCursor for Cursor<A>{
 fn next_demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.demands(maximum_body_bytes)}

 semio_framework_value::native_retirement_reply!();
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{match self.owner.as_ref(){Some(owner)=>owner.next_computational_work(body),None=>Ok(u64::from(!self.terminal_is_empty()))}}
 fn terminal_is_empty(&self)->bool{self.source.source.is_none()&&self.owner.is_none()}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?.copy_bytes)}
 fn next_birth_bytes(&self,body:usize)->Option<usize>{self.demands(body).ok().map(|demand|demand.capacity_bytes)}
 fn next_close_byte_demand(&self)->Option<usize>{self.demands(0).ok().map(|demand|demand.release_bytes)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.demands(0)?.depth)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<A:ArtifactApp> Drop for Cursor<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original context payload remains with its concrete issuers");}}
