use semio_framework_value_retirement::{RetainedAllocationEffect,OriginalRetirementPoll,RetainedWorkOutcome,OriginalRetirementFailure,ValueError,ValueRefusalKind,list::PagedList,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep},retirement::{RetireOwned,RetirementCursor,RetirementStep,controlled::*}};
use std::mem::ManuallyDrop;
use semio_framework_value_clone_source_testing::drive as poll_drive;
use semio_framework_test_fixtures::fixture_text;
use crate::effect::{observed,settled};
fn stepped_narrow<T:RetireOwned>(owner:&mut ControlledRetirement<T>,grant:RetainedCloneGrant)->(RetainedCloneStep,(usize,usize),RetainedCloneGrant){let first=stepped(owner,grant);if first.0.progress()!=Default::default(){return(first.0,first.1,grant)}assert_eq!(first.1,(0,0));let need=owner.next_demand(grant.maximum_copy_bytes).unwrap().copy_bytes;let wide=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.max(need),..grant};let second=stepped(owner,wide);(second.0,second.1,wide)}
fn drove(grant:RetainedCloneGrant,call:impl FnMut(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->(RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>,(usize,usize)){poll_drive::warm();crate::observe_retirement_allocations(||poll_drive::drive(grant,1<<16,call))}
fn stepped<T:RetireOwned>(owner:&mut ControlledRetirement<T>,grant:RetainedCloneGrant)->(RetainedCloneStep,(usize,usize)){poll_drive::warm();let(outcome,heap)=crate::observe_retirement_allocations(||poll_drive::drive(grant,1<<16,|effect|owner.step(grant.maximum_copy_bytes,effect)));(outcome.result.expect("original controlled step"),heap)}
/// 🪜️ Wraps an original so it declares no cold quote and walks the full retirement ladder.
struct Ladder<T:RetireOwned>(T);
impl<T:RetireOwned> RetireOwned for Ladder<T>{type RetirementCursor=T::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.0.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.0.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{T::controlled_retirement_supported()}}
struct ExcessAllocation;
unsafe impl crate::list::PageAllocation for ExcessAllocation {
    fn reserve<T>(owner:&mut Vec<T>,slots:usize,actual:Option<&mut Option<usize>>)->Result<(),std::collections::TryReserveError>{let allocating=size_of::<T>()!=0&&owner.capacity()<owner.len().saturating_add(slots*2);let result=owner.try_reserve_exact(slots*2);if allocating{if let Some(actual)=actual{*actual=Some(if result.is_ok(){owner.capacity()*size_of::<T>()}else{0})}}result}
}
#[test]
fn original_controlled_failed_reservation_retains_actual_receipt_and_same_owner(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/🔣️reservation.json")).unwrap();
    let original=law["original"].as_str().unwrap().to_owned();let pointer=original.as_ptr();let mut owner=ControlledRetirement::new(Ladder(original)).map_err(|(error,_)|error).unwrap();
    let quote=owner.next_capacity_byte_demand(4096).unwrap();let reserve_copy=owner.next_demand(4096).unwrap().copy_bytes;
    let(result,heap)=observed(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:quote,maximum_release_bytes:0,maximum_depth:64},|effect|owner.reserve_cursor_slot(effect,&mut |list,effect|list.reserve_one_using::<ExcessAllocation>(effect)));
    let error=result.unwrap_err();assert_eq!(error.kind,ValueRefusalKind::InvariantViolated);let progress=owner.step_progress();assert_eq!(error.retained_progress(),progress);assert_eq!(progress.copied_items,1);assert_eq!(progress.copied_bytes,reserve_copy);assert_eq!(progress.released_bytes,0);assert!(progress.retained_capacity_bytes>quote);assert_eq!((progress.retained_capacity_bytes,progress.released_bytes),heap);assert_eq!(owner.original().unwrap().0.as_ptr(),pointer);assert_eq!(owner.original().unwrap().0,law["original"].as_str().unwrap());
    let denied=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:quote,maximum_release_bytes:262144,maximum_depth:64};
    let(error,heap)=crate::allocation_testing::observe_retirement_allocations(||crate::retained_clone::admit_retained_clone_progress(denied,progress,"original failed reservation").unwrap_err());assert_eq!(error.retained_progress(),progress);assert_eq!(heap,(0,0));
    let admitted=RetainedCloneGrant{maximum_capacity_bytes:progress.retained_capacity_bytes,..denied};let(error,heap)=crate::allocation_testing::observe_retirement_allocations(||crate::retained_clone::admit_retained_clone_close(admitted,RetainedCloneStep::Complete(progress),false,"original failed terminal").unwrap_err());assert_eq!(error.retained_progress(),progress);assert_eq!(heap,(0,0));assert_eq!(owner.original().unwrap().0.as_ptr(),pointer);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:262144,maximum_depth:64};let mut turns=0;
    while !owner.terminal_is_empty(){turns+=1;assert!(turns<1024);let(step,heap)=stepped(&mut owner,grant);assert_eq!(owner.step_progress(),step.progress());assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);}
    let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(owner));assert_eq!(heap,(0,0));
}

