//! 🧪️ Ready status traverses the resident nested commit source with the same exact neutral edit carriers.
use crate::{StagedStatusPayload,StagedPayloadCursor};
use semio_framework::action_staging::{StagedFormStatus,StagedFormToken};
use semio_ui_contract::{UiMapBuilder,UiValue,UiValueRetirement};
use semio_framework_value::{DslValue,Number,RetainedCloneGrant,RetainedCloneStep};
fn retire(value:UiValue){let mut owner=UiValueRetirement::new(value);for _ in 0..16384{if owner.terminal_is_empty(){return}owner.close_step(1,32768).unwrap();}panic!("status payload did not retire")}
fn expected_wire(value:&DslValue)->serde_json::Value{
    use serde_json::{json,Value};
    match value {
        DslValue::Object(rows)=>Value::Object(rows.iter().map(|(key,value)|(key.clone(),expected_wire(value))).collect()),
        DslValue::Array(items)=>json!(["list",items.iter().map(expected_wire).collect::<Vec<_>>()]),
        DslValue::Number(Number::UInt(value))=>json!(["uint",value.to_string()]),
        DslValue::Number(Number::Int(value))=>json!(["int",value.to_string()]),
        DslValue::Number(Number::Float(value))=>json!(["float",format!("{:016x}",value.to_bits())]),
        _=>serde_json::to_value(value).unwrap(),
    }
}

#[test]
fn ready_status_nested_commit_payload_matches_neutral_source_without_cloning_a_wrapper(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/binding-cases.json")).unwrap();
    let warm=UiMapBuilder::try_new().unwrap();retire(UiValue::Map(warm.finish()));
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:0,maximum_release_bytes:32768,maximum_depth:64};
    for row in fixture["cases"].as_array().unwrap(){
        let args:DslValue=serde_json::from_value(row["edit"].clone()).unwrap();
        let status=StagedFormStatus{token:StagedFormToken{action:"insertItem".into(),generation:"1".into(),revision:"0".repeat(64),window:"norm-form".into()},ready:true,commit_args:Some(args),diagnostics:Vec::new(),diagnostic_offset:"0".into(),diagnostic_total:"0".into()};
        let source=StagedStatusPayload{status:&status};let mut cursor=StagedPayloadCursor::published_status();let mut output=None;
        for _ in 0..2048{
            let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.step(&source,&mut output,grant));
            assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
            if matches!(step.unwrap(),RetainedCloneStep::Complete(_)){break}
        }
        let value=output.expect("nested status completed");let mut expected=serde_json::to_value(&status).unwrap();expected["commitArgs"]=expected_wire(status.commit_args.as_ref().unwrap());assert_eq!(serde_json::to_value(&value).unwrap(),expected);assert!(cursor.terminal_is_empty());retire(value);
    }
}

#[test]
fn staged_status_publishes_exact_numeric_words_from_original_arguments(){
    use semio_framework::action_staging::parse_staged_commit_number;
    use serde_json::{json,Value};
    let fixture:Value=serde_json::from_str(include_str!("../../../../../../../🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/published-commit-cases.json")).unwrap();
    let warm=UiMapBuilder::try_new().unwrap();retire(UiValue::Map(warm.finish()));
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:0,maximum_release_bytes:32768,maximum_depth:64};
    for row in fixture["numeric"].as_array().unwrap().iter().filter(|row| row[3]==true){
        let number=parse_staged_commit_number(row[1].as_str().unwrap(),row[2].as_str().unwrap()).unwrap();
        let status=StagedFormStatus{token:StagedFormToken{action:"editName".into(),generation:"1".into(),revision:"a".repeat(64),window:"inspector".into()},ready:true,commit_args:Some(DslValue::Object(vec![("value".into(),DslValue::Number(number))])),diagnostics:Vec::new(),diagnostic_offset:"0".into(),diagnostic_total:"0".into()};
        let mut cursor=StagedPayloadCursor::published_status();let mut output=None;
        for _ in 0..256 {
            if matches!(cursor.step(&StagedStatusPayload{status:&status},&mut output,grant).unwrap(),RetainedCloneStep::Complete(_)){break}
        }
        let output=output.expect("staged status published");
        assert_eq!(serde_json::to_value(&output).unwrap()["commitArgs"],json!({"value":[row[1],row[2]]}),"{}",row[0]);
        retire(output);
    }
}

#[test]
fn staged_native_heap_witness_observes_actual_allocation_and_release(){
    let (_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let bytes=std::hint::black_box(vec![7u8;73]);std::hint::black_box(&bytes);drop(bytes);});
    assert_eq!((heap.requested_bytes,heap.released_bytes),(73,73));
}
