//! 🧪️ schema tests (📊️progress): compiled against the `testkit` surface of the board crates.

use semio_os_infinite_board_schema::{DagComputingProgress, DagInputCursor, DagInputFacts, DagInputKind, decode_dag_computing_progress_json};
use semio_framework_test_fixtures::fixture_text;
use std::cell::Cell;
use semio_framework_value::ErasedSnapshotRetirement;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
use semio_framework_value::retained_clone::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll};
use semio_framework_value::ValueError;
use semio_framework_value_control_contract::with_original_invocation;
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};
use semio_framework_value::retirement::{controlled::ControlledRetirement, RetireOwned};

/// 📖️ Reads one test input at run time (relative to the package manifest) so it does not count as an embedded compile input.

fn io_grant()->RetainedCloneGrant{serde_json::from_value(serde_json::from_str::<serde_json::Value>(fixture_text!("../../../🚪️io/📝️text/🎯️dag-input/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()["retainedGrant"].clone()).unwrap()}

const UNITS:u64=1<<20;

fn bank()->EffectBank{EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<40,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:1<<20},1<<40))}

fn demand_grant(demand:semio_framework_value::RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}

fn turn<T>(bank:&mut EffectBank,grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->Result<T,ValueError>{
    let(poll,_)=bank.run(grant,UNITS,|effect|{let before=effect.performed_work();let result=operation(effect);let work=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work})});
    let RetainedWorkPoll::Complete(done)=poll else{panic!("synchronous test turn pended")};assert_ne!(bank.take_admitted(),Some(false));done.result
}

/// 💰️ The io grant widened to what the next step of the cursor demands, so a turn is funded exactly and a unit of work still moves by one item.
fn fit(cursor:&DagInputCursor,source:&str)->RetainedCloneGrant{let base=io_grant();let demand=cursor.normal_step_demands(source,base.maximum_copy_bytes).unwrap_or_default();RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:base.maximum_copy_bytes.max(demand.copy_bytes),maximum_capacity_bytes:base.maximum_capacity_bytes.max(demand.capacity_bytes),maximum_release_bytes:base.maximum_release_bytes.max(demand.release_bytes),maximum_depth:base.maximum_depth.max(demand.depth)}}

fn advance(bank:&mut EffectBank,cursor:&mut DagInputCursor,source:&str,units:usize,control:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<bool,ValueError>{turn(bank,grant,|effect|cursor.step(source,units,control,effect))}

fn drain(bank:&mut EffectBank,owner:&mut dyn ErasedSnapshotRetirement){
    let wide=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:2048};let mut stalls=0;
    for _ in 0..100000{if owner.terminal_is_empty(){return}let(poll,_)=bank.run(wide,UNITS,|effect|{let mut out=None;with_original_invocation(None,effect,&mut |effect|{let body=effect.grant().maximum_copy_bytes;out=Some(owner.close_step(body,effect))}).unwrap();out.unwrap()});assert_ne!(bank.take_admitted(),Some(false));let progress=match poll{RetainedWorkPoll::Complete(done)=>done.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>RetainedCloneProgress::default()};if progress==RetainedCloneProgress::default(){stalls+=1;assert!(stalls<16,"retained test owner stalled")}else{stalls=0}}
    panic!("retained test owner did not close")
}

fn retire<T:RetireOwned>(bank:&mut EffectBank,value:T){
    let mut owner=ControlledRetirement::retain(value);let mut stalls=0;
    for _ in 0..100000{if owner.terminal_is_empty(){return}let demand=owner.next_demand(0).unwrap();let(poll,_)=bank.run(demand_grant(demand),UNITS,|effect|{let mut out=None;with_original_invocation(None,effect,&mut |effect|out=Some(owner.step(0,effect))).unwrap();out.unwrap()});assert_ne!(bank.take_admitted(),Some(false));let progress=match poll{RetainedWorkPoll::Complete(done)=>done.result.unwrap().progress(),RetainedWorkPoll::Pending{..}=>RetainedCloneProgress::default()};if progress==RetainedCloneProgress::default(){stalls+=1;assert!(stalls<16,"controlled owner retirement stalled")}else{stalls=0}}
    panic!("controlled owner remained live")
}

#[test]
fn actual_progress_admission_preserves_shared_closed_facts_and_independent_serde(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🎯️dag-input/📊️progress/🔣️.json")).unwrap();
    let mut bank=bank();let live=std::cell::Cell::new(true);let mut observe=|_|live.get();let mut recipient=NativeDecodeRetirementRecipient::new();let mut accepted=0;let mut refused=0;
    for row in fixture["accepted"].as_array().unwrap(){let source=serde_json::to_string(row).unwrap();let mut control=NativeDecodeControl::new(1048576,&mut observe);control.install_retirement_recipient(&mut recipient).unwrap();let actual=decode_dag_computing_progress_json(&source,&mut control).unwrap();assert_eq!(serde_json::to_value(&actual).unwrap(),*row);let independent:DagComputingProgress=serde_json::from_str(&source).unwrap();assert_eq!(actual,independent);retire(&mut bank,actual);accepted+=1;}
    for row in fixture["refused"].as_array().unwrap(){let source=serde_json::to_string(row).unwrap();let mut control=NativeDecodeControl::new(1048576,&mut observe);control.install_retirement_recipient(&mut recipient).unwrap();assert!(decode_dag_computing_progress_json(&source,&mut control).is_err());drop(control);drain(&mut bank,&mut recipient);refused+=1;}
    for row in fixture["duplicate"].as_array().unwrap(){let mut control=NativeDecodeControl::new(1048576,&mut observe);control.install_retirement_recipient(&mut recipient).unwrap();assert!(decode_dag_computing_progress_json(row.as_str().unwrap(),&mut control).is_err());drop(control);drain(&mut bank,&mut recipient);}
}

