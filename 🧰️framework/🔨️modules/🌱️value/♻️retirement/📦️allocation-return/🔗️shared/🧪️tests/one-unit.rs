//! 🧪 One-unit shared publication retains the same Arc and payload through every cancellation cut.
use super::*;
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet,RetainedWorkPoll};
use std::sync::atomic::{AtomicUsize,Ordering};

fn turn(d:RetirementDemand,short:bool,run:impl FnOnce(&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome)->RetainedWorkOutcome{
 let mut grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
 if short {grant.maximum_copy_bytes=grant.maximum_copy_bytes.saturating_sub(1);}
 let mut bank=EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:8},64));
 let ((poll,marker),heap)=observe(||bank.run(grant,1,|effect|RetainedWorkPoll::Complete(run(effect))));
 let RetainedWorkPoll::Complete(outcome)=poll else{panic!("one-unit publication unexpectedly pending")};
 assert!(outcome.work<=1);assert_eq!(marker,None);assert_eq!(heap,(0,0));bank.take_admitted();outcome
}
struct Probe{drops:Arc<AtomicUsize>,text:String}
impl Drop for Probe{fn drop(&mut self){self.drops.fetch_add(1,Ordering::SeqCst);}}
#[test]
fn one_unit_publication_returns_exact_owners_on_each_cancellation_cut(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("one-unit.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let cut=row["phase"].as_u64().unwrap() as usize;
  let drops=Arc::new(AtomicUsize::new(0));
  let mut input=Some(Probe{drops:Arc::clone(&drops),text:"publication oracle".into()});
  let text_ptr=input.as_ref().unwrap().text.as_ptr();
  let mut source=Some(Arc::<Probe>::new_uninit());let arc_ptr=Arc::as_ptr(source.as_ref().unwrap());
  let mut state=None;let mut output=None;
  let demand=shared_publication_start_demand::<Probe>().unwrap();
  assert_eq!(turn(demand,true,|effect|shared_publication_start(&mut source,&mut input,&mut state,effect)).work,0);
  assert!(source.is_some()&&input.is_some());
  assert_eq!(turn(demand,false,|effect|shared_publication_start(&mut source,&mut input,&mut state,effect)).work,1);
  let mut state=state.unwrap();
  for _ in 0..cut {
   let demand=state.next_demand().unwrap();
   assert_eq!(turn(demand,true,|effect|state.advance(&mut output,effect)).work,0);
   assert_eq!(turn(demand,false,|effect|state.advance(&mut output,effect)).work,1);
   assert_eq!(drops.load(Ordering::SeqCst),0);
  }
  if cut<3{
   while !state.is_empty(){
    let demand=state.cancel_demand().unwrap();
    assert_eq!(turn(demand,true,|effect|state.cancel(&mut source,&mut input,effect)).work,0);
    assert_eq!(turn(demand,false,|effect|state.cancel(&mut source,&mut input,effect)).work,1);
   }
   assert_eq!(Arc::as_ptr(source.as_ref().unwrap()),arc_ptr);
   assert_eq!(input.as_ref().unwrap().text.as_ptr(),text_ptr);
   assert!(output.is_none());drop(source.take());drop(input.take());
  }else{
   let value=output.take().unwrap();assert_eq!(Arc::as_ptr(&value).cast::<MaybeUninit<Probe>>(),arc_ptr);
   assert_eq!(value.text.as_ptr(),text_ptr);drop(value);
  }
  assert_eq!(drops.load(Ordering::SeqCst),1);
 }
}

#[test]
fn publication_waits_for_existing_shared_or_weak_alias_before_proving_uniqueness(){
 for use_weak in [false,true]{
  let mut source=Some(Arc::<u64>::new_uninit());
  let foreign=if use_weak{None}else{Some(Arc::clone(source.as_ref().unwrap()))};
  let weak=if use_weak{Some(Arc::downgrade(source.as_ref().unwrap()))}else{None};
  let mut input=Some(7);let mut state=None;let mut output=None;
  let demand=shared_publication_start_demand::<u64>().unwrap();turn(demand,false,|e|shared_publication_start(&mut source,&mut input,&mut state,e)).result.unwrap();
  let mut state=state.unwrap();let demand=state.next_demand().unwrap();
  assert_eq!(turn(demand,false,|e|state.advance(&mut output,e)).work,1);
  assert_eq!(state.next_demand().unwrap(),demand);drop(foreign);drop(weak);
  while !state.is_empty(){let demand=state.next_demand().unwrap();turn(demand,false,|e|state.advance(&mut output,e)).result.unwrap();}
  assert_eq!(**output.as_ref().unwrap(),7);
 }
}
