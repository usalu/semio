//! ♻️ Intrinsic history retirement returns every original read and its exact issuer before closing typed entries and bounded native backing.
use super::*;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,FactoryAuthority,ArtifactOwnedValueRetirementFactory,FactoryOwnedRetirement,ErasedSnapshotRetirement};
use semio_framework_value::retained_clone::{RetainedCloneClose,retained_clone_grant_admits};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor,RetirementStep};
use std::{mem::{ManuallyDrop,size_of},sync::Arc};
#[doc(hidden)]
pub struct LedgerRetirement<T:RetireOwned>{ledger:ManuallyDrop<Option<ArtifactHistoryLedger<T>>>,payload:ManuallyDrop<Option<T>>,factory:ManuallyDrop<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<T>>>>,ticket:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,intrinsic:RetainedCloneClose,authority:Option<FactoryAuthority>,returned:Option<ArtifactHistoryReadKey>}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn nested(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.depth=d.depth.checked_add(1).ok_or_else(||ValueError::literal(protocol::value::ValueRefusalKind::DepthLimit,"intrinsic history child depth overflow"))?;Ok(d)}
impl<T:RetireOwned> LedgerRetirement<T>{
 fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(ticket)=self.ticket.as_ref(){return nested(semio_framework_value::factory_ticket_demands(ticket,body)?)}
  if !self.intrinsic.is_empty(){return nested(self.intrinsic.next_owner_demands::<T>(false,&None,body)?)}
  if let Some(authority)=self.authority.as_ref(){return if authority.terminal_is_empty(){Ok(header::<Option<FactoryAuthority>>())}else{nested(authority.demands(body)?)}}
  if self.payload.is_some(){return if self.factory.is_some(){nested(FactoryOwnedRetirement::<T>::original_admission_demands(&self.payload))}else{self.intrinsic.next_owner_demands::<T>(true,&None,body)}}
  if let Some(key)=self.returned{let ledger=self.ledger.as_ref().ok_or_else(||ValueError::literal(protocol::value::ValueRefusalKind::InvariantViolated,"intrinsic history retirement lost its ledger"))?;if ledger.next_retained_read_key()!=Some(key){return Ok(header::<(T,ArtifactHistoryReadKey)>())}return nested(ledger.retained_read_return_demands(key,body)?)}
  if self.factory.is_some(){return Ok(header::<FactoryAuthority>())}
  if let Some(ledger)=self.ledger.as_ref(){if let Some(demand)=ledger.abandoned_directory_demand(){return Ok(demand)}if ledger.next_retained_read_key().is_some(){return Ok(header::<Option<ArtifactHistoryReadKey>>())}if !ledger.is_empty(){return Ok(header::<T>())}if !ledger.terminal_is_empty(){return Err(ValueError::literal(protocol::value::ValueRefusalKind::OwnershipLimit,"intrinsic history retirement requires its original group decision to settle"))}if ledger.retained_terminal_slot_count()>0{return Ok(header::<Option<Arc<ArtifactGroupVisibility>>>())}return Ok(RetirementDemand{release_bytes:ledger.next_empty_page_release_byte_demand()?,depth:1,..Default::default()})}Ok(Default::default())
 }
 /// ⛽️ Quotes the Work of the same selected branch that `demand` quotes, so a funded turn is never narrower than the child it drives.
 fn work(&self,body:usize)->Result<u64,ValueError>{
  if let Some(ticket)=self.ticket.as_ref(){return if ticket.terminal_is_empty(){Ok(1)}else{ticket.next_computational_work(body)}}
  if !self.intrinsic.is_empty(){return self.intrinsic.next_owner_work::<T>(false,&None,body)}
  if let Some(authority)=self.authority.as_ref(){return if authority.terminal_is_empty(){Ok(1)}else{authority.next_computational_work(body)}}
  if self.payload.is_some(){return if self.factory.is_some(){Ok(1)}else{self.intrinsic.next_owner_work::<T>(true,&None,body)}}
  if let Some(key)=self.returned{if let Some(ledger)=self.ledger.as_ref(){if ledger.next_retained_read_key()==Some(key){return ledger.retained_read_return_work_demand(key,body)}}}
  Ok(1)
 }
 fn empty(&self)->bool{self.ledger.is_none()&&self.payload.is_none()&&self.factory.is_none()&&self.ticket.is_none()&&self.intrinsic.is_empty()&&self.authority.is_none()&&self.returned.is_none()}
}
impl<T:RetireOwned+Sync> LedgerRetirement<T>{
 fn step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,Exit>{
  let g=effect.grant();let d=self.demand(body)?;if !retained_clone_grant_admits(g,d){return Ok(RetainedCloneStep::Progress(Default::default()))}let p=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()};let child=RetainedCloneGrant{maximum_depth:g.maximum_depth.saturating_sub(1),..g};
  let missing=||ValueError::literal(protocol::value::ValueRefusalKind::InvariantViolated,"intrinsic history retirement lost its ledger");
  if self.ticket.is_some(){let poll=semio_framework_value::close_factory_ticket(&mut self.ticket,body,&mut effect.nested(child));return kid(poll).map(|step|RetainedCloneStep::Progress(step.progress()))}
  if !self.intrinsic.is_empty(){return kid(self.intrinsic.step_granted(body,&mut effect.nested(child))).map(|step|RetainedCloneStep::Progress(step.progress()))}
  if let Some(authority)=self.authority.as_mut(){if !authority.terminal_is_empty(){return kid(authority.step(body,&mut effect.nested(child))).map(|step|RetainedCloneStep::Progress(step.progress()))}Exit::pay(effect,1)?;self.authority=None;return Ok(RetainedCloneStep::Progress(p))}
  if self.payload.is_some(){if self.factory.is_some(){let step=kid_value(FactoryOwnedRetirement::<T>::admit_original(&mut self.payload,&mut self.factory,&mut self.ticket,&mut effect.nested(child)))?;return Ok(RetainedCloneStep::Progress(step.progress()))}return Ok(self.intrinsic.begin_granted(&mut self.payload,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}
  if let Some(key)=self.returned{let Some(ledger)=self.ledger.as_mut()else{return Err(missing().into())};if ledger.next_retained_read_key()==Some(key){let inner=&mut effect.nested(child);let step=history_read::complete_in_action(|reply|ledger.return_retained_read_into(key,&mut self.factory,inner,reply))?.map_err(Exit::from)?;return Ok(RetainedCloneStep::Progress(step.progress()))}Exit::pay(effect,1)?;*self.payload=Some(ledger.remove_key(key.key).map_err(|_|ValueError::literal(protocol::value::ValueRefusalKind::InvariantViolated,"returned original history slot changed"))?);self.returned=None;return Ok(RetainedCloneStep::Progress(p))}
  if let Some(factory)=self.factory.take(){Exit::pay(effect,1)?;self.authority=Some(FactoryAuthority::new(factory));return Ok(RetainedCloneStep::Progress(p))}
  if let Some(ledger)=self.ledger.as_mut(){
   if ledger.abandoned_directory_demand().is_some(){let turn=ledger.recover_abandoned_directory(g);let paid=Exit::pay(effect,turn.work);let step=turn.result?;paid?;return Ok(RetainedCloneStep::Progress(step.progress()))}
   if let Some(key)=ledger.next_retained_read_key(){Exit::pay(effect,1)?;self.returned=Some(key);return Ok(RetainedCloneStep::Progress(p))}
   if !ledger.is_empty(){Exit::pay(effect,1)?;let Some(value)=ledger.pop()else{return Err(missing().into())};*self.payload=Some(value);return Ok(RetainedCloneStep::Progress(p))}
   if ledger.retained_terminal_slot_count()>0{Exit::pay(effect,1)?;let(view,mut receipt)=ledger.retire_terminal_slot(g)?;receipt.copied_bytes=d.copy_bytes;if let Some(view)=view{self.authority=Some(FactoryAuthority::new(view))}return Ok(RetainedCloneStep::Progress(receipt))}
   if !ledger.backing_is_empty(){Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(ledger.release_empty_page(g)?.progress()))}
   Exit::pay(effect,1)?;self.ledger.take();return Ok(RetainedCloneStep::Progress(p))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}
type Exit=semio_framework_value::RetirementPollExit;
fn kid(poll:semio_framework_value::OriginalRetirementPoll)->Result<RetainedCloneStep,Exit>{Exit::settled(poll)?.result.map_err(Exit::from)}
fn kid_value(poll:semio_framework_value::RetainedWorkPoll<RetainedCloneStep,ValueError>)->Result<RetainedCloneStep,Exit>{match poll{semio_framework_value::RetainedWorkPoll::Pending{work}=>Err(Exit::Pending(work)),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(Exit::from)}}
impl<T:RetireOwned+Sync> RetireOwned for ArtifactHistoryLedger<T>{type RetirementCursor=LedgerRetirement<T>;fn retirement_seed(self)->Self::RetirementCursor{LedgerRetirement{ledger:ManuallyDrop::new(Some(self)),payload:ManuallyDrop::new(None),factory:ManuallyDrop::new(None),ticket:ManuallyDrop::new(None),intrinsic:Default::default(),authority:None,returned:None}}fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<LedgerRetirement<T>>())}fn controlled_retirement_supported()->bool{T::controlled_retirement_supported()}}
impl<T:RetireOwned+Sync> LedgerRetirement<T>{fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetirementStep{let result=self.step(body,effect);let work=effect.performed_work();match result{Ok(RetainedCloneStep::Complete(p))if p==Default::default()=>RetirementStep::Complete(work),Ok(step)=>RetirementStep::Progress(step.progress(),work),Err(Exit::Pending(_))=>RetirementStep::Pending(work),Err(Exit::Failed(failure))=>RetirementStep::Failure(failure,work)}}}
impl<T:RetireOwned+Sync> RetirementCursor for LedgerRetirement<T>{semio_framework_value::native_retirement_reply!();fn next_demand(&self,b:usize)->Result<RetirementDemand,ValueError>{self.demand(b)}fn next_computational_work(&self,b:usize)->Result<u64,ValueError>{self.work(b)}fn terminal_is_empty(&self)->bool{self.empty()}fn terminal_release_bytes(&self)->Option<usize>{self.empty().then_some(size_of::<Self>())}}
impl<T:RetireOwned> Drop for LedgerRetirement<T>{fn drop(&mut self){assert!(self.empty()||std::thread::panicking(),"intrinsic history retirement retains original slots and issuers until funded terminal closure");if self.empty(){unsafe{ManuallyDrop::drop(&mut self.ledger);ManuallyDrop::drop(&mut self.payload);ManuallyDrop::drop(&mut self.factory);ManuallyDrop::drop(&mut self.ticket);}}}}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::effect_harness::{bank,paid,paid_bounded};
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 use semio_framework_value::{FactoryProducerReply,FactoryProducerReplyComplete,OriginalRetirementFailure,OwnedValueRetirementFactory};
 use semio_framework_value::retained_clone::{OriginalEffectReply,RetainedOwnedProjectionAdmission};
 fn observe<T>(call:impl FnOnce()->T)->(T,usize,usize){let(value,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(call);(value,h.requested_bytes,h.released_bytes)}
 const RETIREMENT_WORK:u64=1<<20;
 static ORIGINAL:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
 #[derive(semio_framework_value::FactoryPayloadRetirement)]
 struct Issuer;
 fn plain()->OwnedValueRetirementFactory<String>{OwnedValueRetirementFactory::<String>::default()}
 impl ArtifactOwnedValueRetirementFactory<String> for Issuer{
  fn retirement_birth_bytes(&self,value:&String)->usize{plain().retirement_birth_bytes(value)}
  fn retire_owned_work_demand(&self,value:&String)->Result<u64,ValueError>{plain().retire_owned_work_demand(value)}
  fn retire_owned_demands(&self,value:&String)->Result<RetirementDemand,ValueError>{plain().retire_owned_demands(value)}
  fn retire_owned<'reply>(&self,value:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,OriginalRetirementFailure>{if let Some(original)=value.as_ref(){ORIGINAL.store(original.as_ptr()as usize,std::sync::atomic::Ordering::Relaxed)}plain().retire_owned(value,effect,reply)}
  fn recover_retire_owned<'reply>(&self,value:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,OriginalRetirementFailure>{plain().recover_retire_owned(value,effect,reply)}
 }
 fn grant(d:RetirementDemand)->RetainedCloneGrant{assert!(d.copy_bytes<=4096&&d.capacity_bytes<=4096,"original history body {:?}",d);RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
 #[test]
 fn original_abandoned_directory_pin_returns_inside_intrinsic_retirement(){let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(7u32).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ArtifactHistoryDirectoryCursor::<u32>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());assert!(ledger.abandoned_directory_demand().is_some());let mut retirement=ControlledRetirement::new(ledger).ok().unwrap();let mut source=bank();let mut work=0u128;for _ in 0..10000{if retirement.terminal_is_empty(){break}let d=retirement.next_demand(4096).unwrap();let turn=paid(&mut source,grant(d),|e,r,recover|if recover{retirement.recover_step_into(4096,e,r)}else{retirement.step_into(4096,e,r)});work+=turn.work;assert!(turn.progress.fits(grant(d)));}assert!(retirement.terminal_is_empty());assert!(work>0);}
 #[test]
 fn original_intrinsic_ledger_returns_same_read_issuer_and_waits_for_owning_projection(){for prefix in [0,1,2]{ORIGINAL.store(0,std::sync::atomic::Ordering::Relaxed);let mut source=bank();let mut ledger=ArtifactHistoryLedger::empty();let d=ledger.initial_page_birth_demand().unwrap();let(p,a,r)=observe(||ledger.admit_initial_page(grant(d)).unwrap());assert_eq!((a,r),(p.retained_capacity_bytes,p.released_bytes));let original="actual native α".repeat(1024);let pointer=original.as_ptr()as usize;let key=ledger.try_push(original).ok().unwrap();let key=ledger.retained_read_key(key).unwrap();let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(Issuer);let advances=match prefix{0=>0,1=>1,_=>10000};let mut advanced=0;
  while advanced<advances{let d=ledger.retained_read_demands(key,4096).unwrap();let turn=paid(&mut source,grant(d),|e,r,recover|if recover{ledger.recover_advance_retained_read_into(key,&factory,e,r)}else{ledger.advance_retained_read_into(key,&factory,e,r)});if turn.progress!=RetainedCloneProgress::default(){assert!(turn.work>0)}advanced+=1;if turn.complete{break}}
  assert!(prefix<2||advanced<advances,"original read birth did not complete");
  let mut projection=if prefix==2{let mut admission=RetainedOwnedProjectionAdmission::<String>::default();let d=ledger.retain_read_demand(key,&admission).unwrap();let turn=paid(&mut source,grant(d),|e,r,_|{let mut out=None;drop(ledger.retain_read_into(key,&mut admission,e,OriginalEffectReply::borrow(&mut out)?)?);Ok(r.complete(out.ok_or_else(||ValueError::invariant("retain suspended"))?.map_err(Into::into)))});assert!(turn.work>0);Some(admission)}else{None};
  let mut close=ControlledRetirement::new(ledger).ok().unwrap();
  for turn in 0..10000{if turn==5{if let Some(read)=projection.as_mut(){while !read.terminal_is_empty(){let d=read.close_demand(4096).unwrap();paid(&mut source,grant(d),|e,r,recover|if recover{read.recover_close_into(4096,e,r)}else{read.close_into(4096,e,r)});}}projection=None;}if close.terminal_is_empty(){break}let d=close.next_demand(4096).unwrap();paid_bounded(&mut source,grant(d),RETIREMENT_WORK,|e,r,recover|if recover{close.recover_step_into(4096,e,r)}else{close.step_into(4096,e,r)});if projection.is_some(){assert_eq!(ORIGINAL.load(std::sync::atomic::Ordering::Relaxed),0);}assert!(turn<9999);}
  assert!(close.terminal_is_empty());assert_eq!(ORIGINAL.load(std::sync::atomic::Ordering::Relaxed),if prefix==0{0}else{pointer});}}

}