#[test]
fn original_controlled_root_transfer_preserves_same_source_with_narrow_copy_policy(){
 struct Original{value:String,pointer:usize,metadata:[u8;256]}
 impl RetireOwned for Original{type RetirementCursor=<String as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{assert_eq!(self.value.as_ptr()as usize,self.pointer);assert_eq!(self.metadata,[17;256]);self.value.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.value.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/📥️root/🔣️.json")).unwrap();
 for copy in [1,3,64]{let(value,born)=crate::allocation_testing::observe_retirement_allocations(||law["source"].as_str().unwrap().to_owned());let pointer=value.as_ptr();let(mut owner,heap)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::new(Original{pointer:pointer as usize,value,metadata:[17;256]}).ok().unwrap());assert_eq!(heap,(0,0));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:65536,maximum_release_bytes:262144,maximum_depth:64};let mut births=born.0;let mut releases=born.1;
  let mut reserve_turns=0;while !owner.has_reserved_slot(){reserve_turns+=1;assert!(reserve_turns<1000,"cursor slot reservation stalled");let reserve_copy=owner.next_demand(grant.maximum_copy_bytes).unwrap().copy_bytes;let(step,heap,_)=stepped_narrow(&mut owner,grant);assert_eq!(step.progress().copied_bytes,reserve_copy);assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);births+=heap.0;releases+=heap.1;assert_eq!(owner.original().unwrap().value.as_ptr(),pointer);}
  assert_eq!(owner.next_copy_byte_demand().unwrap(),owner.next_demand(0).unwrap().copy_bytes);let root_copy=crate::retirement::retirement_cursor_birth_demand(owner.original().unwrap()).unwrap().copy_bytes;let(step,heap,used)=stepped_narrow(&mut owner,grant);assert_eq!(step.progress().copied_items,1);assert_eq!(step.progress().copied_bytes,root_copy);assert!(step.progress().fits(used));assert_eq!(owner.step_progress(),step.progress());assert!(owner.original().is_none());assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);births+=heap.0;releases+=heap.1;
  let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<1000);let(step,heap,used)=stepped_narrow(&mut owner,grant);assert!(step.progress().fits(used));assert_eq!(owner.step_progress(),step.progress());assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);births+=heap.0;releases+=heap.1;}
  let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(owner));assert_eq!(heap,(0,0));assert_eq!(births,releases);
 }
}

#[test]
fn original_controlled_narrow_child_keeps_real_semantic_minimum_and_same_grant(){
 for copy in [1,3,64]{let(original,born)=crate::allocation_testing::observe_retirement_allocations(||vec![u128::MAX;3]);let pointer=original.as_ptr();let mut owner=ControlledRetirement::new(Ladder(original)).map_err(|(error,_)|error).unwrap();assert_eq!(owner.original().unwrap().0.as_ptr(),pointer);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:65536,maximum_release_bytes:262144,maximum_depth:64};let(mut births,mut releases,mut narrow,mut turns)=(born.0,born.1,false,0);
  while !owner.terminal_is_empty(){turns+=1;assert!(turns<1000);let demand=owner.next_copy_byte_demand().unwrap();let quote=owner.next_demand(copy).unwrap().copy_bytes;let(step,heap)=stepped(&mut owner,RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));let(step,heap,used)=stepped_narrow(&mut owner,grant);let progress=step.progress();assert!(progress.fits(used));assert_eq!(owner.step_progress(),progress);assert_eq!((progress.retained_capacity_bytes,progress.released_bytes),heap);if demand>copy&&used.maximum_copy_bytes>copy{assert_eq!(used.maximum_copy_bytes,quote);assert_eq!(progress.copied_bytes,quote);narrow=true;}births+=heap.0;releases+=heap.1;
  }
  if copy<16{assert!(narrow);}let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(owner));assert_eq!(heap,(0,0));assert_eq!(births,releases);
 }
}


