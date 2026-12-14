use super::*;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation};
/// 🧵️ Runs one effect-shaped close under a real original Source turn and answers its recorded reply with the work it performed.
fn turn(grant:RetainedCloneGrant,units:u64,mut step:impl FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome)->semio_framework_value::RetainedWorkOutcome{
    semio_framework_value_clone_source_testing::drive::drive_reply(grant,units,|result|result.as_ref().map_or_else(semio_framework_value::ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(step(effect).result))})
}
/// 🧾️ Records a caller-receipt law breach so the rest of the registry law still runs before the test reports every breach at once.
macro_rules! deferred{($breaches:expr,$left:expr,$right:expr,$what:expr)=>{{let(left,right)=($left,$right);if left!=right{$breaches.push(format!("{}: {:?} != {:?}",$what,left,right));}}}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096}}
const RECEIVING_FLOOR:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096};
/// 🚪️ The job layer's receiving scope needs a turn at least as wide as its own floor; the owner under test keeps its own, possibly refusing, grant.
fn turn_grant(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:g.maximum_items.max(RECEIVING_FLOOR.maximum_items),maximum_copy_bytes:g.maximum_copy_bytes.max(RECEIVING_FLOOR.maximum_copy_bytes),maximum_capacity_bytes:g.maximum_capacity_bytes.max(RECEIVING_FLOOR.maximum_capacity_bytes),maximum_release_bytes:g.maximum_release_bytes.max(RECEIVING_FLOOR.maximum_release_bytes),maximum_depth:g.maximum_depth.max(RECEIVING_FLOOR.maximum_depth)}}
/// 🏁️ The job layer may spend whole turns opening its receiving scope; the first funded turn that runs the owner returns its step, and a funded birth turn whose scope never runs is a failure, never an idle result.
fn advance_original(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,owner:&mut SnapshotReadRegistryBirth,g:RetainedCloneGrant)->RetainedCloneStep{
 let funded=g.maximum_items!=0&&g.maximum_depth!=0;
 for _ in 0..if funded{16}else{1}{
  let mut observed=None;
  caller.turn_with_decoder(turn_grant(g),decoder,|cx|{if !funded{return Ok(())}let(mut out,mut stepped)=(None,None);if !cx.with_native_receiving(&mut out,|control,_|{stepped=Some(owner.advance(g,control));Ok(())})?{return Ok(())}let outcome=out.expect("one original receiving scope completed");if outcome.source_refusal.is_some()||outcome.call.is_err(){cx.settle_receiving_scope()?;outcome.into_result()?;}let result=stepped.expect("the receiving body ran");cx.consume_fuel(u64::try_from(owner.last_turn_work()).unwrap());let p=result.as_ref().map(|step|step.progress()).unwrap_or_else(|error:&ValueError|error.retained_progress());let issued=cx.receiving_issued_grant().unwrap();cx.consume_receiving_retained(issued,p)?;observed=Some(result?);Ok(())}).unwrap();
  if let Some(step)=observed{return step}
 }
 assert!(!funded,"the original receiving scope never ran for a funded birth turn");
 RetainedCloneStep::Progress(Default::default())
}
/// ♻️ One close turn inside the caller's original retirement scope; a close turn whose scope never runs is a failure, never an idle result.
fn close_original(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,owner:&mut SnapshotReadRegistryBirth,g:RetainedCloneGrant)->RetainedCloneStep{
 for _ in 0..16{
  let mut observed=None;
  caller.turn_with_decoder(turn_grant(g),decoder,|cx|cx.with_original_retirement(|cx|{let Some((result,performed))=cx.with_original_source_effect(g,|cx,effect|cx.with_native_retirement(|control|Ok::<_,ValueError>(owner.close_step(control.ledger_identity(),effect))))? else{return Ok(())};let result=result?;let p=result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());cx.consume_fuel(u64::try_from(performed).unwrap());cx.consume_retained(p)?;observed=Some(result?);Ok(())})).unwrap();
  if let Some(step)=observed{return step}
 }
 panic!("the original retirement scope never ran a close turn")
}
/// 🧹️ Retires the decoder through the caller's own turns and then the caller itself.
fn retire_caller(mut caller:OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){while !decoder.terminal_is_empty(){caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(stock());}
/// 🧾️ Closes a birth owner through the caller's retirement scope until it is terminal.
fn close_owner(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,owner:&mut SnapshotReadRegistryBirth){caller.cancel().cancel_now();owner.begin_close();for _ in 0..100{if owner.terminal_is_empty(){break}let g=grant(owner.close_demands().unwrap());close_original(caller,decoder,owner,g);}assert!(owner.terminal_is_empty());}

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
#[test]
fn registry_birth_requires_original_work_before_any_physical_effect(){
 let law:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../../../../../../🔨️modules/🌱️value/📸️snapshot/👁️read/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()["registryBirth"].clone();let mut caller=OriginalJobFixtureCaller::admit(OperationId(582),Generation(28),stock(),||Some(1),u64::MAX,1<<24);let mut decoder=caller.receipted_decoder(stock());let mut owner=SnapshotReadRegistryBirth::new();let g=grant(owner.demands().unwrap());let mut burned=0u64;
 let result=caller.turn_with_decoder(turn_grant(g),&mut decoder,|cx|cx.with_original_work_loan(64,u64::MAX,|cx|{let(mut out,mut stepped)=(None,None);if !cx.with_native_receiving(&mut out,|control,_|{while control.prepare_work(1)?{control.commit_work(1)?;burned+=1}stepped=Some(observe(||owner.advance(g,control)));Ok(())})?{return Ok(None)}let outcome=out.expect("one original receiving scope completed");if outcome.source_refusal.is_some()||outcome.call.is_err(){cx.settle_receiving_scope()?;outcome.into_result()?;}let(result,heap)=stepped.expect("the receiving body ran");assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));cx.consume_fuel(burned);let step=result?;let issued=cx.receiving_issued_grant().unwrap();cx.consume_receiving_retained(issued,step.progress())?;Ok(Some(step))}));
 let step=result.unwrap().expect("the owner must be reached with its original work exhausted");assert!(burned>0);assert_eq!(step.progress(),Default::default());assert_eq!(owner.last_turn_work(),0);assert!(owner.registry.is_none());
 advance_original(&mut caller,&mut decoder,&mut owner,g);assert_eq!(owner.last_turn_work(),u128::from(law["maximumBirthWork"].as_u64().unwrap()));close_owner(&mut caller,&mut decoder,&mut owner);retire_caller(caller,&mut decoder);
}
#[test]
fn job_layer_refuses_a_zero_work_loan_before_any_physical_effect(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(583),Generation(29),stock(),||Some(1),u64::MAX,1<<24);let mut decoder=OriginalJobDecodeOwner::empty();let mut owner=SnapshotReadRegistryBirth::new();let g=grant(owner.demands().unwrap());
 let(result,heap)=observe(||caller.turn_with_decoder(turn_grant(g),&mut decoder,|cx|cx.with_original_work_loan(0,u64::MAX,|cx|{let(mut out,mut stepped)=(None,None);if !cx.with_native_receiving(&mut out,|control,_|{stepped=Some(owner.advance(g,control));Ok(())})?{return Ok(RetainedCloneStep::Progress(Default::default()))}let step=stepped.expect("the receiving body ran")?;let issued=cx.receiving_issued_grant().unwrap();cx.consume_receiving_retained(issued,step.progress())?;Ok(step)})));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(owner.last_turn_work(),0);assert!(owner.registry.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 close_owner(&mut caller,&mut decoder,&mut owner);retire_caller(caller,&mut decoder);
}
#[test]
fn original_registry_birth_keeps_four_kib_quantum_fifo_and_exact_cumulative_custody(){
 let law:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../../../../../../🔨️modules/🌱️value/📸️snapshot/👁️read/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()["registryBirth"].clone();
 let mut breaches:Vec<String>=Vec::new();let mut full_case=0;for cut in law["cancelAt"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap()as usize).chain(std::iter::repeat_n(usize::MAX,law["queue"].as_array().unwrap().len())){
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(581),Generation(27),stock(),||Some(1),u64::MAX,1<<24);let mut decoder=caller.receipted_decoder(stock());let capacity_baseline=caller.cumulative_receipt().retained_capacity_bytes;let mut owner=SnapshotReadRegistryBirth::new();let(mut born,mut released)=(0,0);
  for turn in 0..50{if turn==cut||owner.ready().unwrap(){break;}let d=owner.demands().unwrap();assert!(d.copy_bytes<=4096);let g=grant(d);
   for axis in 0..4{let mut short=g;match axis{0=>short.maximum_items=0,1 if d.copy_bytes!=0=>short.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes!=0=>short.maximum_capacity_bytes=d.capacity_bytes-1,3=>short.maximum_depth=0,_=>continue}let admitted=caller.cumulative_receipt().retained_capacity_bytes;let(step,heap)=observe(||advance_original(&mut caller,&mut decoder,&mut owner,short));assert_eq!(step.progress(),Default::default());deferred!(breaches,caller.cumulative_receipt().retained_capacity_bytes,admitted,"a refused birth turn leaves the caller receipt untouched");deferred!(breaches,(heap.requested_bytes,heap.released_bytes),(0,0),"a refused birth turn allocates nothing");}
   let admitted=caller.cumulative_receipt().retained_capacity_bytes;let(step,heap)=observe(||advance_original(&mut caller,&mut decoder,&mut owner,g));assert!(step.progress().fits(g));deferred!(breaches,(heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes),"a funded birth turn allocates exactly its receipt");deferred!(breaches,caller.cumulative_receipt().retained_capacity_bytes-admitted,heap.requested_bytes,"a funded birth turn posts exactly its heap to the caller receipt");born+=heap.requested_bytes;released+=heap.released_bytes;
  }
  if cut==usize::MAX{assert!(owner.ready().unwrap());let identity=owner.registry.as_ref().unwrap().identity();let(registry,p)=owner.take(grant(Default::default())).unwrap().unwrap();assert!(p.fits(grant(Default::default())));assert_eq!(registry.identity(),identity);
   for row in std::iter::once(&law["queue"][full_case]){let mut oracle:std::collections::VecDeque<usize>=(0..law["capacity"].as_u64().unwrap()as usize).collect();for aliased in[false,true]{let alias=Arc::new(37u64);let root=||if aliased{alias.clone()}else{Arc::new(37u64)};let mut leases=Vec::new();for index in 0..row["issue"].as_u64().unwrap()as usize{let lease=registry.try_issue(root()).unwrap_or_else(|_|panic!("original funded registry issue"));if !aliased{assert_eq!(lease.index as usize,index);}assert_eq!(Some(lease.index as usize),oracle.pop_front());leases.push((lease.index,lease.generation,Some(lease)));}
    for index in row["return"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap()as usize){let(slot,generation,lease)=&mut leases[index];drop(lease.take());if !aliased{drop(registry.try_take(*slot,*generation).unwrap());}oracle.push_back(*slot as usize);}
    for expected in row["next"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap()as usize){let lease=registry.try_issue(root()).unwrap_or_else(|_|panic!("original queue return issue"));if !aliased{assert_eq!(lease.index as usize,expected);}assert_eq!(Some(lease.index as usize),oracle.pop_front());leases.push((lease.index,lease.generation,Some(lease)));}
    for(index,generation,lease)in leases{if let Some(lease)=lease{drop(lease);if !aliased{drop(registry.try_take(index,generation).unwrap());}oracle.push_back(index as usize);}}
   }}
   full_case+=1;*owner.retirement=Some(SnapshotReadRegistryAliasRetirement::new(registry));owner.taken=false;
  }
  caller.cancel().cancel_now();owner.begin_close();for _ in 0..100{if owner.terminal_is_empty(){break;}let g=grant(owner.close_demands().unwrap());let admitted=caller.cumulative_receipt().retained_capacity_bytes;let(step,heap)=observe(||close_original(&mut caller,&mut decoder,&mut owner,g));deferred!(breaches,caller.cumulative_receipt().retained_capacity_bytes-admitted,heap.requested_bytes,"a funded close turn posts exactly its heap to the caller receipt");assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(step.progress().fits(g));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(owner.terminal_is_empty());assert_eq!(born,released);deferred!(breaches,caller.cumulative_receipt().retained_capacity_bytes-capacity_baseline,born,"the caller receipt totals the exact cumulative birth custody");retire_caller(caller,&mut decoder);
 }
 assert!(breaches.is_empty(),"caller receipt laws breached: {breaches:?}");
}


fn ledger_stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<16,maximum_release_bytes:1<<16,maximum_depth:8}}
#[test]
fn registry_birth_close_refuses_a_foreign_decoder_ledger_before_any_work_and_accepts_its_own(){
 let born=NativeAllocationIdentity::issue();
 let mut owner=SnapshotReadRegistryBirth::new();
 owner.ledger=Some(born);
 owner.begin_close();
 let foreign=turn(ledger_stock(),8,|effect|semio_framework_value::RetainedWorkOutcome{result:owner.close_step(NativeAllocationIdentity::issue(),effect),work:0});
 assert!(matches!(foreign.result,Err(ref error) if error.kind==ValueRefusalKind::InvariantViolated));
 assert_eq!((owner.last_turn_work(),foreign.work),(0,0));
 let own=turn(ledger_stock(),8,|effect|semio_framework_value::RetainedWorkOutcome{result:owner.close_step(born,effect),work:0});
 assert!(own.result.is_ok());
 assert!(owner.terminal_is_empty());
}
