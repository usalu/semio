//! 🪙️ A result page stays presentable beside the receiving scope its Source keeps open, at the release stock every host really grants.
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use serde_json::Value;

fn account<R>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut StepContext<'_>)->R)->R{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||run(cx));cx.consume_retained(RetainedCloneProgress{retained_capacity_bytes:heap.requested_bytes,released_bytes:heap.released_bytes,..Default::default()}).unwrap();result}

#[test]
fn a_page_presentation_keeps_its_release_beside_an_open_receiving_scope_at_every_host_stock(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let n=|value:&Value,key:&str|value[key].as_u64().unwrap() as usize;
 let policy=&law["policy"];let page=&law["pagePresentation"];
 for host in law["hosts"].as_array().unwrap(){
  let id=host["id"].as_str().unwrap();let release=n(host,"releaseStock");
  let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<27,maximum_release_bytes:release,maximum_depth:n(policy,"depth")};
  let turn=RetainedCloneGrant{maximum_items:n(policy,"items"),maximum_copy_bytes:n(policy,"copyBytes"),maximum_capacity_bytes:n(policy,"capacityBytes"),maximum_release_bytes:n(policy,"releaseBytes").min(release),maximum_depth:n(policy,"depth")};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(751),Generation(6),stock,||Some(0),u64::MAX,1000000);let mut decoder=caller.admitted_decoder();
  let(mut receivings,mut turns)=(0usize,0usize);
  while receivings<n(&law,"receivings"){
   turns+=1;assert!(turns<=n(&law,"turns"),"{id}: only {receivings} receivings within {turns} turns");
   let mut beside=None;
   caller.refreshed_turn_with_decoder(turn,&mut decoder,|cx:&mut StepContext<'_>|->Result<(),OriginalTurnFailure>{
    let(mut out,mut open)=(None,false);account(cx,|cx|cx.with_native_receiving_work(&mut out,Default::default(),|_,_,_|{open=true;Ok(())}))?;account(cx,|_|drop(out));
    if open{cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),Default::default())?;beside=Some(cx.retained_grant());}
    Ok(())
   }).unwrap();
   let Some(grant)=beside else{continue};receivings+=1;
   assert!(grant.maximum_release_bytes>=n(page,"releaseBytes")&&grant.maximum_copy_bytes>=n(page,"copyBytes"),"{id}: after receiving {receivings} a page cannot be presented beside the open scope, the turn holds {grant:?}");
  }
  while !decoder.terminal_is_empty(){caller.bare_turn(turn,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(turn);
 }
}
