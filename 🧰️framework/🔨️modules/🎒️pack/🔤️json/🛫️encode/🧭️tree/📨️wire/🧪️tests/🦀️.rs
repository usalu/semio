//! 🧪️ Original typed wire source pointer, exact allocator receipts, scalar body minima and paid full closure.
use super::*;
use crate::{ArtifactCanonicalJsonNode as Node,ArtifactCanonicalJsonText as Text};
use semio_framework_trace::observe_heap_allocations_on_this_thread;
#[derive(serde::Serialize,semio_framework_value::RetireOwned)]
struct Original{id:u64,name:String,values:Vec<u64>}
impl Tree for Original{
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(3))}
 fn canonical_tree_key(&self,ordinal:usize)->Result<Text<'_>,ValueError>{match ordinal{0=>Ok("id".into()),1=>Ok("name".into()),2=>Ok("values".into()),_=>Err(refuses("original wire fixture key is absent"))}}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn Tree,ValueError>{match ordinal{0=>Ok(&self.id),1=>Ok(&self.name),2=>Ok(&self.values),_=>Err(refuses("original wire fixture child is absent"))}}
}
fn observe<T>(body:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=observe_heap_allocations_on_this_thread(body);(value,(heap.requested_bytes,heap.released_bytes))}
struct Stock{remaining:RetainedCloneGrant,work:u64,capacity:usize,released:usize,initial:RetainedCloneGrant}
impl Stock{
 fn new()->Self{let initial=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:10000000,maximum_capacity_bytes:10000000,maximum_release_bytes:10000000,maximum_depth:128};Self{remaining:initial,work:0,capacity:0,released:0,initial}}
 fn grant(&self,body:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:self.remaining.maximum_items.min(1),maximum_copy_bytes:self.remaining.maximum_copy_bytes.min(body),maximum_capacity_bytes:self.remaining.maximum_capacity_bytes,maximum_release_bytes:self.remaining.maximum_release_bytes,maximum_depth:self.remaining.maximum_depth}}
 fn receive(&mut self,receipt:RetainedCloneProgress,heap:(usize,usize)){assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(receipt.fits(self.remaining));self.work+=receipt.copied_items as u64;self.capacity+=heap.0;self.released+=heap.1;self.remaining.maximum_items-=receipt.copied_items;self.remaining.maximum_copy_bytes-=receipt.copied_bytes;self.remaining.maximum_capacity_bytes-=receipt.retained_capacity_bytes;self.remaining.maximum_release_bytes-=receipt.released_bytes;assert_eq!(self.remaining.maximum_items+self.work as usize,self.initial.maximum_items);assert_eq!(self.remaining.maximum_capacity_bytes+self.capacity,self.initial.maximum_capacity_bytes);assert_eq!(self.remaining.maximum_release_bytes+self.released,self.initial.maximum_release_bytes)}
}
fn denied<T:Tree+RetireOwned>(cursor:&mut ArtifactCanonicalJsonTreeWireCursor<T>,stock:&Stock){let grant=stock.grant(64);let demand=cursor.next_demand(grant.maximum_copy_bytes).unwrap();for grant in [Some(RetainedCloneGrant{maximum_items:0,..grant}),Some(RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}),(demand.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}),(demand.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant}),(!matches!(cursor.phase(),"sourceClose"|"initialize")&&demand.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant})].into_iter().flatten(){let(result,heap)=observe(||crate::fx(grant,|e|cursor.advance(e)));let step=result.unwrap();assert!(step.output.is_none());assert_eq!(step.progress,Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.next_demand(64).unwrap(),demand)}}
#[test]
fn original_tree_wire_source_same_pointer_two_pass_system_denial_and_full_close(){crate::warm();
 let law:serde_json::Value=serde_json::from_str(crate::text("🛫️encode/🧭️tree/📨️wire/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let(original,factory)=observe(||Original{id:17,name:"source 源 é".into(),values:vec![1,2,3]});let pointers=(original.name.as_ptr(),original.values.as_ptr());let expected=serde_json::to_vec(&original).unwrap();assert_eq!(std::str::from_utf8(&expected).unwrap(),law["output"].as_str().unwrap());let(mut cursor,system)=observe(||ArtifactCanonicalJsonTreeWireCursor::new(original));assert_eq!(system,(0,0));let mut stock=Stock::new();stock.receive(RetainedCloneProgress{retained_capacity_bytes:factory.0,released_bytes:factory.1,..Default::default()},factory);let mut returned=None;let mut seen_scalar=false;let mut allocated_wire=None;
 for turn in 0..100000{if let Some(root)=cursor.original(){assert_eq!(root.name.as_ptr(),pointers.0);assert_eq!(root.values.as_ptr(),pointers.1)}let demand=cursor.next_demand(64).unwrap();if demand.copy_bytes>=64{seen_scalar=true}denied(&mut cursor,&stock);let grant=stock.grant(demand.copy_bytes.max(if cursor.phase()=="sourceClose"{128}else{64}));let(step,heap)=observe(||crate::fx(grant,|e|cursor.advance(e)).unwrap());assert!(step.progress.fits(grant));if cursor.phase()=="initialize"{let pointer=cursor.wire.as_ptr();if let Some(original)=allocated_wire{assert_eq!(pointer,original)}else{allocated_wire=Some(pointer)}}stock.receive(step.progress,heap);if let Some(output)=step.output{returned=Some(output);break}assert!(turn<99999,"original typed wire stalled phase={} demand={demand:?}",cursor.phase())}
 let output=returned.unwrap();assert!(seen_scalar);assert_eq!(output,expected);assert_eq!(output.as_ptr(),allocated_wire.unwrap());assert!(cursor.terminal_is_empty());assert_eq!(cursor.measured_byte_length(),output.len());assert_eq!(cursor.output_bytes_written(),output.len());assert_eq!(observe(||drop(cursor)).1,(0,0));let output_capacity=output.capacity();let(mut close,heap)=observe(||ControlledRetirement::new(output).unwrap_or_else(|_|panic!("original wire output has typed retirement")));assert_eq!(heap,(0,0));for turn in 0..100000{if close.terminal_is_empty(){break}let grant=stock.grant(close.selected_demand(3).unwrap().copy_bytes.max(3));let(step,heap)=observe(||crate::fp(grant,|e|close.step(3,e)).result.unwrap());stock.receive(step.progress(),heap);assert!(turn<99999,"original wire output close stalled")}
 assert_eq!(stock.capacity,stock.released);assert!(output_capacity>0);assert_eq!(observe(||drop(close)).1,(0,0));
}
#[test]
fn original_tree_wire_hands_back_one_root_before_publishing_the_same_canonical_bytes() {
 crate::warm();
 let law:serde_json::Value=serde_json::from_str(crate::text("🛫️encode/🧭️tree/📨️wire/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let original=Original{id:17,name:"source 源 é".into(),values:vec![1,2,3]};
 let original_name=original.name.as_ptr();
 let mut cursor=ArtifactCanonicalJsonTreeWireCursor::new(original);
 let mut returned=None;
 let mut saw_return_before_handoff=false;
 let stock=Stock::new();
 for _ in 0..10_000 {
  if cursor.phase()=="sourceClose" {
   let grant=stock.grant(cursor.original_return_demands(128).unwrap().copy_bytes.max(128));
   let turn=crate::fx(grant,|effect|cursor.return_original(&mut returned,effect));
   assert!(turn.result.unwrap().progress().fits(grant));
   saw_return_before_handoff|=returned.is_some()&&cursor.phase()=="sourceClose";
  } else {
   let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));
   let step=crate::fx(grant,|effect|cursor.advance(effect)).unwrap();
   if let Some(bytes)=step.output {
    assert_eq!(bytes,law["output"].as_str().unwrap().as_bytes());
    assert_eq!(returned.unwrap().name.as_ptr(),original_name);
    assert!(saw_return_before_handoff);
    assert!(cursor.terminal_is_empty());
    return;
   }
  }
 }
 panic!("original canonical wire handback stalled at {}",cursor.phase());
}

#[test]
fn original_tree_wire_cancel_retains_every_partial_typed_source_and_destination(){crate::warm();
 for phase in ["measure","allocate","initialize","encode","sourceClose","handoff"]{for body in [0,1,3,64]{let(original,factory)=observe(||Original{id:17,name:"original source 源 é".repeat(100),values:vec![1,2,3]});let pointer=original.name.as_ptr();let mut cursor=ArtifactCanonicalJsonTreeWireCursor::new(original);let mut stock=Stock::new();stock.receive(RetainedCloneProgress{retained_capacity_bytes:factory.0,released_bytes:factory.1,..Default::default()},factory);for turn in 0..100000{if cursor.phase()==phase{break}if let Some(root)=cursor.original(){assert_eq!(root.name.as_ptr(),pointer)}let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));let(step,heap)=observe(||crate::fx(grant,|e|cursor.advance(e)).unwrap());assert!(step.output.is_none());stock.receive(step.progress,heap);assert!(turn<99999,"original cancellation phase not reached {phase}")}
 let(_,heap)=observe(||cursor.begin_close());assert_eq!(heap,(0,0));for turn in 0..100000{if cursor.terminal_is_empty(){break}let demand=cursor.next_demand(body).unwrap();let grant=stock.grant(demand.copy_bytes.max(body.max(128)));let(receipt,heap)=observe(||crate::fx(RetainedCloneGrant{maximum_items:0,..grant},|e|cursor.close_step(e)).unwrap());assert_eq!(receipt,Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.next_demand(body).unwrap(),demand);let(receipt,heap)=observe(||crate::fx(grant,|e|cursor.close_step(e)).unwrap());assert!(receipt.fits(grant));stock.receive(receipt,heap);assert!(turn<99999,"original partial wire cancel stalled phase={phase} body={body} demand={demand:?}")}
 assert_eq!(stock.capacity,stock.released);assert_eq!(observe(||drop(cursor)).1,(0,0));
 }}
}