#[test]
fn original_controlled_selected_child_quote_preserves_future_atom_and_exact_currencies(){
 use crate::{factory_ticket_demands,close_factory_ticket};
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/🎯️selected/🔣️.json")).unwrap();
 for copy in law["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){let(value,source)=crate::allocation_testing::observe_retirement_allocations(||{let mut value=Vec::<u128>::with_capacity(law["spareCapacity"].as_u64().unwrap()as usize);value.extend(law["source"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().parse::<u128>().unwrap()));value});let pointer=value.as_ptr();let(mut original,heap)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::new(value).unwrap());assert_eq!(heap,(0,0));assert_eq!(original.original().unwrap().as_ptr(),pointer);let(mut born,mut freed,mut turns,mut spills)=(source.0,source.1,0,0);
  let admission=controlled_retirement_birth_demand(&original).unwrap();assert_eq!(admission.capacity_bytes,controlled_retirement_birth_bytes::<ControlledRetirement<Vec<u128>>>());let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:admission.copy_bytes,maximum_capacity_bytes:admission.capacity_bytes,maximum_release_bytes:0,maximum_depth:1};let((ticket,receipt),heap)=observed(grant,|effect|{let mut slot=Some(original);admit_typed_controlled_retirement(&mut slot,effect).result.unwrap().expect("admitted typed frame")});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert_eq!(receipt.copied_bytes,admission.copy_bytes);born+=heap.0;freed+=heap.1;let mut slot=Some(ticket);
  while let Some(ticket)=slot.as_ref(){let(demand,heap)=crate::allocation_testing::observe_retirement_allocations(||factory_ticket_demands(ticket,copy).unwrap());assert_eq!(heap,(0,0));if !ticket.terminal_is_empty(){let future=ticket.next_copy_byte_demand().unwrap();assert_eq!(future,ticket.next_demand(0).unwrap().copy_bytes);if future>0{if copy<future{spills+=1;}}}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   for denied in [Some(RetainedCloneGrant{maximum_items:0,..grant}),(demand.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}),(demand.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant}),(demand.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant}),Some(RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}),(demand.release_bytes>8).then_some(RetainedCloneGrant{maximum_release_bytes:8,..grant})].into_iter().flatten(){let(result,heap)=drove(denied,|effect|crate::select_factory_ticket(&mut slot,copy).unwrap().step(effect));if let Ok(step)=result.result{assert_eq!(step.progress(),Default::default(),"copy={copy} turn={turns} demand={demand:?} denied={denied:?}");}assert_eq!(heap,(0,0));assert_eq!(factory_ticket_demands(slot.as_ref().unwrap(),copy).unwrap(),demand);}
   let(step,heap)={let(outcome,heap)=drove(grant,|effect|crate::select_factory_ticket(&mut slot,copy).unwrap().step(effect));(outcome.result.unwrap(),heap)};assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(step.progress().fits(grant));born+=heap.0;freed+=heap.1;turns+=1;assert!(turns<10000);
  }
  if copy<law["futureAtomBytes"].as_u64().unwrap()as usize{assert!(spills>0);}assert_eq!(born,freed);let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(slot));assert_eq!(heap,(0,0));
 }
}

