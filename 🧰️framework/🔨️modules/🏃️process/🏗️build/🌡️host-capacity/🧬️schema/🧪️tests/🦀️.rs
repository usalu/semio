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
