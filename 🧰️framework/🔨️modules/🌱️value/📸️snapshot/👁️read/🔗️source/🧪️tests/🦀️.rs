//! 🧪️ Captured opaque snapshots retain original registry and typed issuer through every source prefix.
use super::*;
use semio_framework_value::{FactoryProducerReply,FactoryProducerReplyComplete};
use semio_framework_value::retained_clone::{RetainedCloneClose,RetainedCloneSource,RetainedOwnedProjection,RetainedOwnedProjectionAdmission};
use semio_framework_value_clone_source_testing::{admit_projected_with,FixtureRecoveryStep,drive::{drive,drive_reply,with_bank}};
use semio_framework_value_factory::OwnedValueRetirementFactory;
struct OpaqueSnapshot{bytes:Vec<u8>}
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct OpaqueSnapshotIssuer;
impl ArtifactOwnedValueRetirementFactory<OpaqueSnapshot> for OpaqueSnapshotIssuer{fn retire_owned_work_demand(&self,_:&OpaqueSnapshot)->Result<u64,crate::ValueError>{Ok(1)}
 fn retire_owned_demands(&self,value:&OpaqueSnapshot)->Result<RetirementDemand,crate::ValueError>{ArtifactOwnedValueRetirementFactory::retire_owned_demands(&OwnedValueRetirementFactory::<Vec<u8>>::default(),&value.bytes)}
 fn retirement_birth_bytes(&self,value:&OpaqueSnapshot)->usize{ArtifactOwnedValueRetirementFactory::retirement_birth_bytes(&OwnedValueRetirementFactory::<Vec<u8>>::default(),&value.bytes)}
 fn retire_owned<'reply>(&self,value:&mut Option<OpaqueSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,crate::OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,crate::OriginalRetirementFailure>{let mut bytes=value.take().map(|value|value.bytes);let done=ArtifactOwnedValueRetirementFactory::retire_owned(&OwnedValueRetirementFactory::<Vec<u8>>::default(),&mut bytes,effect,reply);*value=bytes.map(|bytes|OpaqueSnapshot{bytes});done}
 fn recover_retire_owned<'reply>(&self,value:&mut Option<OpaqueSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,crate::OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,crate::OriginalRetirementFailure>{let mut bytes=value.take().map(|value|value.bytes);let done=ArtifactOwnedValueRetirementFactory::recover_retire_owned(&OwnedValueRetirementFactory::<Vec<u8>>::default(),&mut bytes,effect,reply);*value=bytes.map(|bytes|OpaqueSnapshot{bytes});done}
}
type Captured=CapturedSnapshotSource<OpaqueSnapshot>;
type Source=RetainedCloneSource<OpaqueSnapshot,Captured>;
type Issuer=Arc<dyn ArtifactOwnedValueRetirementFactory<OpaqueSnapshot>>;
const BODY:usize=4096;
const RECOVERY:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:256};
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn receipt_of(answer:&Result<RetainedCloneStep,crate::ValueError>)->RetainedCloneProgress{answer.as_ref().map_or_else(crate::ValueError::retained_progress,|step|step.progress())}
/// 🎟️ Captures the exact read inside one real original Source turn funded for the capture's own work.
fn admit(read:&mut Option<SnapshotRead<OpaqueSnapshot>>,issuer:&Issuer,g:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Captured,RetainedCloneProgress)>>{
 let units=Captured::constructor_work_demand(read);
 drive_reply(g,units,|answer|answer.as_ref().map_or_else(crate::ValueError::retained_progress,|admitted:&Option<(Captured,RetainedCloneProgress)>|admitted.as_ref().map_or(Default::default(),|(_,progress)|*progress)),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(Captured::admit(read,issuer,effect).result))})
}
/// 📌️ Retains the captured source's immutable field as an owning projection through its two original admission turns.
fn retain(source:&Source)->RetainedOwnedProjection<OpaqueSnapshot>{
 let mut admission=RetainedOwnedProjectionAdmission::<OpaqueSnapshot>::default();
 let g=grant(admission.demand(source.borrow()).unwrap());let units=admission.work_demand(source.borrow()).unwrap();
 let admitted=drive_reply(g,units,receipt_of,|effect,reply,recover|{assert!(!recover);admission.admit(source.borrow(),effect,reply)}).result.unwrap();
 assert!(matches!(admitted,RetainedCloneStep::Complete(_))&&admitted.progress().fits(g));
 let mut taken=None;let g=grant(admission.take_demand().unwrap());let units=admission.take_work_demand().unwrap();
 let published=drive_reply(g,units,receipt_of,|effect,reply,recover|{assert!(!recover);admission.take(&mut taken,effect,reply)}).result.unwrap();
 assert!(matches!(published,RetainedCloneStep::Complete(_))&&published.progress().fits(g));assert!(admission.terminal_is_empty());
 taken.expect("the admitted projection is published into its caller slot")
}
/// 🔻️ Admits the captured authority as a Source with every phase funded by exactly its own quote, first refusing each phase before publication one below each of its axes (a refusal once the original is published cannot hand it back, by design) (an axis the phase does not demand is refused on items) and recovering the authority every time.
fn quoted_source(authority:Captured)->Source{
 let mut authority=Some(authority);
 for target in 0..64usize{for axis in 0..5{
  let phases=std::cell::Cell::new(0usize);
  let applied=std::cell::Cell::new(false);let pick=|d:RetirementDemand,phase:&str|{let n=phases.get();phases.set(n+1);let mut g=grant(d);if n==target&&phase!="ready"{applied.set(true);match axis{1 if d.copy_bytes>0=>g.maximum_copy_bytes-=1,2 if d.capacity_bytes>0=>g.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>g.maximum_release_bytes-=1,4 if d.depth>0=>g.maximum_depth-=1,_=>g.maximum_items=0}}g};
  let admitted=with_bank(|bank|{let outcome=admit_projected_with::<OpaqueSnapshot,Captured,()>(bank,authority.take().unwrap(),(),pick,&mut |_,g,p|assert!(p.fits(g),"a phase receipt {p:?} exceeds its quoted grant {g:?}"));match outcome.result{Ok((value,_))=>Ok(value),Err(mut recovery)=>{assert_ne!(recovery.error().kind,ValueRefusalKind::InvariantViolated);for _ in 0..RECOVERY.maximum_items{match recovery.resume(RECOVERY){FixtureRecoveryStep::Complete=>break,FixtureRecoveryStep::Fault=>panic!("captured source admission handback refused after {:?}: {:?}",recovery.error(),recovery.cleanup_error()),_=>{}}}let mut output=None;assert_eq!(recovery.finish_into(&mut output,RECOVERY),FixtureRecoveryStep::Complete);drop(recovery);let(_,owner,())=output.expect("a refused captured source admission hands its authority back");Err(owner)}}});
  match admitted{Ok(value)=>{assert!(!applied.get(),"a phase funded one below its quote admitted the source");return value}Err(owner)=>authority=Some(owner)}
 }}
 panic!("captured source admission exceeded its phase bound")
}
fn close_projection(value:&mut RetainedOwnedProjection<OpaqueSnapshot>){for _ in 0..10000{if value.terminal_is_empty(){return;}let g=grant(value.close_demand(BODY).unwrap());let units=value.close_work_demand(BODY).unwrap();let step=drive(g,units,|effect|value.close_step(BODY,effect)).result.unwrap();assert!(step.progress().fits(g));}panic!("captured snapshot projection did not close");}
/// ♻️ Runs one close turn of the selected owner inside a real original Source turn: the admitted source, or the staged authority through its funded close.
fn close_turn(source:&mut Option<Source>,close:&mut RetainedCloneClose,authority:&mut Option<Captured>,g:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,crate::OriginalRetirementFailure>{
 if let Some(value)=source.as_mut(){let units=value.next_close_work_demand(BODY).unwrap();return drive(g,units,|effect|value.close_step(BODY,effect))}
 let units=close.next_owner_work::<Captured>(authority.is_some(),&None,BODY).unwrap();
 drive(g,units,|effect|{let begun=close.begin_granted(authority,effect);match begun.result{Ok(Some(step))=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(step),work:begun.work}),Ok(None)=>close.step_granted(BODY,effect),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:begun.work})}})
}
#[test]
fn captured_snapshot_source_uses_original_registry_and_installed_opaque_issuer(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let issuer:Issuer=Arc::new(OpaqueSnapshotIssuer);
 for law in corpus["cases"].as_array().unwrap(){for cancel_at in 0..3{
  let mut registry=Some(super::super::SnapshotReadRegistryHandle::new());let bytes=law["bytes"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let root=Arc::new(OpaqueSnapshot{bytes});let pointer=Arc::as_ptr(&root);let original=registry.as_ref().unwrap().try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("captured original issue"));let(index,generation)=(original.index,original.generation);let mut read=Some(SnapshotRead::new(root,original));
  let demand=Captured::constructor_demand();let g=grant(demand);
  assert_eq!(Captured::constructor_work_demand(&read),corpus["captureWork"]["success"].as_u64().unwrap());
  for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if demand.release_bytes>0=>denied.maximum_release_bytes-=1,4 if demand.depth>0=>denied.maximum_depth-=1,_=>continue};let turn=admit(&mut read,&issuer,denied);assert_eq!(turn.work,u128::from(corpus["captureWork"]["denied"].as_u64().unwrap()));assert!(turn.result.unwrap().is_none());assert_eq!(read.as_ref().unwrap().get()as*const _,pointer);assert!(registry.as_ref().unwrap().contains(index,generation));}
  let mut authority=if cancel_at==0{None}else{let turn=admit(&mut read,&issuer,g);assert_eq!(turn.work,u128::from(corpus["captureWork"]["success"].as_u64().unwrap()));let(value,p)=turn.result.unwrap().unwrap();assert!(p.fits(g));assert_eq!(value.get()as*const _,pointer);Some(value)};
  let mut source=if cancel_at==2{let value:Source=quoted_source(authority.take().unwrap());assert_eq!(value.borrow().get()as*const _,pointer);Some(value)}else{None};
  let mut projection=if source.is_some()&&law["projectionHeld"]==true{let value=retain(source.as_ref().unwrap());assert_eq!(serde_json::to_value(&value.borrow().unwrap().get().bytes).unwrap(),law["expected"]);Some(value)}else{None};
  if cancel_at==0{let(value,_)=admit(&mut read,&issuer,g).result.unwrap().unwrap();authority=Some(value);}assert!(read.is_none());if law["registryHeld"]==false{drop(registry.take());}
  let mut close=RetainedCloneClose::default();let mut completed=false;
  for turn in 0..corpus["maximumTurns"].as_u64().unwrap(){if turn==3{if let Some(value)=projection.as_mut(){close_projection(value);}projection=None;}
   let d=if let Some(value)=source.as_ref(){value.next_close_demand(BODY).unwrap()}else{close.next_owner_demands::<Captured>(authority.is_some(),&None,BODY).unwrap()};let g=grant(d);let base=g;if source.is_none(){let selected=close.next_depth_demand().unwrap();assert!(selected<=d.depth,"quote laws breached: the quoted close depth {} is below the selected ticket depth {selected}",d.depth);}
   for axis in 0..5{let mut denied=base;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>denied.maximum_release_bytes-=1,4 if d.depth>0=>denied.maximum_depth-=1,_=>continue};match close_turn(&mut source,&mut close,&mut authority,denied).result{Ok(step)=>assert_eq!(step.progress(),RetainedCloneProgress::default()),Err(error)=>assert_eq!(error.retained_progress(),RetainedCloneProgress::default())};}
   let step=close_turn(&mut source,&mut close,&mut authority,g).result.unwrap();assert!(step.progress().fits(g));
   if source.as_ref().is_some_and(|value|value.terminal_is_empty()){source=None;}if source.is_none()&&authority.is_none()&&close.is_empty()&&projection.is_none(){completed=true;break;}
  }assert!(completed&&projection.is_none());
  if let Some(registry)=registry.take(){assert!(registry.contains(index,generation));let mut active:Option<Box<dyn ErasedSnapshotRetirement>>=None;for _ in 0..10000{if registry.terminal_is_empty()&&active.is_none(){break;}let(d,units)=if let Some(owner)=active.as_ref(){(super::super::artifact_retirement_box_demands(owner,BODY).unwrap(),if owner.terminal_is_empty(){1}else{owner.next_computational_work(BODY).unwrap()})}else{(registry.returned_admission_demands::<OpaqueSnapshot>(|_|semio_framework_value::factory::ArcRootRetirement::<OpaqueSnapshot>::admission_demand()).unwrap(),1)};let g=grant(d);if let Some(owner)=active.as_ref(){let selected=super::super::artifact_retirement_box_depth(owner).unwrap();assert!(selected<=d.depth,"quote laws breached: the quoted box depth {} is below the selected box depth {selected}",d.depth);}let step=drive(g,units,|effect|super::super::advance_returned_snapshot_read(&registry,&mut active,&issuer,effect)).result.unwrap();assert!(step.progress().fits(g));}assert!(registry.terminal_is_empty());crate::presence_test_retirement::finish_registry(registry);}
 }}let mut factory=FactoryAuthority::new(issuer);for _ in 0..10000{if factory.terminal_is_empty(){break;}let g=grant(factory.demands(BODY).unwrap());let units=factory.next_computational_work(BODY).unwrap();let step=drive(g,units,|effect|factory.step(BODY,effect)).result.unwrap();assert!(step.progress().fits(g));}assert!(factory.terminal_is_empty());
}