/// 🧱️ The original array leaf spill preserves its raw Float32 minimum under independent caller currencies.
#[test]
fn original_controlled_selected_array_leaf_preserves_future_atoms_and_exact_currencies(){
 use crate::{factory_ticket_demands,close_factory_ticket};
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/🎯️array/🔣️.json")).unwrap();
 for copy in law["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){let(value,source)=crate::allocation_testing::observe_retirement_allocations(||{let mut value=Vec::<[f32;3]>::with_capacity(law["spareCapacity"].as_u64().unwrap()as usize);value.extend(law["source"].as_array().unwrap().iter().map(|value|serde_json::from_value::<[f32;3]>(value.clone()).unwrap()));value});let pointer=value.as_ptr();let(mut original,heap)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::new(value).unwrap());assert_eq!(heap,(0,0));assert_eq!(original.original().unwrap().as_ptr(),pointer);let(mut born,mut freed,mut turns,mut spills)=(source.0,source.1,0,0);
  let admission=controlled_retirement_birth_demand(&original).unwrap();assert_eq!(admission.capacity_bytes,controlled_retirement_birth_bytes::<ControlledRetirement<Vec<[f32;3]>>>());let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:admission.copy_bytes,maximum_capacity_bytes:admission.capacity_bytes,maximum_release_bytes:0,maximum_depth:1};let((ticket,receipt),heap)=observed(grant,|effect|{let mut slot=Some(original);admit_typed_controlled_retirement(&mut slot,effect).result.unwrap().expect("admitted typed frame")});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert_eq!(receipt.copied_bytes,admission.copy_bytes);born+=heap.0;freed+=heap.1;let mut slot=Some(ticket);let mut arrays=0;
  while let Some(ticket)=slot.as_ref(){let(demand,heap)=crate::allocation_testing::observe_retirement_allocations(||factory_ticket_demands(ticket,copy).unwrap());assert_eq!(heap,(0,0));if !ticket.terminal_is_empty(){let future=ticket.next_copy_byte_demand().unwrap();assert_eq!(future,ticket.next_demand(0).unwrap().copy_bytes);if future>0{arrays+=1;if copy<future{spills+=1;}}}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   for denied in [Some(RetainedCloneGrant{maximum_items:0,..grant}),(demand.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}),(demand.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant}),(demand.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant}),Some(RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}),(demand.release_bytes>8).then_some(RetainedCloneGrant{maximum_release_bytes:8,..grant})].into_iter().flatten(){let(result,heap)=drove(denied,|effect|crate::select_factory_ticket(&mut slot,copy).unwrap().step(effect));if let Ok(step)=result.result{assert_eq!(step.progress(),Default::default(),"copy={copy} turn={turns} demand={demand:?} denied={denied:?}");}assert_eq!(heap,(0,0));assert_eq!(factory_ticket_demands(slot.as_ref().unwrap(),copy).unwrap(),demand);}
   let(step,heap)={let(outcome,heap)=drove(grant,|effect|crate::select_factory_ticket(&mut slot,copy).unwrap().step(effect));(outcome.result.unwrap(),heap)};assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(step.progress().fits(grant));born+=heap.0;freed+=heap.1;turns+=1;assert!(step.progress()!=RetainedCloneProgress::default()||slot.is_none(),"original admitted array leaf must progress under its exact selected demand");assert!(turns<10000);
  }
  assert!(arrays>0,"original array raw atom remains12 before its separately funded source spill");if copy<law["futureElementBytes"].as_u64().unwrap()as usize{assert!(spills>0);}assert_eq!(born,freed);let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(slot));assert_eq!(heap,(0,0));
 }
}

#[test]
fn retained_unsupported_original_stays_inline_through_demand_and_step_refusal(){
 struct Unsupported(String);impl RetireOwned for Unsupported{type RetirementCursor=<String as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{panic!("unsupported original must never construct a cursor")}fn controlled_retirement_supported()->bool{false}}
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/📥️root/🔣️.json")).unwrap();let original=Unsupported(law["source"].as_str().unwrap().to_owned());let pointer=original.0.as_ptr();let(mut owner,heap)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::retain(original));assert_eq!(heap,(0,0));assert_eq!(owner.original().unwrap().0.as_ptr(),pointer);let(error,heap)=crate::allocation_testing::observe_retirement_allocations(||owner.next_demand(4096).unwrap_err());assert_eq!(error.kind,ValueRefusalKind::UnsupportedOwner);assert_eq!(heap,(0,0));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};let(error,heap)=observed(grant,|effect|settled(owner.step(grant.maximum_copy_bytes,effect)).result.unwrap_err());assert_eq!(error.primary().unwrap().kind,ValueRefusalKind::UnsupportedOwner);assert_eq!(error.retained_progress(),Default::default());assert_eq!(heap,(0,0));assert!(owner.original_is_untouched());let(recovered,heap)=crate::allocation_testing::observe_retirement_allocations(||owner.take_original().unwrap());assert_eq!(heap,(0,0));assert_eq!(recovered.0.as_ptr(),pointer);assert!(owner.terminal_is_empty());drop(owner);drop(recovered);
}