thread_local! {
 static FAULTING_INSPECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
 static FAULTING_CHILDREN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(semio_framework_value::RetireOwned)]
struct FaultingWire;
impl Tree for FaultingWire {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{
  FAULTING_INSPECTIONS.set(FAULTING_INSPECTIONS.get()+1);
  Ok(Node::Array(1))
 }
 fn canonical_tree_child(&self,_:usize)->Result<&dyn Tree,ValueError>{
  FAULTING_CHILDREN.set(FAULTING_CHILDREN.get()+1);
  Err(refuses("wire source explicit fault"))
 }
}

fn faulting_wire_turn(cursor:&mut ArtifactCanonicalJsonTreeWireCursor<FaultingWire>,grant:RetainedCloneGrant,work:u64)->(Result<ArtifactCanonicalJsonTreeWireStep,ValueError>,u128){
 crate::fx(grant,|effect|{
  let mut turn=effect.reborrow(grant,work).unwrap();
  let result=cursor.advance(&mut turn);
  (result,turn.performed_work())
 })
}

#[test]
fn original_tree_wire_cpu_distinguishes_denial_selected_fault_and_terminal(){
 crate::warm();
 let law:serde_json::Value=serde_json::from_str(crate::text("🛫️encode/🧭️tree/📨️wire/🧪️tests/⏱️cpu/📐️.json")).unwrap();
 let minimum_work=law["selectedWork"].as_u64().unwrap();
 let denied_work=law["denied"].as_u64().unwrap();
 for owned in [false,true] {
  FAULTING_INSPECTIONS.set(0);
  FAULTING_CHILDREN.set(0);
  let mut cursor=ArtifactCanonicalJsonTreeWireCursor::new(FaultingWire);
  let mut stock=Stock::new();
  let mut failed=false;
  for _ in 0..100000 {
   let inspections=FAULTING_INSPECTIONS.get();
   let demand=cursor.next_demand(64).unwrap();
   let grant=stock.grant(demand.copy_bytes.max(64));
   for no in [
    Some(RetainedCloneGrant{maximum_items:0,..grant}),
    (demand.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant}),
    (demand.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}),
    (demand.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant}),
    (demand.depth>0).then_some(RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}),
   ].into_iter().flatten(){
    let((step,performed),heap)=observe(||faulting_wire_turn(&mut cursor,no,1<<20));
    assert_eq!(heap,(0,0));assert_eq!(step.unwrap().progress,Default::default());
    assert_eq!(performed,u128::from(denied_work));assert_eq!(cursor.last_turn_work(),denied_work);
    assert_eq!(cursor.next_demand(64).unwrap(),demand);
   }
   let mut work=1<<20;
   if owned && cursor.phase==3 && demand.capacity_bytes==0 && demand.release_bytes==0 {
    if cursor.measured_byte_length()==0 {
     work=minimum_work;
    } else {
     assert_eq!(cursor.measured_byte_length(),1);
     let root=cursor.source.as_ref().unwrap().try_borrow().unwrap().project(0,|value|value as &dyn Tree);
     assert_eq!(demand,retained_alias_demand(root).unwrap());
     let alias_work=retained_alias_work_demand(root).unwrap();
     let((step,performed),heap)=observe(||faulting_wire_turn(&mut cursor,grant,alias_work));
     assert_eq!(heap,(0,0));assert_eq!(step.unwrap().progress,Default::default());
     assert_eq!(performed,u128::from(denied_work));assert_eq!(cursor.last_turn_work(),denied_work);
     assert_eq!(cursor.next_demand(64).unwrap(),demand);
     work=alias_work+minimum_work;
    }
   }
   assert_eq!(FAULTING_INSPECTIONS.get(),inspections);
   assert_eq!(FAULTING_CHILDREN.get(),0);
   let((result,performed),heap)=observe(||faulting_wire_turn(&mut cursor,grant,work));
   assert_eq!(u128::from(cursor.last_turn_work()),performed);
   match result {
    Ok(step)=>{
     if step.progress!=Default::default(){assert!(performed>=u128::from(minimum_work))}
     stock.receive(step.progress,heap);
    }
    Err(error)=>{
     assert!(error.to_string().contains(law["fault"].as_str().unwrap()));
     stock.receive(error.retained_progress(),heap);
     assert_eq!(cursor.last_turn_work(),law["genuineFault"].as_u64().unwrap());
     assert_eq!(FAULTING_CHILDREN.get(),1);
     assert_eq!(cursor.measured_byte_length(),usize::from(owned));
     failed=true;
     break;
    }
   }
  }
  assert!(failed);
  for _ in 0..100000{
   if cursor.terminal_is_empty(){break;}
   let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));
   let((result,performed),heap)=observe(||crate::fx(grant,|effect|{let result=cursor.close_step(effect);(result,effect.performed_work())}));
   stock.receive(result.unwrap(),heap);
   assert_eq!(u128::from(cursor.last_turn_work()),performed);
   assert!(performed>=u128::from(minimum_work));
  }
  assert!(cursor.terminal_is_empty());
  assert_eq!(stock.capacity,stock.released);
  assert_eq!(FAULTING_CHILDREN.get(),1);
  let(step,heap)=observe(||crate::fx(stock.grant(64),|effect|cursor.advance(effect)).unwrap());
  assert_eq!(heap,(0,0));assert_eq!(step.progress,Default::default());
  assert_eq!(cursor.last_turn_work(),law["cachedTerminal"].as_u64().unwrap());
 }
}

