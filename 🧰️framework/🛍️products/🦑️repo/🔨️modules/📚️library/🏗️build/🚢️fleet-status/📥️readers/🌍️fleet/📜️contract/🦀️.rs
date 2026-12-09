//! 📜️ The closed fleet status contract: the validators that hold a fact of the fleet to the definitions of the fleet status schema.
//!
//! @see ../../../🧬️schema/🔣️.json the schema, ../🧮️assemble/🦀️.rs the assembly of the fleet fact

use semio_framework_io_ordered_json::Json;
use serde_json::Value;
use std::sync::LazyLock;

static FLEET: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧬️schema/🔣️.json")).expect("fleet status schema"));

fn referenced(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(members) => members.iter().for_each(|(key, member)| match (key.as_str(), member) {
            ("$ref", Value::String(target)) => if let Some(name) = target.strip_prefix("#/definitions/") { if !found.iter().any(|known| known == name) { found.push(name.to_owned()); } },
            _ => referenced(member, found),
        }),
        Value::Array(items) => items.iter().for_each(|item| referenced(item, found)),
        _ => {}
    }
}

/// 🛡️ The validator of one definition of a schema with the definitions it reaches by reference, or none when they do not compile.
pub fn validator(schema: &Value, definition: &str) -> Option<semio_framework_schema_validator::OwnedJsonSchemaValidator> {
    let mut needed = vec![definition.to_owned()];
    let mut index = 0;
    while index < needed.len() { referenced(&schema["definitions"][needed[index].as_str()], &mut needed); index += 1; }
    let definitions: serde_json::Map<String, Value> = needed.iter().filter_map(|name| schema["definitions"].get(name).map(|body| (name.clone(), body.clone()))).collect();
    let document = serde_json::json!({"$ref": format!("#/definitions/{definition}"), "definitions": definitions});
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&document.to_string()).ok()
}

/// 🛡️ Whether a value is a closed retention fact.
pub fn retention_valid(value: &Json) -> bool { validator(&FLEET, "RetentionFact").is_some_and(|checked| checked.is_valid_json(&value.compact())) }