mod actual_attempt{
use super::*;
#[test]
fn controlled_frontier_forwards_its_original_effect_to_the_physical_allocator(){
 let law:serde_json::Value=serde_json::from_str(include_str!("attempt.json")).unwrap();
 let(probe,heap)=crate::allocation_testing::observe_retirement_allocations(||std::hint::black_box(vec![0u8;73]));assert_eq!(heap.0,73);drop(probe);
 for row in law["cases"].as_array().unwrap(){
  let mut owner=ControlledRetirement::new(Ladder(7u64)).map_err(|(error,_)|error).unwrap();let quote=owner.next_capacity_byte_demand(4096).unwrap();let mut actual=None;let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:if row["admitted"].as_bool().unwrap(){quote}else{0},maximum_release_bytes:262144,maximum_depth:64};
  let mut seen=(None,(0,0));let turn=poll_drive::drive(grant,1<<16,|effect|{let(poll,heap)=crate::allocation_testing::observe_retirement_allocations(||if row["failAllocator"].as_bool().unwrap(){let(poll,attempts)=crate::allocation_testing::refuse_one_allocation_on_this_thread(||owner.step(grant.maximum_copy_bytes,effect));assert_eq!(attempts,1);poll}else{owner.step(grant.maximum_copy_bytes,effect)});seen=(*effect.actual(),heap);poll});let(recorded,heap)=seen;actual=recorded;
  assert_eq!(owner.last_turn_work(),u128::from(row["work"].as_u64().unwrap()));assert_eq!(heap.1,0);match row["actual"].as_str(){Some("positive")=>{assert_eq!(actual,Some(heap.0));assert!(heap.0>0)},_ if row["actual"].is_null()=>{assert_eq!(actual,None);assert_eq!(heap.0,0)},_=>{assert_eq!(actual,Some(0));assert_eq!(heap.0,0)}}
  if row["failAllocator"].as_bool().unwrap(){assert!(turn.result.is_err())}else{assert!(turn.result.is_ok())}assert_eq!(owner.original().unwrap().0,7);
  for _ in 0..64{if owner.terminal_is_empty(){break}drove(RetainedCloneGrant{maximum_capacity_bytes:262144,..grant},|effect|owner.step(grant.maximum_copy_bytes,effect)).0.result.unwrap();}assert!(owner.terminal_is_empty());
 }
}

}

#[test]
fn controlled_piecewise_demands_equal_the_selected_quote_in_every_phase(){
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut owner=ControlledRetirement::new(Ladder("piecewise phase law".to_owned())).map_err(|(error,_)|error).unwrap();let mut turns=0;
 loop{
  for body in [0,64,4096]{let quote=owner.next_demand(body).unwrap();assert_eq!(owner.next_copy_byte_demand().unwrap(),owner.next_demand(0).unwrap().copy_bytes);assert_eq!(owner.next_capacity_byte_demand(body).unwrap(),quote.capacity_bytes);assert_eq!(owner.next_release_byte_demand().unwrap(),owner.next_demand(0).unwrap().release_bytes);}
  if owner.terminal_is_empty(){break}
  turns+=1;assert!(turns<1024);stepped(&mut owner,grant);
 }
 assert!(turns>2);
}

#[test]
fn controlled_terminal_ticket_has_an_explicit_native_header_release(){
 let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut o=ControlledRetirement::new(1u8).unwrap();while !o.terminal_is_empty(){stepped(&mut o,g);}
 let t=Box::new(o);assert_eq!(crate::factory_ticket_demands(&t,0).unwrap().release_bytes,size_of_val(t.as_ref()));
}

