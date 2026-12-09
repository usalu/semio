use super::*;
use crate::schema::IdmlPart;
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementPollExit,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneStep}};
use semio_framework_value_clone_source_testing::{FixtureSource,drive};
use semio_os_kernel::RetainedFlight as Flight;
const WORK:u64=4096;
const UNITS:u64=1<<20;
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn underfunded(d:RetirementDemand)->Vec<RetainedCloneGrant>{let g=grant(d);let mut rows=vec![RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_depth:0,..g}];if d.copy_bytes!=0{rows.push(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g});}if d.capacity_bytes!=0{rows.push(RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g});}if d.release_bytes!=0{rows.push(RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..g});}rows}
fn source<T:semio_framework_value::retirement::RetireOwned+Sync+'static>(value:T)->FixtureSource<T>{FixtureSource::from_owner(value)}
macro_rules! charge{($effect:expr,$start:expr,$work:expr)=>{{let done=$effect.performed_since($start).unwrap();if $work>done{assert!($effect.performed(u64::try_from($work-done).unwrap()).unwrap());}}}}
fn at<T,E>(g:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<T,E>)->RetainedWorkPoll<T,E>{drive::with_bank(|bank|{let(poll,_)=bank.run(g,UNITS,call);let _=bank.take_admitted();poll})}
fn go<T>(g:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>,&mut u128)->Result<T,ValueError>)->Result<T,ValueError>{match at(g,|effect|{let start=effect.performed_boundary();let mut work=0u128;let result=call(effect,&mut work);charge!(effect,start,work);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work})}){RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>panic!("original admission fixture turn cannot suspend")}}
fn shut(owner:&mut RetainedIdmlAdmission,g:RetainedCloneGrant)->RetainedCloneStep{let mut flight=Flight::default();let mut recover=false;drive::drive(g,UNITS,|effect|{let start=effect.performed_boundary();let mut work=0u128;let closed=owner.close_step(4096,effect,&mut flight,recover,&mut work);charge!(effect,start,work);match closed{Ok(step)=>{recover=false;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(step),work})},Err(RetirementPollExit::Pending(_))=>{recover=true;RetainedWorkPoll::Pending{work}},Err(RetirementPollExit::Failed(failure))=>{recover=false;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(failure),work})}}}).result.unwrap_or_else(|failure|panic!("original admission close failed: {failure:?}"))}
fn close(owner:&mut RetainedIdmlAdmission){owner.begin_close();for _ in 0..100000{if owner.terminal_is_empty(){return;}let demand=owner.close_demand(4096).unwrap();for g in underfunded(demand){assert!(shut(owner,g).progress().fits(g));}shut(owner,grant(demand));}panic!("original admission close stalled");}
#[test]
fn genuine_original_admission_has_no_underfunded_work_and_closes_every_frontier(){
    let corpus:serde_json::Value=serde_json::from_str(include_str!("../../🧪️fixtures/🔣️.json")).unwrap();
    let lifecycle:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap(){
        let snapshot=IdmlSnapshot{schema:"stdio.idml".into(),dom_version:row["version"].as_str().unwrap().into(),parts:row["parts"].as_array().unwrap().iter().map(|row|{let text=row[1].as_str().unwrap();IdmlPart{path:row[0].as_str().unwrap().into(),bytes:if text=="$mime"{crate::PACKAGE_MIME.as_bytes().into()}else{text.as_bytes().into()}}}).collect()};
        let before=snapshot.clone();let mut original=source(snapshot);let mut owner=RetainedIdmlAdmission::new();let mut turns=0;
        loop{let demand=owner.demand(original.borrow(),4096,WORK).unwrap();for g in underfunded(demand){assert_eq!(go(g,|e,w|owner.advance(original.borrow(),4096,WORK,e,w)).unwrap().progress(),Default::default());}let step=go(grant(demand),|e,w|owner.advance(original.borrow(),4096,WORK,e,w)).unwrap();assert_eq!(original.borrow().get(),&before);turns+=1;assert!(turns<100000);if let RetainedIdmlAdmissionAdvance::Ready(_,valid)=step{assert_eq!(valid,row["valid"].as_bool().unwrap(),"{}",row["id"]);if valid{assert!(owner.version().is_some());}else{assert!(owner.refusal().is_some());}break;}}
        close(&mut owner);
        for cut in lifecycle["cancellationCuts"].as_array().unwrap(){let mut owner=RetainedIdmlAdmission::new();for _ in 0..cut.as_u64().unwrap(){let d=owner.demand(original.borrow(),4096,WORK).unwrap();if matches!(go(grant(d),|e,w|owner.advance(original.borrow(),4096,WORK,e,w)).unwrap(),RetainedIdmlAdmissionAdvance::Ready(..)){break;}}close(&mut owner);assert_eq!(original.borrow().get(),&before);}
        drop(original);
    }
}

