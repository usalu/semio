use super::*;
use std::mem::ManuallyDrop;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
struct Heap{requested_bytes:usize,released_bytes:usize}
fn close(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll)->(semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,Heap){
 let stock=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(61),semio_framework_job::Generation(1),stock,||Some(1),1_000_000,1_000_000_000);
 let turn=caller.turn(stock,|cx|Ok(cx.with_original_effect(grant,|_,effect|{let(poll,heap)=observe(||run(effect));(poll,Heap{requested_bytes:heap.requested_bytes,released_bytes:heap.released_bytes})})?)).expect("original fixture effect turn");caller.retire(stock);
 match turn{None=>(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0},Heap{requested_bytes:0,released_bytes:0}),Some(((semio_framework_value::RetainedWorkPoll::Complete(done),heap),_))=>(done,heap),Some(_)=>panic!("original close fixture never suspends")}
}
fn issued_stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
struct Open{caller:semio_framework_job::OriginalJobFixtureCaller,issuer:crate::ToolCancellationIssuer}
fn open()->Open{
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(61),semio_framework_job::Generation(0),issued_stock(),||Some(1000),1500,1_000_000);let mut issuer=crate::ToolCancellationIssuer::empty();
 for _ in 0..32{if issuer.ready(){break}caller.turn(issued_stock(),|cx|{let parent=cx.original_source_parent()?;issuer.admit_step(parent,cx)}).unwrap();}
 assert!(issuer.ready());Open{caller,issuer}
}
fn begin(open:&mut Open,key:&ToolOperationKey,keyed:bool)->ToolCancellationLease{
 for _ in 0..32{if let Some(lease)=open.caller.turn(issued_stock(),|cx|if keyed{open.issuer.begin_keyed(key,cx)}else{open.issuer.begin(key,cx)}).unwrap(){return lease}}
 panic!("original cancellation lease admission stalled")
}
fn finish(open:Open){
 let Open{mut caller,mut issuer}=open;
 for _ in 0..128{if issuer.terminal_is_empty(){break}caller.turn(issued_stock(),|cx|{let parent=cx.original_source_parent()?;issuer.close_step(parent,cx)}).unwrap();}
 assert!(issuer.terminal_is_empty());drop(issuer);caller.retire(issued_stock());
}
fn original_key(id:u64)->ToolOperationKey{ToolOperationKey{app_instance_id:7,document:ArtifactDocumentAuthority(7),operation_id:semio_framework_job::OperationId(id),base_revision:semio_framework_job::RevisionId(0),generation:semio_framework_job::Generation(0)}}
fn close_original(cursor:&mut ToolCancellationLeaseRetirement,canonical:&ToolCancellationHandle){
 for _ in 0..4096{
  if cursor.terminal_is_empty(){return;}
  let demand=cursor.retirement_demands(canonical,7).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  let mut denials=vec![RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}];if demand.copy_bytes>0{denials.push(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant});}if demand.capacity_bytes>0{denials.push(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant});}if demand.release_bytes>0{denials.push(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant});}
  for denied in denials{let(step,heap)=close(denied,|effect|cursor.close_step(canonical,effect));assert_eq!(step.work,0);assert_eq!(step.result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let work=cursor.retirement_work_demand(7).unwrap();let(step,heap)=close(grant,|effect|cursor.close_step(canonical,effect));assert!(step.work<=u128::from(work));let progress=step.result.unwrap().progress();assert!(progress.fits(grant));assert_eq!(progress.retained_capacity_bytes,heap.requested_bytes);assert_eq!(progress.released_bytes,heap.released_bytes);
 }
 panic!("original lease did not complete within its concrete children");
}
#[test]
fn original_cancellation_lease_detaches_scopes_and_returns_each_actual_child(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut open=open();let keyed=row["keyed"].as_bool().unwrap();let original=begin(&mut open,&original_key(1),keyed);let sibling=if row["operations"]==2{Some(begin(&mut open,&original_key(2),true))}else{None};let canonical=open.issuer.handle().unwrap();
  if row["permit"].as_bool().unwrap(){let(permit,heap)=observe(||original.try_claim_publication().unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(_,heap)=observe(||drop(permit));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let original_claim=ManuallyDrop::new(original.publication_claim.clone());let mut source=Some(original);let frame=std::mem::size_of::<ToolCancellationLeaseRetirement>();let birth=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<ToolCancellationLease>(),maximum_capacity_bytes:frame,maximum_depth:1,..Default::default()};
  for denied in [RetainedCloneGrant{maximum_items:0,..birth},RetainedCloneGrant{maximum_copy_bytes:birth.maximum_copy_bytes-1,..birth},RetainedCloneGrant{maximum_capacity_bytes:frame-1,..birth},RetainedCloneGrant{maximum_depth:0,..birth}]{let(result,heap)=observe(||original_lease_cursor_admit(&mut source,denied));assert!(result.unwrap().0.is_none());assert!(source.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let(result,heap)=observe(||original_lease_cursor_admit(&mut source,birth));let(owner,progress)=result.unwrap();assert!(source.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(frame,0));assert_eq!(progress.retained_capacity_bytes,frame);let mut frame_owner=owner;let cursor=frame_owner.as_mut().unwrap();
  let demand=cursor.retirement_demands(canonical,7).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..Default::default()};
  for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let(result,heap)=close(denied,|effect|cursor.close_step(canonical,effect));assert_eq!(result.work,0);assert_eq!(result.result.unwrap().progress(),Default::default());assert!(!cursor.detached);assert!(!original_claim.is_finished());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let(step,heap)=close(grant,|effect|cursor.close_step(canonical,effect));assert_eq!(step.work,1);assert!(step.result.is_ok());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(original_claim.is_finished());
  assert_eq!(canonical.active.load(std::sync::atomic::Ordering::Acquire),row["expectedActive"].as_u64().unwrap()as usize);let state=canonical.state.try_lock().unwrap();if keyed{assert!(state.keyed_operations.get(1).is_none());assert_eq!(state.keyed_documents.get(7).map_or(0,|scope|scope.active),row["expectedDocumentActive"].as_u64().unwrap()as usize);if sibling.is_some(){assert!(state.keyed_operations.get(2).is_some());}}else{assert!(state.get(ToolCancellationHandle::slot(ArtifactDocumentAuthority(7))).is_none());}drop(state);
  close_original(cursor,canonical);
  let release=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:frame,maximum_depth:1,..Default::default()};for denied in [RetainedCloneGrant{maximum_items:0,..release},RetainedCloneGrant{maximum_release_bytes:frame-1,..release},RetainedCloneGrant{maximum_depth:0,..release}]{let(result,heap)=observe(||original_lease_cursor_release(&mut frame_owner,denied));assert_eq!(result.unwrap(),Default::default());assert!(frame_owner.is_some());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let(result,heap)=observe(||original_lease_cursor_release(&mut frame_owner,release));assert_eq!(result.unwrap().released_bytes,frame);assert!(frame_owner.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,frame));
  let mut alias=Some(ManuallyDrop::into_inner(original_claim));let mut active=None;while alias.is_some()||active.is_some(){let demand=plugin_typed_owner_demand(&alias,&active,7).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let quote=semio_plugin_ownership::bounded_ownership::plugin_typed_owner_work_demand(&alias,&active,7).unwrap();let(step,heap)=close(grant,|effect|plugin_typed_owner_original(&mut alias,&mut active,effect));assert!(step.work<=u128::from(quote));let progress=step.result.unwrap().progress();assert_eq!(progress.retained_capacity_bytes,heap.requested_bytes);assert_eq!(progress.released_bytes,heap.released_bytes);}
  if let Some(sibling)=sibling{close_original(&mut ToolCancellationLeaseRetirement::new(sibling),canonical);}
  assert_eq!(canonical.active.load(std::sync::atomic::Ordering::Acquire),0);finish(open);
 }
}