#[test]
fn original_controlled_cold_paged_list_releases_exactly_its_physical_backing(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/❄️cold-root.json")).unwrap();
 let wide=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let texts=|count:usize|{let mut list=PagedList::<String,{usize::MAX}>::with_page_items(4);for _ in 0..count{let mut text=String::with_capacity(8);text.push_str(law["text"].as_str().unwrap());list.try_push(text).unwrap();}list};
 let list=texts(law["pagedElements"].as_u64().unwrap() as usize);
 let quote=list.retirement_cold_bytes().unwrap();
 assert!(quote>list.allocated_bytes(),"the quote covers the pages and every element heap");
 let(mut owner,_)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::new(list).map_err(|(error,_)|error).unwrap());
 let(step,heap)=stepped(&mut owner,RetainedCloneGrant{maximum_release_bytes:quote,..wide});
 assert_eq!(step.progress(),RetainedCloneProgress{copied_items:1,released_bytes:quote,..Default::default()});
 assert_eq!(heap,(0,quote));
 assert!(owner.terminal_is_empty());
 let warm=texts(law["warmElements"].as_u64().unwrap() as usize);
 assert_eq!(warm.retirement_cold_bytes(),None);
 let mut ladder=ControlledRetirement::new(warm).map_err(|(error,_)|error).unwrap();
 let mut turns=0;while !ladder.terminal_is_empty(){turns+=1;assert!(turns<4096);stepped(&mut ladder,wide);}
}
/// ❄️ LAW: the cold decision depends on the owner alone, never on the body or the grant: at every body the demand and its work are identical, cold exactly when the quote is within the release ceiling, the step does exactly what was quoted and the heap equals the receipt.
#[test]
fn original_controlled_cold_quote_is_body_independent_and_the_step_agrees_with_it(){
 let ceiling=semio_framework_value_retirement::retirement::COLD_RELEASE_CEILING_BYTES;
 let build=|count:usize|(0..count).map(|_|String::with_capacity(8000)).collect::<Vec<String>>();
 for(count,cold)in [(3usize,true),(12,false)]{
  let quote=build(count).retirement_cold_bytes().unwrap();
  assert_eq!(quote<=ceiling,cold,"fixture of {count} texts quotes {quote} against the ceiling {ceiling}");
  assert!(if cold{quote>2000}else{quote<(1<<20)},"fixture of {count} texts quotes {quote}");
  let mut reference=None;
  for body in [0usize,1,quote-1,quote,ceiling,65536,1<<20]{
   let mut owner=ControlledRetirement::new(build(count)).map_err(|(error,_)|error).unwrap();
   let demand=owner.next_demand(body).unwrap();let work=owner.next_computational_work(body).unwrap();
   assert_eq!(*reference.get_or_insert((demand,work)),(demand,work),"demand and work at body {body} for {count} texts");
   assert_eq!(demand.release_bytes==quote&&demand.depth==1&&demand.copy_bytes==0,cold,"cold quote shape at body {body} for {count} texts");
   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   let(outcome,heap)=drove(grant,|effect|owner.step(body,effect));
   let step=outcome.result.unwrap();
   assert!(step.progress().fits(grant),"step fits the quoted grant at body {body} for {count} texts");
   assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap,"heap equals receipt at body {body} for {count} texts");
   assert_eq!(owner.terminal_is_empty(),cold,"one item retires the owner exactly when the quote was cold at body {body} for {count} texts");
   if cold{assert_eq!(step.progress(),RetainedCloneProgress{copied_items:1,released_bytes:quote,..Default::default()});assert_eq!(heap,(0,quote));assert_eq!(outcome.work as u64,work);}
   else{assert!(step.progress().released_bytes<quote,"a page-wise step never releases the whole quote at body {body}");let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<4096);let wide=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body.max(1<<12),maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};let(outcome,_)=drove(wide,|effect|owner.step(body.max(1<<12),effect));assert!(outcome.result.unwrap().progress().released_bytes<quote);}}
  }
 }
}
#[test]
fn original_controlled_cold_original_retires_in_one_item_and_releases_exactly_its_quote(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/❄️cold-root.json")).unwrap();
 let texts=|count:usize|(0..count).map(|index|{let mut text=String::with_capacity(8+index);text.push_str(law["text"].as_str().unwrap());text}).collect::<Vec<String>>();
 let wide=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let cold=texts(law["coldElements"].as_u64().unwrap() as usize);
 let quote=cold.retirement_cold_bytes().unwrap();
 let(mut owner,_)=crate::allocation_testing::observe_retirement_allocations(||ControlledRetirement::new(cold).map_err(|(error,_)|error).unwrap());
 let(step,heap)=stepped(&mut owner,RetainedCloneGrant{maximum_release_bytes:quote,..wide});
 assert_eq!(step.progress(),RetainedCloneProgress{copied_items:1,released_bytes:quote,..Default::default()});
 assert_eq!(heap,(0,quote));
 assert!(owner.terminal_is_empty());
 let(_,heap)=crate::allocation_testing::observe_retirement_allocations(||drop(owner));assert_eq!(heap,(0,0));
 let unfunded=texts(law["coldElements"].as_u64().unwrap() as usize);
 let mut owner=ControlledRetirement::new(unfunded).map_err(|(error,_)|error).unwrap();
 assert_eq!(owner.next_demand(4096).unwrap().release_bytes,quote);
 let(step,heap)=stepped(&mut owner,RetainedCloneGrant{maximum_release_bytes:quote-1,..wide});
 assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));assert!(!owner.terminal_is_empty());
 let(step,_)=stepped(&mut owner,RetainedCloneGrant{maximum_release_bytes:quote,..wide});
 assert_eq!(step.progress().released_bytes,quote);assert!(owner.terminal_is_empty());
 let warm=texts(law["warmElements"].as_u64().unwrap() as usize);
 assert_eq!(warm.retirement_cold_bytes(),None);
 let mut owner=ControlledRetirement::new(warm).map_err(|(error,_)|error).unwrap();
 let(step,_)=stepped(&mut owner,wide);
 assert_ne!(step.progress().retained_capacity_bytes,0,"a collection longer than the cold walk takes the ladder");
 let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<4096);stepped(&mut owner,wide);}
}

