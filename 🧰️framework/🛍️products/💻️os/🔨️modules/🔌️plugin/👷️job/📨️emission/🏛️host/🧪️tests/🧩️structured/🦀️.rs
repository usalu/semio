//! 🧪️ Structured entry source validation.
use super::*;

const POLICY:OriginalContributionProjection=OriginalContributionProjection{
    maximum_depth:8,maximum_items:1000,maximum_string_bytes:524288,
    topic:"process.machines",app_id:"process3d-play",
    payload_fields:&["appId","moduleId","label","iconId","machinesJson"],
    require_complete_output:true,deduplicate_modules:false,excluded_module_ids:&[],maximum_modules:100,
};
fn pair(key:&str,value:DslValue)->(String,DslValue){(key.to_owned(),value)}
fn string(value:&str)->DslValue{DslValue::String(value.to_owned())}
fn entry(payload:Vec<(String,DslValue)>)->DslValue{
    DslValue::Object(vec![pair("pluginId",string("process-wood")),pair("topicContribution",DslValue::Object(vec![pair("topic",string("process.machines")),pair("payload",DslValue::Object(payload))]))])
}
fn payload()->Vec<(String,DslValue)>{
    vec![pair("appId",string("process3d-play")),pair("moduleId",string("wood")),pair("label",string("Grüße 🪚️")),pair("iconId",string("beam")),pair("machinesJson",string("[]"))]
}
#[test]
fn valid_entry_is_checked_incrementally_without_copying_source(){
    let value=entry(payload());let mut cursor=StructuredEntryValidation::default();
    for _ in 0..POLICY.payload_fields.len(){assert!(!cursor.step(&value,POLICY,524288).unwrap())}
    assert!(cursor.step(&value,POLICY,524288).unwrap());
    assert_eq!(cursor.string_bytes(),"process-wood".len()+"process.machines".len()+"process3d-play".len()+"wood".len()+"Grüße 🪚️".len()+"beam".len()+2);
}
#[test]
fn rejects_duplicate_or_oversize_fields(){
    let mut fields=payload();fields[4]=pair("label",string("other"));
    let value=entry(fields);let mut cursor=StructuredEntryValidation::default();
    assert!(loop{match cursor.step(&value,POLICY,524288){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
    let mut fields=payload();fields[4]=pair("machinesJson",string("123456789"));
    let value=entry(fields);let mut cursor=StructuredEntryValidation::default();
    assert!(loop{match cursor.step(&value,POLICY,40){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
}

#[test]
fn large_single_field_is_borrowed_in_bounded_steps(){
    let mut fields=payload();let large="x".repeat(310643);fields[4]=pair("machinesJson",string(&large));
    let value=entry(fields);let mut cursor=StructuredEntryValidation::default();let mut steps=0;
    loop{steps+=1;if cursor.step(&value,POLICY,524288).unwrap(){break}}
    assert_eq!(steps,POLICY.payload_fields.len()+1);
    assert!(cursor.string_bytes()>=large.len());
}

#[test]
fn catalog_checks_ninety_one_entries_and_refuses_aggregate_overflow(){
    let mut fields=payload();fields[4]=pair("machinesJson",string(&"x".repeat(22000)));
    let values=DslValue::Array((0..91).map(|_|entry(fields.clone())).collect());
    let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);
    while !cursor.step(&values,POLICY,524288,4194304,&mut path).unwrap(){}
    assert!(cursor.string_bytes()>2000000);
    let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);
    assert!(loop{match cursor.step(&values,POLICY,524288,1000000,&mut path){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
}

#[test]
fn catalog_empty_is_valid_and_source_replacement_is_refused(){
    let empty=DslValue::Array(vec![]);let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);
    assert!(cursor.step(&empty,POLICY,524288,4194304,&mut path).unwrap());
    let other=DslValue::Array(vec![]);
    assert!(cursor.step(&other,POLICY,524288,4194304,&mut path).is_err());
    assert!(StructuredCatalogValidation::default().step(&DslValue::Null,POLICY,524288,4194304,&mut path).is_err());
}

#[test]
fn unaddressed_tool_entries_do_not_consume_machine_limit(){
    let mut values:Vec<DslValue>=(0..87).map(|_|entry(vec![pair("appId",string("process3d-play")),pair("toolsJson",string("[]"))])).collect();
    values.extend((0..4).map(|_|entry(payload())));
    let source=DslValue::Array(values);let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);
    let policy=OriginalContributionProjection{maximum_modules:4,..POLICY};
    while !cursor.step(&source,policy,524288,4194304,&mut path).unwrap(){}
    assert_eq!(cursor.selected(),4);
}

#[test]
fn localized_label_is_validated_incrementally(){
    let mut fields=payload();fields[2]=pair("label",DslValue::Object(vec![pair("en",string("Wood")),pair("de",string("Holz"))]));
    let value=entry(fields);let mut cursor=StructuredEntryValidation::default();let mut steps=0;
    while !cursor.step(&value,POLICY,524288).unwrap(){steps+=1}
    assert!(cursor.selected());assert!(steps>POLICY.payload_fields.len());
    let mut fields=payload();fields[2]=pair("label",DslValue::Object(vec![pair("en",DslValue::Null)]));
    let value=entry(fields);let mut cursor=StructuredEntryValidation::default();
    assert!(loop{match cursor.step(&value,POLICY,524288){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
}

#[test]
fn ignored_records_still_obey_source_depth_and_total_items(){
    let nested=(0..8).fold(DslValue::Null,|value,_|DslValue::Array(vec![value]));
    let deep=DslValue::Array(vec![entry(vec![pair("ignored",nested)])]);
    let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);
    assert!(loop{match cursor.step(&deep,POLICY,524288,4194304,&mut path){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
    let many=DslValue::Array(vec![entry(vec![pair("ignored",DslValue::Array((0..100).map(|_|DslValue::Null).collect()))])]);
    let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(256);let policy=OriginalContributionProjection{maximum_items:100,..POLICY};let mut steps=0;
    assert!(loop{steps+=1;match cursor.step(&many,policy,524288,4194304,&mut path){Err(_)=>break true,Ok(true)=>break false,Ok(false)=>{}}});
    assert!(steps>100);
}

#[test]
fn supports_authored_depth_above_256(){
    let nested=(0..300).fold(DslValue::Null,|value,_|DslValue::Array(vec![value]));
    let source=DslValue::Array(vec![entry(vec![pair("ignored",nested)])]);
    let policy=OriginalContributionProjection{maximum_depth:400,..POLICY};
    let mut cursor=StructuredCatalogValidation::default();let mut path=Vec::with_capacity(400);
    while !cursor.step(&source,policy,524288,4194304,&mut path).unwrap(){}
    assert!(path.is_empty());assert_eq!(cursor.selected(),0);
}

#[test]
fn complete_output_refuses_an_extra_selected_module(){
    let source=DslValue::Array((0..5).map(|_|entry(payload())).collect());
    let policy=OriginalContributionProjection{maximum_modules:4,require_complete_output:true,..POLICY};
    let mut cursor=StructuredCatalogValidation::default();
    let refusal=loop{match cursor.step(&source,policy,524288,4194304){Err(error)=>break error,Ok(true)=>panic!("catalog was truncated"),Ok(false)=>{}}};
    assert!(matches!(refusal.kind,ValueRefusalKind::OwnershipLimit));
}

#[test]
fn full_input_extent_counts_keys_and_rejects_excess_depth(){
    let policy=OriginalContributionProjection{maximum_depth:3,maximum_items:5,..POLICY};
    let mut extent=StructuredInputExtent::default();
    extent.enter(0,true,0,0,policy).unwrap();
    extent.enter(1,true,2,0,policy).unwrap();
    extent.enter(2,false,0,0,policy).unwrap();
    assert_eq!(extent.items(),5);
    assert!(matches!(extent.enter(3,true,0,0,policy).unwrap_err().kind,ValueRefusalKind::OwnershipLimit));
    assert!(matches!(extent.enter(0,false,0,0,policy).unwrap_err().kind,ValueRefusalKind::OwnershipLimit));
}
