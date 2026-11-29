use super::*;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use crate::presence_test_retirement::{turn,with_effect};
use semio_framework_value_clone_source_testing::drive::drive;
/// 🎟️ Funds one selected close turn with exactly the quoted currencies.
fn funded(demand:semio_framework_value::RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
/// 🧵️ Steps one returned-read witness under a real original Source turn funded for its own selected work.
fn step(cursor:&mut SnapshotReadReturnRetirement,grant:RetainedCloneGrant)->RetainedCloneStep{let units=cursor.next_computational_work(0).unwrap();turn(grant,units,|effect|cursor.step(effect)).result.unwrap()}
/// 🧵️ Closes one registry alias under a real original Source turn funded for its own selected work.
fn close_alias(slot:&mut Option<crate::SnapshotReadRegistryAliasRetirement>,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{let units=crate::snapshot_registry_alias_work_demand(slot).unwrap();close_alias_funded(slot,grant,units)}
/// 🧵️ Closes one registry alias under a real original Source turn with the caller's own work allowance.
fn close_alias_funded(slot:&mut Option<crate::SnapshotReadRegistryAliasRetirement>,grant:RetainedCloneGrant,units:u64)->semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{drive(grant,units,|effect|crate::snapshot_registry_alias_close_step(slot,effect))}
/// 🪜️ Close steps of one last registry custody: its frame, every slot and generation page, and the terminal handoff.
const REGISTRY_CLOSE_STEPS: usize = 4 + crate::SNAPSHOT_READ_LEASE_CAPACITY / crate::SNAPSHOT_READ_SLOT_PAGE + crate::SNAPSHOT_READ_LEASE_CAPACITY / crate::SNAPSHOT_READ_GENERATION_PAGE;
#[test]
fn original_erased_read_return_retains_source_on_every_refusal_and_returns_the_same_registry(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["erasedReturn"];let g=&law["grant"];let grant=RetainedCloneGrant{maximum_items:g["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:g["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:g["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:g["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:g["maximumDepth"].as_u64().unwrap()as usize};
 let registry=crate::SnapshotReadRegistryHandle::new();let identity=registry.identity();let source=Arc::new(law["source"].as_str().unwrap().to_owned());let pointer=Arc::as_ptr(&source);let lease=registry.try_issue(source.clone()).unwrap_or_else(|_|panic!("original erased read admission"));let index=lease.index;let generation=lease.generation;let mut read=super::super::ErasedSnapshotRead::new(source.clone(),lease);drop(source);
 for axis in law["refusals"].as_array().unwrap(){let denied=match axis.as_str().unwrap(){"items"=>RetainedCloneGrant{maximum_items:0,..grant},"copy"=>RetainedCloneGrant{maximum_copy_bytes:0,..grant},"depth"=>RetainedCloneGrant{maximum_depth:0,..grant},"busy"=>grant,_=>unreachable!()};let locked=(axis=="busy").then(||registry.state.try_lock().unwrap());let(result,heap)=with_effect(denied,1<<20,&mut None,|effect|observe(||read.try_return_to_registry_witness(effect)));let(error,same)=result.err().expect("original erased source must survive refusal");assert!(matches!(error.kind,ValueRefusalKind::WorkLimit|ValueRefusalKind::DepthLimit|ValueRefusalKind::OwnershipLimit));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(same.get::<String>().unwrap()as*const _,pointer);assert_eq!(same.lease.as_ref().unwrap().registry.identity(),identity);assert_eq!((same.lease.as_ref().unwrap().index,same.lease.as_ref().unwrap().generation),(index,generation));read=same;drop(locked);}
 let(result,heap)=with_effect(grant,1<<20,&mut None,|effect|observe(||read.try_return_to_registry_witness(effect)));let(witness,progress)=result.ok().unwrap();assert!(progress.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(law["expectedRequestedBytes"].as_u64().unwrap()as usize,law["expectedReleasedBytes"].as_u64().unwrap()as usize));assert_eq!(witness.registry.identity(),identity);assert_eq!((witness.index,witness.generation),(index,generation));assert!(!witness.terminal_is_empty());
 let mut original=None;for _ in 0..super::super::SNAPSHOT_READ_LEASE_CAPACITY{if let Some(owner)=with_effect(grant,1<<20,&mut None,|effect|registry.try_admit_one_returned::<String,_>(effect,|owner,_|semio_framework_value::RetainedWorkOutcome{result:Ok(owner.take().map(|owner|(owner,RetainedCloneProgress{copied_items:1,..Default::default()}))),work:1})).result.unwrap().0{original=Some(owner);break;}}let original=original.unwrap();assert_eq!(Arc::as_ptr(&original),pointer);assert_eq!(original.as_str(),law["source"].as_str().unwrap());assert!(witness.terminal_is_empty());drop(original);let mut retirement=SnapshotReadReturnRetirement::new(witness);for _ in 0..REGISTRY_CLOSE_STEPS{if retirement.terminal_is_empty(){break;}let demand=retirement.demands().unwrap();step(&mut retirement,funded(demand));}assert!(retirement.terminal_is_empty());
}
#[test]
fn original_returned_read_registry_alias_has_exact_physical_custody(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let source=Arc::new(17u32);
  let((witness,mut other,backing),allocation)=observe(||{
   let registry=crate::SnapshotReadRegistryHandle::new();
   let backing=registry.state.try_lock().unwrap().slots.backing_identity();
   let lease=registry.try_issue(source.clone()).unwrap_or_else(|_|panic!("real source admission"));
   let read=super::super::SnapshotRead::new(source.clone(),lease);
   let witness=read.return_to_registry_witness().expect("real source returned once");
   assert!(witness.terminal_is_empty());
   let other=(row["otherAliases"].as_u64().unwrap()!=0).then_some(registry);
   (witness,other,backing)
  });
  assert!(!allocation.overflowed);assert_eq!(allocation.released_bytes,0);let original_bytes=allocation.requested_bytes;
  let(mut cursor,allocation)=observe(||SnapshotReadReturnRetirement::new(witness));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));
  let demand=cursor.demands().unwrap();assert_eq!(demand.release_bytes,snapshot_registry_frame_bytes().unwrap());
  if row["dropOtherBeforeRelease"].as_bool().unwrap(){let(_,allocation)=observe(||drop(other.take()));assert_eq!(allocation.released_bytes,0);}
  for grant in [RetainedCloneGrant::default(),RetainedCloneGrant{maximum_items:1,maximum_release_bytes:demand.release_bytes-1,maximum_depth:1,..Default::default()}]{
   let progress=step(&mut cursor,grant).progress();assert_eq!(progress,RetainedCloneProgress::default());assert!(cursor.registry.is_some());
  }
  let mut released=0;
  for _ in 0..REGISTRY_CLOSE_STEPS{
   if cursor.terminal_is_empty(){break;}
   let demand=cursor.demands().unwrap();let grant=funded(demand);
   let progress=step(&mut cursor,grant).progress();assert!(progress.fits(grant));assert_eq!(progress.retained_capacity_bytes,0);released+=progress.released_bytes;
   if let Some(owner)=cursor.last_registry.as_ref(){let state=owner.state.try_lock().unwrap();if let Some(identity)=state.slots.backing_identity(){assert_eq!(Some(identity),backing);}}
  }
  assert!(cursor.terminal_is_empty());assert_eq!(released,if row["expectLastCustody"].as_bool().unwrap(){original_bytes}else{0});
  let(_,allocation)=observe(||drop(cursor));assert_eq!(allocation.released_bytes,0);
  if let Some(registry)=other.take(){
   let mut remaining=SnapshotReadReturnRetirement::new(SnapshotReadReturn{registry,index:0,generation:0});
   for _ in 0..REGISTRY_CLOSE_STEPS{if remaining.terminal_is_empty(){break;}let demand=remaining.demands().unwrap();step(&mut remaining,funded(demand));}
   assert!(remaining.terminal_is_empty());
  }
  assert_eq!(*source,17);
 }
}

#[test]
fn original_returned_read_registry_parallel_aliases_credit_exactly_one_frame(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let shares=fixture["parallelShares"].as_u64().unwrap()as usize;assert_eq!(shares,2);
 let source=Arc::new(31u32);
 let((left,right,identity),allocation)=observe(||{
  let registry=crate::SnapshotReadRegistryHandle::new();let identity=registry.identity();
  let read=||{let lease=registry.try_issue(source.clone()).unwrap_or_else(|_|panic!("real parallel read admission"));super::super::SnapshotRead::new(source.clone(),lease).return_to_registry_witness().unwrap()};
  let left=read();let right=read();drop(registry);(left,right,identity)
 });
 assert!(!allocation.overflowed);assert_eq!(allocation.released_bytes,0);let original=allocation.requested_bytes;
 let barrier=std::sync::Barrier::new(shares);
 let drain=|witness|{
  let mut cursor=SnapshotReadReturnRetirement::new(witness);assert_eq!(cursor.registry.as_ref().unwrap().identity(),identity);barrier.wait();let mut released=0;let mut frame=false;
  for _ in 0..REGISTRY_CLOSE_STEPS{
   if cursor.terminal_is_empty(){break;}let demand=cursor.demands().unwrap();let grant=funded(demand);
   let progress=step(&mut cursor,grant).progress();assert!(progress.fits(grant));assert_eq!(progress.retained_capacity_bytes,0);released+=progress.released_bytes;frame|=cursor.last_registry.is_some();
  }
  assert!(cursor.terminal_is_empty());let(_,allocation)=observe(||drop(cursor));assert_eq!(allocation.released_bytes,0);(released,frame)
 };
 let results=std::thread::scope(|scope|{let left=scope.spawn(||drain(left));let right=scope.spawn(||drain(right));[left.join().unwrap(),right.join().unwrap()]});
 assert_eq!(results.iter().map(|row|row.0).sum::<usize>(),original);assert_eq!(results.iter().filter(|row|row.1).count(),1);assert_eq!(*source,31);
}

#[test]
fn original_read_return_refusals_preserve_payload_and_lease(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🔌️plugin/♻️lifecycle/🏪️stores/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let source=Arc::new(41u32);let registry=crate::SnapshotReadRegistryHandle::new();let identity=registry.identity();let lease=registry.try_issue(source.clone()).unwrap_or_else(|_|panic!("actual original read slot"));let index=lease.index;let generation=lease.generation;let mut read=super::super::SnapshotRead::new(source.clone(),lease);
 for refusal in fixture["readReturn"]["refusals"].as_array().unwrap(){
  let refusal=refusal.as_str().unwrap();let mut saved_owner=None;let mut busy=None;
  match refusal{
   "busy"=>busy=Some(registry.state.try_lock().unwrap()),
   "stale"=>registry.lease_generations[index as usize].store(generation+1,std::sync::atomic::Ordering::Release),
   "already-returned"=>registry.lease_generations[index as usize].store(generation|(1u64<<63),std::sync::atomic::Ordering::Release),
   "changed-owner"=>{let mut state=registry.state.try_lock().unwrap();let slot=unsafe{state.slots[index as usize].assume_init_mut()};saved_owner=Some(std::mem::replace(&mut slot.owner,Arc::new(42u32)));},
   _=>panic!("unknown neutral read refusal"),
  }
  let(result,heap)=observe(||read.try_return_to_registry_witness());read=match result{Err(original)=>original,Ok(_)=>panic!("refused read transferred original custody")};assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(read.get(),source.as_ref());assert_eq!(Arc::as_ptr(read.owner.as_ref().unwrap()),Arc::as_ptr(&source));assert_eq!(read.lease.as_ref().unwrap().generation,generation);assert_eq!(read.lease.as_ref().unwrap().registry.identity(),identity);
  drop(busy);registry.lease_generations[index as usize].store(generation,std::sync::atomic::Ordering::Release);if let Some(original)=saved_owner{let mut state=registry.state.try_lock().unwrap();let slot=unsafe{state.slots[index as usize].assume_init_mut()};slot.owner=original;}
 }
 let(result,heap)=observe(||read.try_return_to_registry_witness());let witness=match result{Ok(witness)=>witness,Err(_)=>panic!("valid original return was refused")};assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(witness.registry.identity(),identity);assert!(!witness.terminal_is_empty());assert_eq!(registry.returned.load(std::sync::atomic::Ordering::Acquire),1);let guard=registry.try_take(index,generation).unwrap();drop(guard);assert!(witness.terminal_is_empty());drop(registry);
 let mut cursor=SnapshotReadReturnRetirement::new(witness);for _ in 0..REGISTRY_CLOSE_STEPS{if cursor.terminal_is_empty(){break;}let demand=cursor.demands().unwrap();let grant=funded(demand);let progress=step(&mut cursor,grant).progress();assert_eq!(progress.retained_capacity_bytes,0);}assert!(cursor.terminal_is_empty());let(_,heap)=observe(||drop(cursor));assert_eq!(heap.released_bytes,0);assert_eq!(*source,41);
}

#[test]
fn original_registry_alias_close_requires_funded_atomic_last_custody(){
 use crate::SnapshotReadRegistryAliasRetirement as Alias;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔒️registry/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut others=Vec::with_capacity(row["otherAliases"].as_u64().unwrap()as usize);
  let(registry,birth)=observe(crate::SnapshotReadRegistryHandle::new);assert!(!birth.overflowed);assert_eq!(birth.released_bytes,0);let identity=registry.identity();
  for _ in 0..row["otherAliases"].as_u64().unwrap(){others.push(Some(Alias::new(registry.clone())));}let mut original=Some(Alias::new(registry));
  let demand=crate::snapshot_registry_alias_demands(&original).unwrap();assert_eq!(demand.release_bytes,snapshot_registry_frame_bytes().unwrap(),"{} must fund its possible actual last header before atomic transfer",row["id"]);
  for grant in [RetainedCloneGrant::default(),RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..funded(demand)}]{
   let step=close_alias(&mut original,grant).result.unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(original.as_ref().unwrap().identity(),identity);
  }
  let close=|slot:&mut Option<Alias>|{let(mut released,mut winners)=(0,0);for _ in 0..fixture["maximumSteps"].as_u64().unwrap(){if slot.is_none(){break;}let frame=slot.as_ref().unwrap().frame_byte_demand().unwrap();let demand=crate::snapshot_registry_alias_demands(slot).unwrap();let grant=funded(demand);let progress=close_alias(slot,grant).result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,0);assert!(progress.fits(grant));winners+=usize::from(frame!=0&&progress.released_bytes==frame);released+=progress.released_bytes;}assert!(slot.is_none());(released,winners)};
  let(mut released,mut winners)=(0,0);if row["closeOthersFirst"].as_bool().unwrap(){for other in &mut others{let result=close(other);released+=result.0;winners+=result.1;}}
  let result=close(&mut original);released+=result.0;winners+=result.1;for other in &mut others{let result=close(other);released+=result.0;winners+=result.1;}
  assert_eq!((released,winners),(birth.requested_bytes,1));
 }
}