/// 🍰️ A large owned snapshot of drop-owning elements retires in size over slice steps, never in several steps per element: the grant moves one item per step, so a per-element ladder would need a turn per element for a document-scaled snapshot (the thesis close did not finish in 16 384 turns).
fn drained_steps<T:RetireOwned>(value:T,elements:usize,slice:usize,grant:RetainedCloneGrant)->usize{
 let mut owner=ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();
 let mut steps=0usize;
 while !owner.terminal_is_empty(){steps+=1;let(step,_)=stepped(&mut owner,grant);assert!(step.progress().fits(grant));if step.progress()==Default::default(){let quote=owner.next_demand(grant.maximum_copy_bytes).unwrap();panic!("retirement of {elements} elements stalled after {steps} steps: next quote {quote:?} is not admitted by {grant:?}")}assert!(steps<=elements,"retirement needs more than one step per element ({steps} steps for {elements} elements)")}
 assert!(steps<=2*elements.div_ceil(slice)+8,"retirement of {elements} elements took {steps} steps against {} slices",elements.div_ceil(slice));
 steps
}
#[test]
fn original_controlled_large_owned_snapshot_retires_within_a_size_proportional_step_bound(){
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<30,maximum_depth:128};
 let element=|index:usize|(format!("operator-{index}"),vec![index as u32;index%5]);
 let slice=((32768-size_of::<usize>())/size_of::<(String,Vec<u32>)>()).min(semio_framework_value_retirement::retirement::COLD_SLICE_ELEMENTS);
 let small=drained_steps((0..4096).map(element).collect::<Vec<_>>(),4096,slice,grant);
 let large=drained_steps((0..65536).map(element).collect::<Vec<_>>(),65536,slice,grant);
 assert!(large<=small*16+16,"sixteen times the elements took {large} steps against {small}: the bound is not linear in size over slice");
 drained_steps((0..65536).map(element).collect::<std::collections::VecDeque<_>>(),65536,slice,grant);
}
/// 🧱️ A backing far above the per-turn release grant is quoted as exactly one terminal release of its whole capacity, so a grant that cannot cover it is observable from the quote, and a grant sized for it retires the snapshot in slices: releasing a contiguous backing in chunks is not possible without a physical reallocation, which the allocation ledger prices as a birth.
#[test]
fn original_controlled_backing_above_the_release_grant_is_quoted_whole_and_retires_under_a_covering_grant(){
 let element=|index:usize|(format!("operator-{index}"),vec![index as u32;index%5]);
 let covering=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<30,maximum_depth:128};
 drained_steps((0..262144).map(element).collect::<Vec<_>>(),262144,682,covering);
}

/// ✂️ A full page is detached and released in separate page-sized turns.
#[test]
fn original_controlled_full_page_release_fits_one_page_turn(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/page-release.json")).unwrap();
 let page=law["pageBytes"].as_u64().unwrap() as usize;
 let mut list=PagedList::<u8,{usize::MAX}>::default();
 for index in 0..law["items"].as_u64().unwrap() as u8{list.try_push(index).unwrap();}
 let mut owner=ControlledRetirement::new(Ladder(list)).map_err(|(error,_)|error).unwrap();
 let(mut largest,mut turns,mut released)=(0usize,0usize,0usize);
 while !owner.terminal_is_empty(){
  turns+=1;assert!(turns<64);
  let demand=owner.next_demand(page).unwrap();
  assert!(demand.copy_bytes+demand.capacity_bytes+demand.release_bytes<=page,"quote {demand:?} exceeds one page-sized turn");
  assert_eq!(owner.next_release_byte_demand().unwrap(),owner.next_demand(0).unwrap().release_bytes);
  largest=largest.max(demand.release_bytes);
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  if demand.release_bytes==page{let denied=RetainedCloneGrant{maximum_release_bytes:page-1,..grant};let(outcome,heap)=drove(denied,|effect|owner.step(page,effect));assert_eq!(outcome.result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));assert_eq!(owner.next_demand(page).unwrap(),demand);}
  let(outcome,heap)=drove(grant,|effect|owner.step(page,effect));
  let step=outcome.result.unwrap();
  assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);
  released+=step.progress().released_bytes;
 }
 assert_eq!(largest,page);assert!(released>=page);
}

const BODY:usize=65536;
fn quoted_grant(demand:crate::RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:BODY.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}

