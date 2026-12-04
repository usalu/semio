//! 📖️ Reads the selected tool inventory and verifies command ownership across its declarations.
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::LazyLock;

pub(crate) const SOURCE: &str = include_str!("../🔣️.json");

fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

pub(crate) fn read(source: &str) -> Option<Value> {
    static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        OwnedJsonSchemaValidator::compile(include_str!("../🧬️schema/🔣️.json")).expect("tool registry schema")
    });
    VALIDATOR.validate_json(source).ok()?;
    let registry: Value = serde_json::from_str(source).ok()?;
    let tools = rows(&registry["tools"]);
    let mut ids = BTreeSet::new();
    let mut commands = BTreeSet::new();
    for tool in tools {
        let own = rows(&tool["commands"]);
        if !ids.insert(tool["id"].as_str()?) { return None; }
        for command in own {
            if !commands.insert(command.as_str()?) { return None; }
        }
        let mut invocations = BTreeSet::new();
        for invocation in rows(&tool["invocations"]) {
            let command = &invocation["command"];
            if Some(command) == own.first() || !own.contains(command) || !invocations.insert(command.as_str()?) {
                return None;
            }
        }
        let mut rules = BTreeSet::new();
        for rule in rows(&tool["capacity"]["rules"]) {
            let command = &rule["command"];
            if !own.contains(command) || !rules.insert((command.as_str()?, rule["argumentsPrefix"].to_string())) {
                return None;
            }
        }
    }
    for tool in tools {
        for locator in rows(&tool["locate"]) {
            if locator["via"].as_str().is_some_and(|id| !ids.contains(id)) { return None; }
        }
    }
    Some(registry)
}

#[cfg(test)]
#[test]
fn live_registry_mutations_agree_with_the_authored_contract() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/📖️registry/inventory.json")).unwrap();
    let original: Value = serde_json::from_str(SOURCE).unwrap();
    for row in rows {
        let mut registry = original.clone();
        let tools = registry["tools"].as_array_mut().unwrap();
        let first = tools[0].clone();
        match row["mutation"].as_str().unwrap() {
            "translated-summary" => tools[0]["summary"]["de"] = "Geänderte Beschreibung".into(),
            "reordered" => tools.reverse(),
            "additional-tool" | "duplicate-id" | "shared-command" => {
                let mut added = first;
                if row["mutation"] != "duplicate-id" { added["id"] = "fixture-tool".into(); }
                if row["mutation"] != "shared-command" { added["commands"] = serde_json::json!(["fixture-tool"]); }
                tools.push(added);
            }
            "unknown-via" => tools[0]["locate"] = serde_json::json!([{"kind":"script","via":"missing-tool","path":"probe.js","prefix":[]}]),
            "primary-invocation" => {
                let bun = tools.iter_mut().find(|tool| tool["id"] == "bun").unwrap();
                bun["invocations"][0]["command"] = bun["commands"][0].clone();
            }
            "duplicate-capacity" => {
                let rules = tools.iter_mut().find_map(|tool| tool["capacity"].get_mut("rules")
                    .and_then(Value::as_array_mut).filter(|rules| !rules.is_empty())).unwrap();
                rules.push(rules[0].clone());
            }
            unknown => panic!("unknown registry mutation {unknown}"),
        }
        let result = read(&registry.to_string());
        assert_eq!(result.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["mutation"]);
        if let Some(result) = result { assert_eq!(result, registry); }
    }
    assert!(read(r#"{"tools":[],"tools":[]}"#).is_none());
}