#[test]
fn original_witnessed_token_returns_without_a_cursor(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["directAlias"].as_array().unwrap(){
  let open=open();let canonical=open.issuer.handle().unwrap();let parent=&canonical.app_scope;
  let tokens=match row["witness"].as_str().unwrap(){
   "canonical"=>[Some(parent.clone()),None,None],
   "otherSlot"=>{let child=parent.child_now();[Some(child.clone()),Some(child),None]},
   "none"=>[Some(parent.child_now()),None,None],
   _=>panic!("unknown neutral alias witness"),
  };
  let mut parts=CancellationLeaseParts::unpublished(None,tokens,[None,None,None,None],None);
  let identity=std::sync::Arc::as_ptr(&parts.tokens[0].as_ref().unwrap().0);
  let grant=RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()};
  let stock=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:128};
  let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(22),semio_framework_job::Generation(3),stock,||Some(1),100,10000);
  caller.turn(stock,|cx|cx.with_original_retirement(|cx|{let deadline=cx.deadline_us();cx.with_original_work_loan(0,deadline,|cx|{let demand=parts.retirement_demands(canonical,parent,grant.maximum_copy_bytes)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|parts.close_step(canonical,parent,effect))?;assert_eq!(step.progress(),Default::default());Ok(())})})).unwrap();caller.retire(stock);
  assert!(parts.tokens[0].is_some());assert!(parts.token_retirements[0].is_none());
  for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let(turn,heap)=close(denied,|effect|parts.close_step(canonical,parent,effect));assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),Default::default());assert!(parts.tokens[0].is_some());assert!(parts.token_retirements[0].is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
  let(turn,heap)=close(grant,|effect|parts.close_step(canonical,parent,effect));let progress=turn.result.unwrap().progress();
  assert_eq!(progress.copied_items as u64,row["items"].as_u64().unwrap());assert_eq!(turn.work,u128::from(row["work"].as_u64().unwrap()));
  assert_eq!((heap.requested_bytes,heap.released_bytes),(row["allocated"].as_u64().unwrap()as usize,row["released"].as_u64().unwrap()as usize));
  assert_eq!((progress.copied_bytes,progress.retained_capacity_bytes,progress.released_bytes),(0,heap.requested_bytes,heap.released_bytes));
  assert!(parts.tokens[0].is_none());assert_eq!(parts.token_retirements[0].is_none(),row["direct"].as_bool().unwrap());
  if row["witness"]=="canonical"{assert_eq!(std::sync::Arc::as_ptr(&parent.0),identity);}
  if row["witness"]=="otherSlot"{assert_eq!(std::sync::Arc::as_ptr(&parts.tokens[1].as_ref().unwrap().0),identity);}
  for _ in 0..1000{if parts.terminal_is_empty(){break}let demand=parts.retirement_demands(canonical,parent,65536).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};close(grant,|effect|parts.close_step(canonical,parent,effect)).0.result.unwrap();}
  assert!(parts.terminal_is_empty());drop(parts);finish(open);
 }
}