#[test]
fn replacement_admission_keeps_both_genuine_original_issuers_live(){
    let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🔣️.json")).unwrap();
    for row in corpus["replacements"].as_array().unwrap(){
        let snapshot=IdmlSnapshot{schema:"stdio.idml".into(),dom_version:"8.0".into(),parts:vec![IdmlPart{path:"mimetype".into(),bytes:crate::PACKAGE_MIME.as_bytes().into()},IdmlPart{path:"designmap.xml".into(),bytes:b"<Document DOMVersion=\"8.0\"/>".into()}]};let saved=snapshot.clone();let mut original=source(snapshot);let bytes=row["bytes"].as_str().unwrap().as_bytes().to_vec();let saved_bytes=bytes.clone();let mut replacement=source(bytes);let mut owner=RetainedIdmlAdmission::replacement(row["index"].as_u64().unwrap() as usize);
        loop{let d=owner.replacement_demand(original.borrow(),replacement.borrow(),4096,WORK).unwrap();for g in underfunded(d){assert_eq!(go(g,|e,w|owner.advance_replacement(original.borrow(),replacement.borrow(),4096,WORK,e,w)).unwrap().progress(),Default::default());}if let RetainedIdmlAdmissionAdvance::Ready(_,valid)=go(grant(d),|e,w|owner.advance_replacement(original.borrow(),replacement.borrow(),4096,WORK,e,w)).unwrap(){assert_eq!(valid,row["valid"].as_bool().unwrap());break;}}
        assert_eq!(original.borrow().get(),&saved);assert_eq!(replacement.borrow().get(),&saved_bytes);
        if row["valid"].as_bool().unwrap(){let mut base=RetainedIdmlAdmission::new();loop{let d=base.demand(original.borrow(),4096,WORK).unwrap();if matches!(go(grant(d),|e,w|base.advance(original.borrow(),4096,WORK,e,w)).unwrap(),RetainedIdmlAdmissionAdvance::Ready(_,true)){break;}}
            let mut cursor=crate::io::admission::change::IdmlChangeCursor::new();let mut events=Vec::new();{let base_source=base.admitted_source(original.borrow(),None).unwrap();let next_source=owner.admitted_source(original.borrow(),Some(replacement.borrow())).unwrap();loop{let step=cursor.advance(base_source,next_source,base.admitted_index().unwrap(),owner.admitted_index().unwrap(),1);assert!(step.work<=1);assert!(step.error.is_none());if let Some(event)=step.event{events.push(match event{crate::io::admission::change::IdmlChangeEvent::Version=>serde_json::json!({"kind":"version"}),crate::io::admission::change::IdmlChangeEvent::Part{next,before}=>serde_json::json!({"kind":"part","next":next,"before":before}),_=>panic!("unexpected replacement change")});}if step.done{break;}}}assert_eq!(serde_json::Value::Array(events),row["events"]);cursor.close();close(&mut base);}
        close(&mut owner);drop(replacement);drop(original);
    }
}
