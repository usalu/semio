//! 🧪️ Controlled set decode agrees with the uncontrolled wire and the serde oracle, and retires partial sets.

use super::*;
use crate::{NativeDecodeControl,NativeEncodeControl,ValueRefusalKind};

fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🔁️decode/🔣️.json")).unwrap()}

fn dsl(value:&serde_json::Value)->DslValue{match value{
    serde_json::Value::Null=>DslValue::Null,
    serde_json::Value::Bool(value)=>DslValue::Bool(*value),
    serde_json::Value::Number(value)=>DslValue::Number(semio_framework_value_intrinsic::Number::UInt(value.as_u64().unwrap())),
    serde_json::Value::String(value)=>DslValue::String(value.clone()),
    serde_json::Value::Array(items)=>DslValue::Array(items.iter().map(dsl).collect()),
    serde_json::Value::Object(fields)=>DslValue::Object(fields.iter().map(|(key,value)|(key.clone(),dsl(value))).collect()),
}}

fn decode(value:&DslValue,admitted:usize)->(Result<OrderedSet,ValueError>,usize){
    let mut turns=0;
    let mut receive=|_|{turns+=1;turns<=admitted};
    let result=OrderedSet::from_value_controlled(value,&mut NativeDecodeControl::new(1<<20,&mut receive));
    (result,turns)
}

#[test]
fn ordered_set_controlled_decode_matches_the_uncontrolled_wire_and_serde_oracle(){
    for case in fixture()["accepted"].as_array().unwrap(){
        let name=case["name"].as_str().unwrap();
        let oracle:std::collections::BTreeSet<String>=serde_json::from_value(case["input"].clone()).unwrap();
        let input=dsl(&case["input"]);
        let set=decode(&input,usize::MAX).0.unwrap();
        assert!(set.iter().eq(oracle.iter()),"{name}");
        let uncontrolled=OrderedSet::from_value(input).unwrap();
        assert_eq!(set,uncontrolled,"{name}");
        uncontrolled.retire_cold();
        let mut receive=|_|true;
        let encoded=set.to_value_controlled(&mut NativeEncodeControl::new(1<<20,&mut receive)).unwrap();
        let decoded=decode(&encoded,usize::MAX).0.unwrap();
        assert_eq!(decoded,set,"{name}");
        decoded.retire_cold();
        set.retire_cold();
    }
}

#[test]
fn ordered_set_controlled_decode_refuses_what_the_uncontrolled_wire_refuses(){
    for case in fixture()["refused"].as_array().unwrap(){
        let name=case["name"].as_str().unwrap();
        assert!(serde_json::from_value::<std::collections::BTreeSet<String>>(case["input"].clone()).is_err(),"{name}");
        let input=dsl(&case["input"]);
        assert_eq!(decode(&input,usize::MAX).0.unwrap_err().kind,ValueRefusalKind::InvalidValue,"{name}");
        assert_eq!(OrderedSet::from_value(input).unwrap_err().kind,ValueRefusalKind::InvalidValue,"{name}");
    }
}

#[test]
fn ordered_set_controlled_decode_cancels_at_every_turn_and_retires_the_partial_set(){
    let input=dsl(&fixture()["accepted"][1]["input"]);
    let(complete,turns)=decode(&input,usize::MAX);
    complete.unwrap().retire_cold();
    assert!(turns>1);
    for admitted in 0..turns{
        let(kind,heap)=crate::allocation_testing::observe_retirement_allocations(||decode(&input,admitted).0.map(OrderedSet::retire_cold).map_err(|error|error.kind));
        assert_eq!(kind,Err(ValueRefusalKind::Canceled),"{admitted}");
        assert_eq!(heap.0,heap.1,"{admitted}");
    }
}