#[test]
fn retained_progress_grammar_keeps_one_cumulative_owner_across_zero_and_single_unit_grants(){
    let source="{\"active\":\"é雪\",\"stale\":[\"English / Deutsch\",\"old\"]}";let original=source.as_ptr();let mut bank=bank();let mut cursor=DagInputCursor::new(DagInputKind::Progress);let live=std::cell::Cell::new(true);let mut receipt=None;let mut recipient=NativeDecodeRetirementRecipient::new();let mut previous_owned=0;let mut turns=0;
    loop{let mut observe=|_|live.get();let mut control=match receipt.take(){Some(receipt)=>NativeDecodeControl::resume(receipt,&mut observe).unwrap(),None=>NativeDecodeControl::new_retained(&mut observe)};let before=(cursor.position(),control.owned_bytes());let funded=fit(&cursor,source);assert!(!advance(&mut bank,&mut cursor,source,0,&mut control,funded).unwrap());assert_eq!((cursor.position(),control.owned_bytes()),before);let demand=cursor.normal_step_demands(source,0).unwrap();for axis in 0..5{let mut denied=funded;let relevant=match axis{0=>{denied.maximum_items=0;true},1=>{denied.maximum_copy_bytes=0;demand.copy_bytes!=0},2=>{denied.maximum_capacity_bytes=0;demand.capacity_bytes!=0},3=>{denied.maximum_release_bytes=0;demand.release_bytes!=0},_=>{denied.maximum_depth=0;demand.depth!=0}};if relevant{assert!(!advance(&mut bank,&mut cursor,source,1,&mut control,denied).unwrap());assert_eq!(cursor.normal_step_progress(),Default::default());assert_eq!((cursor.position(),control.owned_bytes()),before);}}let complete=advance(&mut bank,&mut cursor,source,1,&mut control,funded).unwrap();assert!(control.owned_bytes()>=previous_owned);previous_owned=control.owned_bytes();receipt=Some(control.pause().unwrap());turns+=1;assert!(turns<100000);if complete{break}}
    let DagInputFacts::Progress(facts)=cursor.facts().unwrap()else{panic!("wrong semantic fact")};assert_eq!(serde_json::to_value(facts).unwrap(),serde_json::from_str::<serde_json::Value>(source).unwrap());assert_eq!(source.as_ptr(),original);assert!(turns>1);retire(&mut bank,cursor);drain(&mut bank,&mut recipient);
}

#[test]
fn retained_typed_members_admit_all_original_dag_vectors_without_whole_collection_copy(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../🚪️io/📝️text/🎯️dag-input/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let mut bank=bank();let mut accepted=0;let mut refused=0;let mut grants=0;
    for(valid,name)in[(true,"accepted"),(false,"refused")]{for row in fixture[name].as_array().unwrap(){let kind=match row["kind"].as_str().unwrap(){"selection"=>DagInputKind::Selection,"channels"=>DagInputKind::Channels,"statuses"=>DagInputKind::Statuses,"hover"=>continue,_=>panic!("unknown declared kind")};let source=serde_json::to_string(&row["value"]).unwrap();let pointer=source.as_ptr();let mut cursor=DagInputCursor::new(kind);let mut receipt=None;let live=std::cell::Cell::new(true);let mut completed=false;let mut failed=false;let mut previous_owned=0;
        for _ in 0..100000{let mut observe=|_|live.get();let mut control=match receipt.take(){Some(receipt)=>NativeDecodeControl::resume(receipt,&mut observe).unwrap(),None=>NativeDecodeControl::new_retained(&mut observe)};let before=(cursor.position(),control.owned_bytes());let funded=fit(&cursor,&source);assert!(!advance(&mut bank,&mut cursor,&source,0,&mut control,funded).unwrap());assert_eq!((cursor.position(),control.owned_bytes()),before);let result=advance(&mut bank,&mut cursor,&source,1,&mut control,funded);if let Some(value)=cursor.take_retired_update(){retire(&mut bank,value)}assert!(control.owned_bytes()>=previous_owned);previous_owned=control.owned_bytes();receipt=Some(control.pause().unwrap());grants+=1;match result{Ok(true)=>{completed=true;break},Ok(false)=>assert!(cursor.facts().is_none()),Err(_)=>{failed=true;break}}}
        assert_eq!(completed,valid);assert_eq!(failed,!valid);if valid{let actual=match cursor.facts().unwrap(){DagInputFacts::Selection(value)=>serde_json::to_value(value).unwrap(),DagInputFacts::Channels(value)=>serde_json::to_value(value).unwrap(),DagInputFacts::Statuses(value)=>{let oracle:std::collections::BTreeMap<_,_>=value.iter().map(|(key,value)|(key.as_str(),value)).collect();serde_json::to_value(oracle).unwrap()},_=>panic!("wrong declared fact")};assert_eq!(actual,row["value"]);accepted+=1;}else{assert!(cursor.facts().is_none());refused+=1;}assert_eq!(source.as_ptr(),pointer);assert_eq!(serde_json::from_str::<serde_json::Value>(&source).unwrap(),row["value"]);retire(&mut bank,cursor);
    }}
}
