use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Map, Value};
use std::{env, fs};

fn include_definition(name: &str, source: &Value, included: &mut Map<String, Value>) {
    if included.contains_key(name) { return; }
    let node = source[name].clone();
    included.insert(name.to_owned(), node.clone());
    let mut pending = vec![&node];
    while let Some(value) = pending.pop() {
        match value {
            Value::Object(object) => {
                if let Some(local) = object.get("$ref").and_then(Value::as_str)
                    .and_then(|reference| reference.strip_prefix("#/definitions/")) {
                    include_definition(local, source, included);
                }
                pending.extend(object.values());
            }
            Value::Array(values) => pending.extend(values),
            _ => {}
        }
    }
}

fn main() {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    let schema: Value = serde_json::from_slice(&fs::read(&paths[0]).unwrap()).unwrap();
    let mut definitions = Map::new();
    include_definition("PressureCheckpoint", &schema["definitions"], &mut definitions);
    let contract = json!({"definitions": definitions, "$ref": "#/definitions/PressureCheckpoint"});
    let validator = OwnedJsonSchemaValidator::compile(&contract.to_string()).unwrap();
    let record = fs::read_to_string(&paths[1]).unwrap();
    let policy = &schema["definitions"]["PressureCheckpointPolicy"]["const"];
    assert!(record.len() <= policy["maximumBytes"].as_u64().unwrap() as usize);
    validator.validate_json(&record).unwrap();
    assert!(validator.validate_json("{").is_err());
    let mut invalid: Value = serde_json::from_str(&record).unwrap();
    invalid["command"] = json!("should never appear in a checkpoint");
    assert!(validator.validate_json(&invalid.to_string()).is_err());
    println!("Native Rust schema validator accepted the Warden checkpoint and rejected an interruption and undeclared data");
}
