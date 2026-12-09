//! 🧪️ Original generation leases conserve physical backing under independent retirement grants.
use super::*;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedAllocationEffect,AuthoringWallet,OriginalRetirementPoll,RetainedWorkPoll,retirement::controlled::ControlledRetirement};
use crate::os_store as store;
use store::ErasedSnapshotRetirement;
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()}
fn root(value:&serde_json::Value)->GenerationPlayRoot{semio_framework_pack_json::from_json_str(&value.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
type Owner=ControlledRetirement<GenerationPlayRoot>;
fn retire(root:GenerationPlayRoot)->Owner{ControlledRetirement::new(root).unwrap_or_else(|(error,_)|panic!("generation retirement: {error}"))}
fn funded<R>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Option<R>{AuthoringWallet::new(grant,1<<24).run_invoked(grant,1<<12,operation).ok().flatten().map(|authored|authored.output)}
fn quoted_grant(owner:&Owner,baseline:usize)->RetainedCloneGrant{let demand=owner.next_demand(baseline).unwrap();RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:baseline.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
fn step(owner:&mut Owner,grant:RetainedCloneGrant)->Option<(OriginalRetirementPoll,(usize,usize))>{funded(grant,|effect|observe(||owner.step(grant.maximum_copy_bytes,effect)))}
fn progress_of(poll:OriginalRetirementPoll)->Option<RetainedCloneProgress>{match poll{RetainedWorkPoll::Complete(turn)=>turn.result.ok().map(|step|step.progress()),RetainedWorkPoll::Pending{..}=>Some(RetainedCloneProgress::default())}}
fn drain(mut owner:Owner,baseline:usize)->(usize,usize,usize){
 let(mut allocated,mut released,mut turns)=(0,0,0);
 for _ in 0..2_000_000{
  if owner.terminal_is_empty(){break}let grant=quoted_grant(&owner,baseline);
  for under in [Some(RetainedCloneGrant{maximum_items:0,..grant}),grant.maximum_depth.checked_sub(1).map(|depth|RetainedCloneGrant{maximum_depth:depth,..grant}),grant.maximum_capacity_bytes.checked_sub(1).map(|n|RetainedCloneGrant{maximum_capacity_bytes:n,..grant}),grant.maximum_release_bytes.checked_sub(1).map(|n|RetainedCloneGrant{maximum_release_bytes:n,..grant})].into_iter().flatten(){if let Some((poll,heap))=step(&mut owner,under){assert_eq!(heap,(0,0));if let Some(progress)=progress_of(poll){assert_eq!(progress,RetainedCloneProgress::default());}}assert_eq!(quoted_grant(&owner,baseline).maximum_depth,grant.maximum_depth);}
  if owner.terminal_is_empty(){break}let grant=quoted_grant(&owner,baseline);
  let(poll,heap)=step(&mut owner,grant).expect("quoted generation close funded");let progress=progress_of(poll).expect("quoted generation close completes");assert!(progress.fits(grant));assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));allocated+=heap.0;released+=heap.1;turns+=1;
 }
 assert!(owner.terminal_is_empty(),"original generation custody failed to close");drop(owner);(allocated,released,turns)
}
#[test]
fn generation_root_current_physical_final_owner_and_weak_backpressure(){
 let fixture=fixture();let policy:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/♻️retirement/🔣️.json")).unwrap();
 for baseline in policy["baselines"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()){
  let(root,construction)=observe(||root(&fixture["generation"]));let pointer=Arc::as_ptr(root.0.as_ref().unwrap());let weak=Arc::downgrade(root.0.as_ref().unwrap());let(copy,heap)=observe(||root.clone());assert_eq!(heap,(0,0));assert!(root.same_allocation(&copy));assert_eq!(semio_framework_pack_json::to_json_string(&root),semio_framework_pack_json::to_json_string(&copy));
  let mut first=retire(root);let original=quoted_grant(&first,baseline as usize);let(poll,heap)=step(&mut first,original).expect("first alias close funded");assert_eq!(progress_of(poll).unwrap(),Default::default());assert_eq!(heap,(0,0));assert_eq!(Arc::as_ptr(&weak.upgrade().unwrap()),pointer);drop(weak);
  let(first_birth,first_release,_)=drain(first,baseline as usize);assert_eq!((first_birth,first_release),(0,0));assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&copy)).unwrap(),fixture["generation"]);
  let last=retire(copy);let(born,released,turns)=drain(last,baseline as usize);assert_eq!(construction.0+born,construction.1+released);
 }
}
#[test]
fn generation_values_ranked_source_shares_payload_and_retires_every_alias_order(){
 let fixture=fixture();let policy=&fixture["rankedValues"];let expected:Vec<String>=serde_json::from_value(policy["expectedKeys"].clone()).unwrap();
 for order in policy["aliasReleaseOrders"].as_array().unwrap(){
  let(roots,construction)=observe(||{let values:crate::PlaybookValues=policy["entries"].as_array().unwrap().iter().map(|entry|(entry[0].as_str().unwrap().to_owned(),entry[1].clone().into())).collect();let shared=values.clone();for(index,key)in expected.iter().enumerate(){let a=values.entry_at_rank(index).unwrap();let b=shared.entry_at_rank(index).unwrap();assert_eq!(a.0,key);assert!(std::ptr::eq(a.0,b.0));assert!(std::ptr::eq(a.1,b.1));}let root=GenerationPlayRoot::from(GenerationPlayState{generations:vec![crate::FormGeneration{id:"ranked".into(),name:"Ranked".into(),values}],selected_generation_id:None,preview_text:None});let second=GenerationPlayRoot::from(GenerationPlayState{generations:vec![crate::FormGeneration{id:"ranked".into(),name:"Ranked".into(),values:shared}],selected_generation_id:None,preview_text:None});let third=root.clone();[Some(root),Some(second),Some(third)]});
  let mut roots=roots;let(mut born,mut released)=(0,0);for index in order.as_array().unwrap(){let close=retire(roots[index.as_u64().unwrap()as usize].take().unwrap());let(a,r,_)=drain(close,1);born+=a;released+=r;}assert_eq!(construction.0+born,construction.1+released);
 }
}
#[test]
fn generation_root_cold_builder_refuses_shared_mutation_without_cloning(){
 let mut root=GenerationPlayRoot::default();root.cold_builder_mut().unwrap().preview_text=Some("mutable cold builder".into());let shared=root.clone();assert_eq!(root.cold_builder_mut().unwrap_err(),"playbook.generation-root-shared");assert!(root.same_allocation(&shared));drain(retire(root),1);drain(retire(shared),1);
}
#[test]
fn generation_root_live_final_owner_and_unclosed_cursor_reject_drop_without_double_panic(){
 let fixture=fixture();assert!(std::panic::catch_unwind(||drop(root(&fixture["generation"]))).is_err());assert!(std::panic::catch_unwind(||drop(root(&fixture["generation"]).into_retirement())).is_err());let root=root(&fixture["generation"]);assert!(std::thread::spawn(move||{let _retirement=root.into_retirement();panic!("primary generation lifecycle fault");}).join().is_err());
}