#[test]
fn original_controlled_multibyte_release_drains_under_the_single_body_quote(){
    let text="雪".repeat(5);let bytes=text.len();let mut owner=ControlledRetirement::new(Ladder(text)).map_err(|(error,_)|error).unwrap();
    let(mut released,mut turns)=(0usize,0usize);
    while !owner.terminal_is_empty(){turns+=1;assert!(turns<1024,"multi-byte release stalled");let grant=quoted_grant(owner.next_demand(BODY).unwrap());let(outcome,_)=drove(grant,|effect|owner.step(BODY,effect));let step=outcome.result.expect("the exact body quote always progresses");assert_ne!(step.progress(),Default::default(),"an exact quote at the stepped body never returns empty progress");released+=step.progress().released_bytes;}
    assert!(released>=bytes,"the multi-byte text releases at least its own octets");
}

#[test]
fn original_controlled_repeated_insufficient_grant_faults_instead_of_livelocking(){
    let mut owner=ControlledRetirement::new(Ladder("雪".repeat(5))).map_err(|(error,_)|error).unwrap();let mut turns=0;
    loop{
        turns+=1;assert!(turns<1024,"no step quoted a release");assert!(!owner.terminal_is_empty());
        let demand=owner.next_demand(BODY).unwrap();let grant=quoted_grant(demand);
        if demand.release_bytes==0{let(outcome,_)=drove(grant,|effect|owner.step(BODY,effect));outcome.result.expect("exact quote progresses");continue}
        let short=RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant};
        let mut fault=None;for _ in 0..300{let(turn,_)=drove(short,|effect|owner.step(BODY,effect));match turn.result{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>{fault=Some(error);break}}}
        let error=fault.expect("the repeated insufficient grant must fault").into_value_error();
        let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/denial-scope.json")).unwrap();
        assert_eq!(error.scope(),law["physicalScope"].as_str());assert!(error.to_string().contains("same insufficient grant"));
        let(third,_)=drove(grant,|effect|owner.step(BODY,effect));assert_ne!(third.result.expect("the exact quote still progresses after the fault").progress(),Default::default());
        break;
    }
    while !owner.terminal_is_empty(){turns+=1;assert!(turns<4096);let grant=quoted_grant(owner.next_demand(BODY).unwrap());let(outcome,_)=drove(grant,|effect|owner.step(BODY,effect));outcome.result.expect("exact quote progresses");}
}

#[derive(semio_framework_value_derive::RetireOwned)]
#[value(crate = "semio_framework_value_retirement")]
struct DenialScopeFixture {
    value: String,
}

#[test]
fn original_controlled_repeated_work_denial_names_the_selected_scope() {
    let law: serde_json::Value =
        serde_json::from_str(include_str!("🧫️fixtures/denial-scope.json")).unwrap();
    let body = law["bodyBytes"].as_u64().unwrap() as usize;
    let repeat_limit = law["repeatLimit"].as_u64().unwrap();
    let source = law["source"].as_str().unwrap().to_owned();
    let mut owner = ControlledRetirement::new(Ladder(DenialScopeFixture { value: source }))
        .map_err(|(error, _)| error)
        .unwrap();
    let mut turns = 0;
    loop {
        turns += 1;
        assert!(turns < 1024, "no step quoted positive work");
        let grant = quoted_grant(owner.next_demand(body).unwrap());
        let work = owner.next_computational_work(body).unwrap();
        if work > 0 {
            let mut fault = None;
            for _ in 0..=repeat_limit {
                poll_drive::warm();
                let (turn, heap) = crate::observe_retirement_allocations(|| {
                    poll_drive::drive(grant, work - 1, |effect| owner.step(body, effect))
                });
                assert_eq!(heap, (0, 0));
                match turn.result {
                    Ok(step) => assert_eq!(step.progress(), Default::default()),
                    Err(error) => {
                        fault = Some(error.into_value_error());
                        break;
                    }
                }
            }
            assert_eq!(
                fault.expect("repeated work denial must fault").scope(),
                law["workScope"].as_str(),
            );
            let turn = poll_drive::drive(grant, work, |effect| owner.step(body, effect));
            assert_ne!(turn.result.unwrap().progress(), Default::default());
            break;
        }
        drove(grant, |effect| owner.step(body, effect)).0.result.unwrap();
    }
    while !owner.terminal_is_empty() {
        turns += 1;
        assert!(turns < 4096);
        let grant = quoted_grant(owner.next_demand(body).unwrap());
        drove(grant, |effect| owner.step(body, effect)).0.result.unwrap();
    }
}
