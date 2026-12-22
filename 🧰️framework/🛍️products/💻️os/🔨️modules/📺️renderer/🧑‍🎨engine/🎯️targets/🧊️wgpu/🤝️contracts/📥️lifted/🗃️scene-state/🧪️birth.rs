//! 🧪️ The original effect pays each map birth, transfer and abandoned partial release.
use super::*;
use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn run(bank:&mut EffectBank,d:RetirementDemand,work:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>)->RetainedCloneProgress{
 let g=grant(d);let ((poll,marker),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(g,work,|effect|{let before=effect.performed_work();let result=f(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()-before})}));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("surface birth did not settle")};let progress=turn.result.unwrap().progress();if let Some(bytes)=marker{assert_eq!(bytes,heap.0)}else{assert_eq!(heap.0,0)}assert_eq!(bank.take_admitted(),if turn.work==0{None}else{Some(true)});bank.post(progress,g,heap);progress
}
#[test]
fn exact_map_birth_owns_no_credit_full_transfer_and_partial_close(){
 let cases:Vec<serde_json::Value>=serde_json::from_str(include_str!("🧪️birth.json")).unwrap();
 for row in cases {
  let stock=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:10_000_000,maximum_capacity_bytes:1_000_000,maximum_release_bytes:1_000_000,maximum_depth:16};let mut bank=EffectBank::new(Wallet::new(stock,1_000_000));let mut birth=AdmittedSurfaceMapBirth::<Box<u64>>::default();
  let(d,_)=birth.next_demand();assert_eq!(run(&mut bank,d,0,|effect|birth.advance(effect)),RetainedCloneProgress::default());assert!(birth.is_empty());
  for _ in 0..row["steps"].as_u64().unwrap(){if birth.is_ready(){break}let(d,w)=birth.next_demand();assert!(w>0);run(&mut bank,d,w,|effect|birth.advance(effect));}
  assert_eq!(birth.is_ready(),row["ready"].as_bool().unwrap(),"{}",row["name"]);
  if birth.is_ready(){let mut map=None;let(d,w)=AdmittedSurfaceMapBirth::<Box<u64>>::transfer_demand();run(&mut bank,d,w,|effect|birth.take(&mut map,effect).map(|p|RetainedCloneStep::Progress(p.unwrap_or_default())));assert!(birth.is_empty());let value=map.as_ref().unwrap();assert_eq!(value.len(),0);assert_eq!(value.slots.len(),SCENE_SURFACE_CAPACITY);assert!(value.slots.iter().all(Option::is_none));assert!(value.epochs.iter().all(|epoch|*epoch==0));assert!(value.order.iter().all(Option::is_none));let d=RetirementDemand{copy_bytes:size_of::<Option<AdmittedSurfaceMap<Box<u64>>>>(),release_bytes:size_of::<Slots<Box<u64>>>(),depth:1,..Default::default()};run(&mut bank,d,SCENE_SURFACE_CAPACITY as u64+1,|effect|{assert!(effect.performed(SCENE_SURFACE_CAPACITY as u64+1)?);drop(map.take());Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))});}
  while !birth.is_empty(){let d=birth.close_demand();run(&mut bank,d,1,|effect|birth.close_step(effect));}
 }
}
