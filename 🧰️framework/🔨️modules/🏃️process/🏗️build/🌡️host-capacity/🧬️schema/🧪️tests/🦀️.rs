use super::*;

#[test]
fn selected_schemas_match_the_full_contract_on_shared_inputs() {
    let fixture: Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let waiter: Value=serde_json::from_str(include_str!("../../🎫️gate/🧪️tests/transitions.json")).unwrap();
    let cases = [(Definition::Host,fixture["cases"][0]["host"].clone()),(Definition::Policy,fixture["policy"].clone()),
        (Definition::Request,waiter["waiter"]["request"].clone()),(Definition::Plan,serde_json::json!({"version":1,"id":"test_job-1","jobs":1,"cpu":1,"memoryMegabytes":64,"fixedMegabytes":0,"floorMegabytes":1024}))];
    for (definition,valid) in cases {
        let name=definition.name();
        let full=OwnedJsonSchemaValidator::compile(&serde_json::json!({"definitions":DOCUMENT["definitions"],"$ref":format!("#/definitions/{name}")}).to_string()).unwrap();
        assert!(definition.validator().validate_json(&valid.to_string()).is_ok(),"{name}");
        let mut extra=valid.clone();extra["unknown"]=true.into();
        for value in [valid,extra,Value::Null,serde_json::json!({})] {
            let input=value.to_string();
            assert_eq!(definition.validator().validate_json(&input).is_ok(),full.validate_json(&input).is_ok(),"{name}");
        }
    }
}

fn patched(base:&Value,patch:&[Value])->Value {
    let mut document=base.clone();
    for step in patch {
        let pointer=step["pointer"].as_str().unwrap();
        let (parent,key)=pointer.rsplit_once('/').unwrap();
        let target=document.pointer_mut(parent).unwrap();
        if step.get("remove").is_some() {
            if let Some(fields)=target.as_object_mut() {fields.remove(key);}
        } else if let Some(fields)=target.as_object_mut() {
            fields.insert(key.to_owned(),step["set"].clone());
        } else {
            *target.pointer_mut(&format!("/{key}")).unwrap()=step["set"].clone();
        }
    }
    document
}

#[test]
fn contract_vectors_accept_prose_edits_and_refuse_protocol_edits() {
    let vectors:Value=serde_json::from_str(include_str!("🔏️contract-vectors.json")).unwrap();
    let expected=contract(&vectors["base"]).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let edited=patched(&vectors["base"],case["patch"].as_array().unwrap());
        assert_eq!(contract(&edited).as_ref()==Some(&expected),case["same"].as_bool().unwrap(),"{}",case["name"]);
    }
}

#[test]
fn authored_schema_declares_its_contract() {
    let declared=DOCUMENT["x-contract"].as_array().unwrap();
    assert!(contract(&DOCUMENT).is_some());
    for pointer in ["/definitions/Protocol","/definitions/Grant","/definitions/Policy","/definitions/Limits"] {
        assert!(declared.iter().any(|entry|entry==pointer),"{pointer}");
    }
    for pointer in ["/definitions/Messages","/definitions/LimitsDescriptions"] {
        assert!(!declared.iter().any(|entry|entry==pointer),"{pointer}");
    }
}