#[test]
fn original_registry_parallel_aliases_match_independent_arc_custody(){
 use crate::{SnapshotReadRegistryAliasRetirement as Alias,SnapshotReadRegistryHandle as Handle};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔒️registry/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let shares=fixture["parallelShares"].as_u64().unwrap()as usize;assert_eq!(shares,2);let maximum=fixture["maximumSteps"].as_u64().unwrap();
 let((left,right),birth)=observe(||{let registry=Handle::new();let right=Alias::new(registry.clone());(Alias::new(registry),right)});assert!(!birth.overflowed);assert_eq!(birth.released_bytes,0);
 let barrier=std::sync::Barrier::new(shares);let drain=|owner:Alias|{let mut slot=Some(owner);barrier.wait();let(mut released,mut winners)=(0,0);for _ in 0..maximum{let Some(owner)=slot.as_ref()else{break;};let frame=owner.frame_byte_demand().unwrap();let demand=crate::snapshot_registry_alias_demands(&slot).unwrap();let grant=funded(demand);let progress=close_alias(&mut slot,grant).result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,0);assert!(progress.fits(grant));released+=progress.released_bytes;winners+=usize::from(frame!=0&&progress.released_bytes==frame);}assert!(slot.is_none());let(_,heap)=observe(||drop(slot));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));(released,winners)};
 let actual=std::thread::scope(|scope|{let left=scope.spawn(||drain(left));let right=scope.spawn(||drain(right));[left.join().unwrap(),right.join().unwrap()]});let actual=(actual.iter().map(|row|row.0).sum::<usize>(),actual.iter().map(|row|row.1).sum::<usize>());assert_eq!(actual,(birth.requested_bytes,1));
 let((left,right),oracle_birth)=observe(||{let registry=Arc::new(super::super::SnapshotReadLeaseRegistry::new());let right=registry.clone();(registry,right)});assert!(!oracle_birth.overflowed);assert_eq!(oracle_birth.released_bytes,0);assert_eq!(oracle_birth.requested_bytes,birth.requested_bytes);
 let barrier=std::sync::Barrier::new(shares);let oracle=|alias:Arc<super::super::SnapshotReadLeaseRegistry>|{barrier.wait();let(last,header)=observe(||Arc::into_inner(alias));assert_eq!(header.requested_bytes,0);let Some(registry)=last else{assert_eq!(header.released_bytes,0);return(0,0);};assert_eq!(header.released_bytes,snapshot_registry_frame_bytes().unwrap());let mut registry=registry;let mut pages=0;loop{let demand=registry.owned_backing_demands().unwrap();if demand.release_bytes==0{break;}let grant=funded(demand);let progress=turn(grant,registry.owned_backing_work_demand().unwrap(),|effect|registry.close_owned_backing_step(effect)).result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,0);assert!(progress.fits(grant));pages+=progress.released_bytes;}let(_,terminal)=observe(||drop(registry));assert_eq!((terminal.requested_bytes,terminal.released_bytes),(0,0));(header.released_bytes+pages,1)};
 let expected=std::thread::scope(|scope|{let left=scope.spawn(||oracle(left));let right=scope.spawn(||oracle(right));[left.join().unwrap(),right.join().unwrap()]});let expected=(expected.iter().map(|row|row.0).sum::<usize>(),expected.iter().map(|row|row.1).sum::<usize>());assert_eq!(actual,expected);
}
#[test]
fn original_registry_last_custody_preserves_unretired_slot_on_refusal(){
 use crate::{SnapshotReadRegistryAliasRetirement as Alias,SnapshotReadRegistryHandle as Handle};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔒️registry/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let source=Arc::new(fixture["occupiedSlotValue"].as_u64().unwrap()as u32);let pointer=Arc::as_ptr(&source);
 let(registry,birth)=observe(Handle::new);assert!(!birth.overflowed);assert_eq!(birth.released_bytes,0);let identity=registry.identity();let lease=registry.try_issue(source).unwrap_or_else(|_|panic!("original occupied-slot admission"));let index=lease.index;let generation=lease.generation;drop(lease);let mut slot=Some(Alias::new(registry));
 let demand=crate::snapshot_registry_alias_demands(&slot).unwrap();let grant=funded(demand);let progress=close_alias(&mut slot,grant).result.unwrap().progress();assert!(progress.fits(grant));assert_eq!((progress.retained_capacity_bytes,progress.released_bytes),(0,demand.release_bytes));let mut released=progress.released_bytes;let registry=slot.as_ref().unwrap();assert_eq!(registry.identity(),identity);assert_eq!(registry.frame_byte_demand().unwrap(),0);assert!(registry.contains(index,generation));
 let demand=crate::snapshot_registry_alias_demands(&slot).unwrap();let grant=funded(demand);assert!(crate::snapshot_registry_alias_work_demand(&slot).is_err());let refused=close_alias_funded(&mut slot,grant,1).result;assert_eq!(refused.err().expect("an occupied registry slot refuses its last custody").retained_progress(),RetainedCloneProgress::default());let registry=slot.as_ref().unwrap();assert_eq!(registry.identity(),identity);assert!(registry.contains(index,generation));
 let(owner,heap)=observe(||registry.try_take(index,generation).unwrap());let keep=Arc::clone(&owner);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.downcast_ref::<u32>().unwrap()as*const u32,pointer);assert_eq!(*owner.downcast_ref::<u32>().unwrap(),fixture["occupiedSlotValue"].as_u64().unwrap()as u32);let(_,heap)=observe(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 for _ in 0..fixture["maximumSteps"].as_u64().unwrap(){if slot.is_none(){break;}let demand=crate::snapshot_registry_alias_demands(&slot).unwrap();let grant=funded(demand);let progress=close_alias(&mut slot,grant).result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,0);assert!(progress.fits(grant));released+=progress.released_bytes;}assert!(slot.is_none());assert_eq!(released,birth.requested_bytes);assert_eq!(*keep.downcast_ref::<u32>().unwrap(),fixture["occupiedSlotValue"].as_u64().unwrap()as u32);assert_eq!(keep.downcast_ref::<u32>().unwrap()as*const u32,pointer);assert_eq!(Arc::strong_count(&keep),1);drop(keep);
}
#[test]
fn original_registry_last_custody_with_an_aliased_root_frees_its_slot_at_lease_drop_and_keeps_the_root(){
 use crate::{SnapshotReadRegistryAliasRetirement as Alias,SnapshotReadRegistryHandle as Handle};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🔒️registry/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let value=fixture["occupiedSlotValue"].as_u64().unwrap()as u32;let source=Arc::new(value);
 let(registry,birth)=observe(Handle::new);assert!(!birth.overflowed);assert_eq!(birth.released_bytes,0);let identity=registry.identity();let lease=registry.try_issue(source.clone()).unwrap_or_else(|_|panic!("original aliased admission"));let index=lease.index;let generation=lease.generation;assert!(registry.contains(index,generation));assert_eq!(Arc::strong_count(&source),2);drop(lease);assert!(!registry.contains(index,generation));assert_eq!(Arc::strong_count(&source),1);let mut slot=Some(Alias::new(registry));let mut released=0;
 for _ in 0..fixture["maximumSteps"].as_u64().unwrap(){if slot.is_none(){break;}let demand=crate::snapshot_registry_alias_demands(&slot).unwrap();let grant=funded(demand);let progress=close_alias(&mut slot,grant).result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,0);assert!(progress.fits(grant));if let Some(registry)=slot.as_ref(){assert_eq!(registry.identity(),identity)}released+=progress.released_bytes;}assert!(slot.is_none());assert_eq!(released,birth.requested_bytes);assert_eq!(*source,value);assert_eq!(Arc::strong_count(&source),1);
}