#[test]
fn pretty_wire_limit_accepts_exact_utf8_length_refuses_next_byte_and_closes_without_publication(){
 crate::warm();
 let law:serde_json::Value=serde_json::from_str(crate::text("🛫️encode/🧭️tree/📨️wire/🧪️tests/🧫️fixtures/pretty-bounded.json")).unwrap();
 let original=||Original{id:law["id"].as_u64().unwrap(),name:law["name"].as_str().unwrap().into(),values:law["values"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect()};
 let expected=serde_json::to_vec_pretty(&original()).unwrap();assert_eq!(expected,law["pretty"].as_str().unwrap().as_bytes());
 for limit in [expected.len(),expected.len()-1] {
  let mut cursor=ArtifactCanonicalJsonTreeWireCursor::new_pretty_bounded(original(),limit);let stock=Stock::new();let mut published=None;let mut refused=false;
  for _ in 0..100000 {
   let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));
   match crate::fx(grant,|effect|cursor.advance(effect)) {Ok(step)=>{if let Some(output)=step.output{published=Some(output);break}},Err(error)=>{assert!(error.to_string().contains("canonical wire exceeds its admitted byte limit"));refused=true;break}}
  }
  if limit==expected.len(){assert_eq!(published.unwrap(),expected);assert!(!refused);assert!(cursor.terminal_is_empty());}
  else{assert!(published.is_none());assert!(refused);assert_eq!(cursor.wire.capacity(),0);for _ in 0..100000{if cursor.terminal_is_empty(){break}let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));crate::fx(grant,|effect|cursor.close_step(effect)).unwrap();}assert!(cursor.terminal_is_empty());}
 }
 for phase in ["measure","initialize","encode"]{
  let mut cursor=ArtifactCanonicalJsonTreeWireCursor::new_pretty_bounded(original(),expected.len());let stock=Stock::new();
  for _ in 0..100000{if cursor.phase()==phase{break}let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));assert!(crate::fx(grant,|effect|cursor.advance(effect)).unwrap().output.is_none());}
  assert_eq!(cursor.phase(),phase);cursor.begin_close();for _ in 0..100000{if cursor.terminal_is_empty(){break}let grant=stock.grant(cursor.next_demand(128).unwrap().copy_bytes.max(128));crate::fx(grant,|effect|cursor.close_step(effect)).unwrap();}assert!(cursor.terminal_is_empty());
 }
}