#[test]
fn original_witness_selection_denial_does_not_attempt_lookup(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let denied_case=&fixture["witnessSelection"][0];let paid_case=&fixture["witnessSelection"][1];
 let mut open=open();let canonical=open.issuer.handle().unwrap();
 let parent=canonical.app_scope.clone();
 let mut parts=CancellationLeaseParts::unpublished(None,[Some(parent.clone()),None,None],[None,None,None,None],Some(7));
 let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:128};
 parts.token_retirements[0]=Some(semio_framework_async::CancelTokenRetirement::from_token(parts.tokens[0].take().unwrap()));
 WITNESS_LOOKUPS.with(|count|count.set(0));
 let stock=RetainedCloneGrant{maximum_items:1024,..full};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(22),semio_framework_job::Generation(3),stock,||Some(1),100,10000);
 caller.turn(stock,|cx|cx.with_original_retirement(|cx|{let deadline=cx.deadline_us();cx.with_original_work_loan(0,deadline,|cx|{let demand=parts.retirement_demands(canonical,&parent,full.maximum_copy_bytes)?;let work=parts.retirement_work_demand(full.maximum_copy_bytes)?;assert_eq!(work,denied_case["quote"].as_u64().unwrap());let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|parts.close_step(canonical,&parent,effect))?;assert_eq!(step.progress(),Default::default());assert_eq!(WITNESS_LOOKUPS.with(|count|count.get()),0);Ok(())})})).unwrap();
 caller.retire(stock);
 let denied=RetainedCloneGrant{maximum_items:0,..full};
 let turn=close(denied,|effect|parts.close_step(canonical,&parent,effect)).0;assert_eq!(turn.work,0);turn.result.unwrap();
 assert_eq!(WITNESS_LOOKUPS.with(|count|count.get()),0);
 let paid=close(full,|effect|parts.close_step(canonical,&parent,effect)).0;assert_eq!(paid.work,1);paid.result.unwrap();assert_eq!(WITNESS_LOOKUPS.with(|count|count.get()) as u64,paid_case["lookups"].as_u64().unwrap());
 for _ in 0..1000{if parts.terminal_is_empty(){break}close(full,|effect|parts.close_step(canonical,&parent,effect)).0.result.unwrap();}
 assert!(parts.terminal_is_empty());drop(parts);drop(parent);finish(open);
}

