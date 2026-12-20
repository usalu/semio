use super::*;
use semio_framework_test_fixtures::fixture_text;
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn adv(h:&mut Harness,o:&mut RetainedDiagnosticPreparation<2>,t:[RetainedCloneRef<'_,String>;2],body:usize,g:RetainedCloneGrant)->Recorded{h.turn(g,4096,&mut|e,r,rec|if rec{o.recover_advance_into(t,body,4096,e,r)}else{o.advance_into(t,body,4096,e,r)})}
fn shut(h:&mut Harness,o:&mut RetainedDiagnosticPreparation<2>,g:RetainedCloneGrant)->Recorded{let units=o.close_work_demand(4096).unwrap();h.turn(g,units,&mut|e,r,rec|if rec{o.recover_close_into(4096,e,r)}else{o.close_into(4096,e,r)})}
fn close(h:&mut Harness,owner:&mut RetainedDiagnosticPreparation<2>){owner.begin_close();let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<4000);let quote=grant(owner.close_demand(4096).unwrap());let turn=shut(h,owner,quote);let step=turn.result.unwrap();assert!(step.progress().fits(quote));assert_eq!(turn.heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}}
fn text(value:&serde_json::Value)->String{match value.as_str(){Some(text)=>text.to_owned(),None=>value["pattern"].as_str().unwrap().repeat(value["repeat"].as_u64().unwrap() as usize)}}
fn parts(case:&serde_json::Value)->Vec<RetainedDiagnosticPart>{(case["parts"].as_array().unwrap().iter().map(|part|match part["text"].as_str(){Some(text)=>RetainedDiagnosticPart::Text(Box::leak(text.to_owned().into_boxed_str())),None=>RetainedDiagnosticPart::Target(part["target"].as_u64().unwrap() as usize)}).collect::<Vec<_>>())}
fn formatted(name:&str,ids:&[String])->String{let(a,b)=(&ids[0],&ids[1]);match name{"id-in-front"=>format!("{a} is missing"),"id-in-the-middle"|"empty-id"|"multi-byte-id"|"id-longer-than-one-page"=>format!("Entity \"{a}\" not found"),"id-twice"=>format!("{a} duplicates {a}"),"two-ids"=>format!("Bind {b} to {a}"),"empty-edges"=>format!("{a}{b}"),"static-single-part"=>format!("The addressed entity is missing."),"exact-byte-bound"=>a.clone(),_=>panic!("declared message parts shape")}}
fn targets(source:&RetainedCloneSource<Vec<String>>)->[RetainedCloneRef<'_,String>;2]{[source.borrow().project(0,|rows|&rows[0]),source.borrow().project(1,|rows|&rows[1])]}
fn prepared<'a>(h:&mut Harness,case:&serde_json::Value,ids:&[String])->(RetainedCloneSource<Vec<String>>,RetainedDiagnosticPreparation<2>){let source=h.source(ids.to_vec());let mut owner=RetainedDiagnosticPreparation::<2>::default();owner.start(RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&parts(case)),grant(RetainedDiagnosticPreparation::<2>::start_demand())).unwrap();(source,owner)}
/// 🧩️ Message parts equal format! for every shape, deny every one-short grant, bound the work per turn and close at every turn.
#[test]
fn original_diagnostic_message_parts_equal_format_and_close_at_every_turn(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../⚠️diagnostic/🧪️tests/🧩️parts/🧫️fixtures/🔣️.json")).unwrap();let bound=law["workBoundPerTurn"].as_u64().unwrap();
 for case in law["cases"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();let body=case["body"].as_u64().unwrap() as usize;let ids:Vec<String>=case["ids"].as_array().unwrap().iter().map(text).collect();
  let mut h=Harness::new();let(source,mut owner)=prepared(&mut h,case,&ids);let mut turns=0;
  loop{turns+=1;assert!(turns<4000,"{name}");let quote=owner.demand(targets(&source),body,4096).unwrap();
   for denied in [RetainedCloneGrant{maximum_items:0,..grant(quote)},RetainedCloneGrant{maximum_copy_bytes:quote.copy_bytes.saturating_sub(1),..grant(quote)},RetainedCloneGrant{maximum_capacity_bytes:quote.capacity_bytes.saturating_sub(1),..grant(quote)},RetainedCloneGrant{maximum_depth:quote.depth.saturating_sub(1),..grant(quote)}]{if denied==grant(quote){continue}let turn=adv(&mut h,&mut owner,targets(&source),body,denied);assert_eq!(turn.heap,(0,0),"{name}");assert_eq!(turn.result.unwrap().progress(),Default::default(),"{name}");}
   let turn=adv(&mut h,&mut owner,targets(&source),body,grant(quote));assert!(turn.work<=u128::from(bound),"{name}");let step=turn.result.unwrap();assert!(step.progress().fits(grant(quote)),"{name}");assert_eq!(turn.heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes),"{name}");if matches!(step,RetainedCloneStep::Complete(_)){break}}
  let take=grant(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()});let(rows,_)=owner.take(take).result.unwrap().unwrap();assert_eq!(rows[0].message,formatted(name,&ids),"{name}");assert_eq!(rows.len(),1);
  let mut ledger=MutationMessageLedgerRetirement::new(String::new(),rows);while !ledger.terminal_is_empty(){let quote=grant(RetirementDemand{copy_bytes:ledger.next_copy_byte_demand(),capacity_bytes:ledger.next_capacity_byte_demand(4096).unwrap(),release_bytes:ledger.next_release_byte_demand().unwrap(),depth:ledger.next_depth_demand().unwrap()});let(step,heap)=observe(||ledger.close_step(quote).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
  close(&mut h,&mut owner);h.close_source(source);
  for cut in 0..turns{let mut h=Harness::new();let(source,mut owner)=prepared(&mut h,case,&ids);for _ in 0..cut{let quote=grant(owner.demand(targets(&source),body,4096).unwrap());if matches!(adv(&mut h,&mut owner,targets(&source),body,quote).result.unwrap(),RetainedCloneStep::Complete(_)){break}}close(&mut h,&mut owner);h.close_source(source);}
 }
}
/// 🧩️ A message whose targets overflow the owned row bound is refused before any allocation, and a missing target is refused at start.
#[test]
fn original_diagnostic_message_parts_refuse_overflow_and_missing_targets(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../⚠️diagnostic/🧪️tests/🧩️parts/🧫️fixtures/🔣️.json")).unwrap();let long=text(&law["tooLong"]);
 let case=serde_json::json!({"parts":[{"target":0}]});let mut h=Harness::new();let(source,mut owner)=prepared(&mut h,&case,&[long,"unused".into()]);
 let mut refused=false;for _ in 0..4000{match owner.demand(targets(&source),4096,4096){Ok(quote)=>{adv(&mut h,&mut owner,targets(&source),4096,grant(quote)).result.unwrap();}Err(error)=>{assert_eq!(error.kind,semio_framework_value::ValueRefusalKind::OwnershipLimit);refused=true;break}}}
 assert!(refused);
 close(&mut h,&mut owner);h.close_source(source);
 let mut owner=RetainedDiagnosticPreparation::<2>::default();assert!(owner.start(RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[RetainedDiagnosticPart::Target(2)]),grant(RetainedDiagnosticPreparation::<2>::start_demand())).is_err());let mut h=Harness::new();close(&mut h,&mut owner);
}
