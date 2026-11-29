use super::*;
use crate::source_law_bank::{Bank,observed,settled,with_effect,CPU};
#[test]
fn source_constructor_records_actual_fixed_birth_and_keeps_one_bank_through_close(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let remaining:RetainedCloneGrant=serde_json::from_value(law["stock"].clone()).unwrap();
 let cpu=law["maximumCpuWork"].as_u64().unwrap();let mut allocation_actual=None;
 let oracle=std::sync::Arc::new(law["text"].as_str().unwrap().to_owned());
 let original=law["text"].as_str().unwrap().to_owned();let pointer=original.as_ptr();let input_bytes=original.capacity();let mut admission=RetainedCloneSource::admission_owned(original,());let d=admission.next_demand().unwrap();
 let g=RetainedCloneGrant{maximum_items:1,maximum_capacity_bytes:d.capacity_bytes,maximum_depth:d.depth,..Default::default()};
 for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{
  let(turn,heap)=observed(denied,cpu,&mut allocation_actual,|effect|admission.advance(effect));assert_eq!(turn.work,u128::from(law["expected"]["deniedCpu"].as_u64().unwrap()));assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(heap,(0,0));assert!(allocation_actual.is_none());assert_eq!(admission.original_authority().unwrap().as_ptr(),pointer);
 }
 let mut bank=Bank::from_stock(remaining,cpu);
 let(mut source,trace)=bank.source_traced(admission);
 let stages:Vec<u128>=law["birthStages"].as_array().unwrap().iter().map(|stage|u128::from(stage.as_u64().unwrap())).collect();assert_eq!(trace.works,stages);assert_eq!(trace.works.iter().sum::<u128>(),u128::from(law["expected"]["birthCpu"].as_u64().unwrap()));
 let(mut born,mut freed)=(trace.total.retained_capacity_bytes,trace.total.released_bytes);
 assert_eq!(source.borrow().get().as_ptr(),pointer);assert_eq!(source.borrow().get(),oracle.as_ref());
 for _ in 0..law["maximumTurns"].as_u64().unwrap(){
  if source.terminal_is_empty(){break}
  let d=source.next_close_demand(4096).unwrap();assert!(d.depth>=law["expected"]["liveCloseMinimumDepth"].as_u64().unwrap()as usize,"a live original wrapper must quote its own terminal header clear");
  let g=bank.grant(d);
  let(turn,heap)=bank.observe_eff(g,|effect|settled(source.close_step(effect.grant().maximum_copy_bytes,effect)),|step|step.progress());let p=turn.result.unwrap().progress();assert!(p.fits(g));assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));
  born+=p.retained_capacity_bytes;freed+=p.released_bytes;
 }
 assert!(source.terminal_is_empty());assert_eq!(input_bytes+born,freed);
 let turn=settled(with_effect(Default::default(),CPU,&mut None,|effect|source.close_step(4096,effect)).0);assert_eq!(turn.work,u128::from(law["expected"]["cachedCloseCpu"].as_u64().unwrap()));assert_eq!(turn.result.unwrap().progress(),Default::default());
 assert_eq!(allocation_testing::observe_retirement_allocations(||drop(source)).1,(0,0));
}

#[test]fn paid_binding_check_obeys_neutral_vectors(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/binding.json")).unwrap();
 fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
 fn source(value:u64)->RetainedCloneSource<u64>{Bank::new().source(RetainedCloneSource::admission_owned(value,())).0}
 for row in rows.as_array().unwrap(){let mut left=source(1);let mut foreign=source(2);let mut binding=None;if row["bound"].as_bool().unwrap(){let turn=with_effect(grant(RetirementDemand{copy_bytes:RetainedCloneBinding::alias_copy_bytes(),depth:1,..Default::default()}),CPU,&mut None,|effect|left.borrow().bind(&mut binding,effect)).0;turn.result.unwrap();}
  let target=if row["matching"].as_bool().unwrap(){left.borrow()}else{foreign.borrow()};let mut g=grant(RetirementDemand{depth:1,..Default::default()});if !row["physical"].as_bool().unwrap(){g.maximum_items=0}let turn=with_effect(g,row["work"].as_u64().unwrap(),&mut None,|effect|target.check_binding_paid(&binding,effect)).0;assert_eq!(turn.work,u128::from(row["reported"].as_u64().unwrap()));let outcome=match turn.result{Err(_)=>"mismatch",Ok(None)=>"denied",Ok(Some(false))=>"unbound",Ok(Some(true))=>"matched"};assert_eq!(outcome,row["outcome"].as_str().unwrap());
  for _ in 0..10000{if binding.is_none(){break}let d=RetainedCloneBinding::close_demand(&binding,4096).unwrap();settled(with_effect(grant(d),CPU,&mut None,|effect|RetainedCloneBinding::close_one(&mut binding,effect.grant().maximum_copy_bytes,effect)).0).result.unwrap();}assert!(binding.is_none(),"binding close stalled");for s in [&mut left,&mut foreign]{for _ in 0..10000{if s.terminal_is_empty(){break}let d=s.next_close_demand(4096).unwrap();settled(with_effect(grant(d),CPU,&mut None,|effect|s.close_step(effect.grant().maximum_copy_bytes,effect)).0).result.unwrap();}assert!(s.terminal_is_empty(),"source close stalled");}
 }
}

#[test]fn paid_projection_obeys_neutral_vectors(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/projection.json")).unwrap();
 assert!(RetainedCloneRef::<(u64,u64)>::projection_work_demand(u64::MAX).is_err());
 fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
 for row in rows.as_array().unwrap(){let mut source=Bank::new().source(RetainedCloneSource::admission_owned((3u64,7u64),())).0;let d=RetainedCloneRef::<(u64,u64)>::projection_demand::<u64>();assert_eq!(RetainedCloneRef::<(u64,u64)>::projection_work_demand(1).unwrap(),6);let mut g=grant(d);if !row["physical"].as_bool().unwrap(){g.maximum_items=0}let calls=std::cell::Cell::new(0);let fails=row["fails"].as_bool().unwrap();let turn=source.borrow().project_paid(2,1,row["work"].as_u64().unwrap(),g,|value|{calls.set(calls.get()+1);RetainedWorkOutcome{result:if fails{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fixture refusal"))}else{Ok(&value.1)},work:1}});assert_eq!(turn.work,u128::from(row["reported"].as_u64().unwrap()));let outcome=match turn.result{Err(_)=>"failure",Ok(None)=>"denied",Ok(Some((value,progress)))=>{assert_eq!(*value.get(),7);assert_eq!(progress.copied_bytes,d.copy_bytes);assert_eq!(progress.copied_items,row["copiedItems"].as_u64().unwrap()as usize);assert!(progress.fits(g));"projected"}};assert_eq!(outcome,row["outcome"].as_str().unwrap());assert_eq!(calls.get(),usize::from(outcome!="denied"));for _ in 0..10000{if source.terminal_is_empty(){break}let d=source.next_close_demand(4096).unwrap();settled(with_effect(grant(d),CPU,&mut None,|effect|source.close_step(effect.grant().maximum_copy_bytes,effect)).0).result.unwrap();}assert!(source.terminal_is_empty(),"source close stalled");}
}