#[test]
fn original_blocked_token_reselects_a_live_alias(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();assert!(fixture["blockedReselect"].as_bool().unwrap());
 let mut open=open();let canonical=open.issuer.handle().unwrap();let parent=canonical.app_scope.clone();
 let mut parts=CancellationLeaseParts::unpublished(None,[Some(parent.clone()),None,None],[None,None,None,None],None);
 let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:128};
 parts.token_retirements[0]=Some(semio_framework_async::CancelTokenRetirement::from_token(parts.tokens[0].take().unwrap()));parts.token_witness[0]=TokenWitness::Close;
 let quote=parts.retirement_work_demand(full.maximum_copy_bytes).unwrap();let blocked=close(full,|effect|parts.close_step(canonical,&parent,effect)).0;assert!(blocked.work<=u128::from(quote));assert_eq!(blocked.work,1);assert_eq!(blocked.result.unwrap().progress(),Default::default());assert!(matches!(parts.token_witness[0],TokenWitness::Select));
 for _ in 0..1000{if parts.terminal_is_empty(){break}close(full,|effect|parts.close_step(canonical,&parent,effect)).0.result.unwrap();}assert!(parts.terminal_is_empty());drop(parts);drop(parent);finish(open);
}

#[test]
fn original_child_close_selects_the_shared_parent_before_attempting_release() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let row = &fixture["sharedParent"];
    let open = open();
    let canonical = open.issuer.handle().unwrap();
    let parent = &canonical.app_scope;
    let mut parts = CancellationLeaseParts::unpublished(None, [Some(parent.child_now()), None, None], [None, None, None, None], None);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 128 };
    for _ in 0..row["childTurns"].as_u64().unwrap() {
        let (turn, heap) = close(grant, |effect| parts.close_step(canonical, parent, effect));
        let progress = turn.result.unwrap().progress();
        assert_eq!(progress.copied_items, 1);
        assert_eq!((progress.retained_capacity_bytes, progress.released_bytes), (heap.requested_bytes, heap.released_bytes));
    }
    assert!(parts.token_retirements[0].as_ref().unwrap().is_original_alias_witness(parent));
    let (turn, heap) = close(grant, |effect| parts.close_step(canonical, parent, effect));
    assert_eq!(turn.work, u128::from(row["witnessWork"].as_u64().unwrap()));
    assert_eq!(turn.result.unwrap().progress().copied_items as u64, row["witnessItems"].as_u64().unwrap());
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    assert!(matches!(parts.token_witness[0], TokenWitness::Local));
    for _ in 0..8 {
        if parts.terminal_is_empty() { break; }
        close(grant, |effect| parts.close_step(canonical, parent, effect)).0.result.unwrap();
    }
    assert!(parts.terminal_is_empty());
    drop(parts);
    finish(open);
}

#[test]
fn acknowledged_keyed_lease_closes_after_a_late_registry_alias_returns(){
 let mut open=open();let lease=begin(&mut open,&original_key(5),true);let canonical=open.issuer.handle().unwrap();
 let registry=(lease.cancel_token().clone(),lease.publication_claim().clone());let claim=ManuallyDrop::new(lease.publication_claim().clone());
 let mut cursor=ToolCancellationLeaseRetirement::new(lease);
 let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:128};
 let mut quiet=0;
 for _ in 0..256{let progress=close(full,|effect|cursor.close_step(canonical,effect)).0.result.unwrap().progress();quiet=if progress==Default::default(){quiet+1}else{0};if quiet==8{break}}
 assert_eq!(quiet,8,"a close blocked on a live alias must settle into empty progress");
 assert!(claim.is_finished()&&!cursor.terminal_is_empty());
 for _ in 0..64{assert_eq!(close(full,|effect|cursor.close_step(canonical,effect)).0.result.unwrap().progress(),Default::default());}
 drop(registry);
 close_original(&mut cursor,canonical);assert!(cursor.terminal_is_empty());
 drop(ManuallyDrop::into_inner(claim));assert_eq!(canonical.active.load(std::sync::atomic::Ordering::Acquire),0);finish(open);
}
