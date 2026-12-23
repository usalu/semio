//! 🧪️ Controlled fold-index decode agrees with the uncontrolled wire and the serde oracle, and retires partial indexes.
use super::*;
use semio_framework_value::{DslValue,FromValue,NativeDecodeControl,ToValue,ValueRefusalKind};

type Index=HistoryFoldIndex<String,u32>;

fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🔁️decode/🔣️.json")).unwrap()}

fn dsl(value:&serde_json::Value)->DslValue{match value{
    serde_json::Value::Null=>DslValue::Null,
    serde_json::Value::Bool(value)=>DslValue::Bool(*value),
    serde_json::Value::Number(value)=>DslValue::Number(match value.as_u64(){Some(value)=>semio_framework_value::Number::UInt(value),None=>semio_framework_value::Number::Int(value.as_i64().unwrap())}),
    serde_json::Value::String(value)=>DslValue::String(value.clone()),
    serde_json::Value::Array(items)=>DslValue::Array(items.iter().map(dsl).collect()),
    serde_json::Value::Object(fields)=>DslValue::Object(fields.iter().map(|(key,value)|(key.clone(),dsl(value))).collect()),
}}

fn decode(value:&DslValue,admitted:usize)->(Result<Index,ValueError>,usize){
    let mut turns=0;
    let mut receive=|_|{turns+=1;turns<=admitted};
    let result=Index::from_value_controlled(value,&mut NativeDecodeControl::new(1<<20,&mut receive));
    (result,turns)
}

#[test]
fn history_fold_index_controlled_decode_matches_the_uncontrolled_wire_and_serde_oracle(){
    for case in fixture()["accepted"].as_array().unwrap(){
        let name=case["name"].as_str().unwrap();
        let oracle:std::collections::BTreeMap<String,u32>=serde_json::from_value(case["input"].clone()).unwrap();
        let input=dsl(&case["input"]);
        let index=decode(&input,usize::MAX).0.unwrap();
        assert!(index.iter().eq(oracle.iter()),"{name}");
        assert!(index==Index::from_value(input).unwrap(),"{name}");
        assert!(decode(&index.to_value(),usize::MAX).0.unwrap()==index,"{name}");
    }
}

#[test]
fn history_fold_index_controlled_decode_refuses_what_the_uncontrolled_wire_refuses(){
    for case in fixture()["refused"].as_array().unwrap(){
        let name=case["name"].as_str().unwrap();
        assert!(serde_json::from_value::<std::collections::BTreeMap<String,u32>>(case["input"].clone()).is_err(),"{name}");
        let input=dsl(&case["input"]);
        assert!(decode(&input,usize::MAX).0.is_err(),"{name}");
        assert!(Index::from_value(input).is_err(),"{name}");
    }
}

#[test]
fn history_fold_index_controlled_decode_cancels_at_every_turn_and_retires_the_partial_index(){
    let input=dsl(&fixture()["accepted"][1]["input"]);
    let(complete,turns)=decode(&input,usize::MAX);
    complete.unwrap();
    assert!(turns>1);
    for admitted in 0..turns{
        let(kind,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||decode(&input,admitted).0.map(drop).map_err(|error|error.kind));
        assert_eq!(kind,Err(ValueRefusalKind::Canceled),"{admitted}");
        assert_eq!(heap.requested_bytes,heap.released_bytes,"{admitted}");
    }
}
