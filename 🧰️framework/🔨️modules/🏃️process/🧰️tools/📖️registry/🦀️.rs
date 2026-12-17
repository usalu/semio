//! 📖️ Reads the selected tool inventory and verifies command ownership across its declarations.
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
pub use serde_json::Value;

#[cfg(feature = "pins")]
#[path = "../📌️pin/🦀️.rs"]
pub mod pin;
#[cfg(feature = "resolve")]
#[path = "../🔎️resolve/package-roots.rs"]
mod roots;
#[cfg(feature = "resolve")]
use roots::package_roots;
#[cfg(feature = "resolve")]
#[path = "../🔎️resolve/🦀️.rs"]
pub mod resolve;
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// 📜 The tool inventory validated when building the CLI.
pub const SOURCE: &str = include_str!("../🔣️.json");

fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

/// ✅ Reads the schema-checked registry and verifies command ownership.
pub fn read(source: &str) -> Option<Value> {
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

/// 📚 Returns the build-validated registry shared by all readers in this process.
pub fn authored() -> &'static Value {
    static DOCUMENT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SOURCE).expect("authored tool registry"));
    &DOCUMENT
}

/// 📖 Reads the current registry's usage text in the requested language.
pub fn exec_usage(bytes: &[u8], language: &str) -> Option<String> {
    let live;
    let registry = if bytes == SOURCE.as_bytes() { authored() } else {
        live = read(std::str::from_utf8(bytes).ok()?)?;
        &live
    };
    registry["messages"]["execUsage"].get(language)?.as_str().map(str::to_owned)
}

/// 🔐 Supplies the execution policy after checking every operational field: the compiled registry is the trust anchor for everything that decides what runs (locators, pins, executables, invocations, environment, callers, capacity mode) and the live checkout registry, once it passes the schema and ownership rules of [`read`], governs only the per-command capacity rules, which choose a metering class and never an executable. A live registry that changes only descriptions and capacity rules therefore needs no reinstall of the binary.
pub fn execution(bytes: &[u8]) -> Option<&'static Value> {
    static MERGED: std::sync::Mutex<Vec<(String, &'static Value)>> = std::sync::Mutex::new(Vec::new());
    let compiled = authored();
    if bytes == SOURCE.as_bytes() { return Some(compiled); }
    let mut live = read(std::str::from_utf8(bytes).ok()?)?;
    live["messages"]["execUsage"] = compiled["messages"]["execUsage"].clone();
    let rules = |registry: &Value| Value::Array(rows(&registry["tools"]).iter().map(|tool| tool["capacity"]["rules"].clone()).collect());
    let live_rules = rules(&live);
    for (entry, original) in live["tools"].as_array_mut()?.iter_mut().zip(rows(&compiled["tools"])) {
        entry["summary"] = original["summary"].clone();
        match original["capacity"].get("rules") {
            Some(compiled_rules) => entry["capacity"]["rules"] = compiled_rules.clone(),
            None => { entry["capacity"].as_object_mut()?.remove("rules"); }
        }
    }
    if live != *compiled { return None; }
    if live_rules == rules(compiled) { return Some(compiled); }
    let key = live_rules.to_string();
    let mut cache = MERGED.lock().ok()?;
    if let Some((_, merged)) = cache.iter().find(|(known, _)| *known == key) { return Some(merged); }
    let mut merged = compiled.clone();
    for (entry, rule) in merged["tools"].as_array_mut()?.iter_mut().zip(live_rules.as_array()?.iter().cloned()) {
        if rule.is_null() { entry["capacity"].as_object_mut()?.remove("rules"); } else { entry["capacity"]["rules"] = rule; }
    }
    let merged: &'static Value = Box::leak(Box::new(merged));
    cache.push((key, merged));
    Some(merged)
}

/// 📸️ The execution decision for one physical edition of the tool registry.
pub enum ExecutionObservation {
    Trusted(&'static Value),
    Changed,
    Unavailable,
}

/// 🔐 Classifies the same bytes used for execution authorization before deciding whether a reinstall applies.
pub fn observe_execution(bytes: &[u8]) -> ExecutionObservation {
    match execution(bytes) {
        Some(official) => ExecutionObservation::Trusted(official),
        None if serde_json::from_slice::<Value>(bytes).is_ok_and(|value| value.is_object()) => ExecutionObservation::Changed,
        None => ExecutionObservation::Unavailable,
    }
}

fn selected_tool<'a>(registry: &'a Value, command: &str) -> Option<&'a Value> {
    let tools = rows(&registry["tools"]);
    tools.iter().find(|row| row["id"] == command)
        .or_else(|| tools.iter().find(|row| rows(&row["commands"]).iter().any(|name| name == command)))
}

fn scoped_query(bytes: &[u8], name: &str, arguments: &[String]) -> Option<&'static Value> {
    let compiled = authored();
    let owner = selected_tool(compiled, name)?;
    let command = if owner["id"] == name { owner["commands"][0].as_str()? } else { name };
    if rows(&owner["invocations"]).iter().any(|entry| entry["command"] == command)
        || rows(&owner["locate"]).iter().any(|locator| !matches!(locator["kind"].as_str(), Some("environment" | "path")))
    {
        return None;
    }
    let rule = rows(&owner["capacity"]["rules"]).iter().find(|rule| {
        let prefix = rows(&rule["argumentsPrefix"]);
        rule["command"] == command && prefix.len() <= arguments.len()
            && (rule["exactArguments"] != true || prefix.len() == arguments.len())
            && prefix.iter().zip(arguments).all(|(expected, actual)| expected == actual.as_str())
    })?;
    if rule["exactArguments"] != true || rule["lightExempt"] != true
        || rule["operation"] != "tool-query" || rule["kind"] != "script"
    {
        return None;
    }
    let mut live = read(std::str::from_utf8(bytes).ok()?)?;
    let mut selected = selected_tool(&live, name)?.clone();
    selected["summary"] = owner["summary"].clone();
    if selected != *owner {
        return None;
    }
    live["messages"]["execUsage"] = compiled["messages"]["execUsage"].clone();
    let (active, authority) = (live.as_object()?, compiled.as_object()?);
    (active.len() == authority.len()
        && authority.iter().all(|(key, value)| key == "tools" || active.get(key) == Some(value)))
        .then_some(compiled)
}

/// 🪪️ Allows an exact compiled native query when its tool and shared execution authority are unchanged.
pub fn observe_query_execution(bytes: &[u8], command: &str, arguments: &[String]) -> ExecutionObservation {
    if bytes == SOURCE.as_bytes() {
        return ExecutionObservation::Trusted(authored());
    }
    scoped_query(bytes, command, arguments).map(ExecutionObservation::Trusted)
        .unwrap_or_else(|| observe_execution(bytes))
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

#[cfg(test)]
#[test]
fn execution_registry_keeps_the_compiled_authority() {
    let compiled = authored();
    let cases: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/📖️registry/authority.json")).unwrap();
    for case in cases {
        let source = match case["edit"].as_str().unwrap_or_default() {
            "original" => SOURCE.to_owned(),
            "compact" => compiled.to_string(),
            "duplicate" => SOURCE.replacen(case["needle"].as_str().unwrap(), case["replacement"].as_str().unwrap(), 1),
            edit => {
                let mut live = compiled.clone();
                let entry = if let Some(id) = case["tool"].as_str() {
                    live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == id).unwrap()
                } else { &mut live };
                let field = entry.pointer_mut(case["pointer"].as_str().unwrap()).unwrap();
                if edit == "reverse" { field.as_array_mut().unwrap().reverse(); } else { *field = case["value"].clone(); }
                live.to_string()
            }
        };
        if let Some(language) = case["replyLocale"].as_str() {
            assert_eq!(exec_usage(source.as_bytes(), language).as_deref(), case["value"].as_str());
        }
        let actual = execution(source.as_bytes());
        if case["rules"] == true {
            let policy = actual.expect("live capacity rules are governed by the checkout");
            let live: Value = serde_json::from_str(&source).unwrap();
            let rules = |registry: &Value| registry["tools"].as_array().unwrap().iter().map(|tool| tool["capacity"]["rules"].clone()).collect::<Vec<_>>();
            assert_eq!(rules(policy), rules(&live), "{}", case["id"]);
            assert_ne!(rules(policy), rules(compiled), "{}", case["id"]);
            assert!(std::ptr::eq(policy, execution(source.as_bytes()).unwrap()));
            continue;
        }
        assert_eq!(actual, (case["allow"] == true).then_some(compiled), "{}", case["id"]);
        if let Some(policy) = actual { assert!(std::ptr::eq(policy, compiled)); }
    }
}

#[cfg(test)]
#[test]
fn execution_observation_preserves_the_compiled_trust_boundary() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/📖️registry/observation.json")).unwrap();
    for row in cases {
        let changed;
        let bytes = match row["input"].as_str().unwrap() {
            "authored" => SOURCE.as_bytes(),
            "formatting" => { changed = authored().to_string(); changed.as_bytes() }
            "operational" => {
                let mut live = authored().clone();
                live["tools"][0]["commands"][0] = "uncompiled-command".into();
                changed = live.to_string();
                changed.as_bytes()
            }
            "literal" => row["text"].as_str().unwrap().as_bytes(),
            input => panic!("unknown registry observation {input}"),
        };
        let observed = match observe_execution(bytes) {
            ExecutionObservation::Trusted(registry) => {
                assert!(std::ptr::eq(registry, authored()));
                "trusted"
            }
            ExecutionObservation::Changed => "changed",
            ExecutionObservation::Unavailable => "unavailable",
        };
        assert_eq!(observed, row["expected"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[cfg(test)]
#[test]
fn exact_queries_require_their_own_compiled_authority() {
    let cases: Vec<(String, String, String, Vec<String>, bool)> =
        serde_json::from_str(include_str!("../🧪️tests/📖️registry/query-observation.json")).unwrap();
    for (name, edit, command, arguments, expected) in cases {
        let mut live = authored().clone();
        match edit.as_str() {
            "remove-other" => live["tools"].as_array_mut().unwrap().retain(|row| row["id"] != "ffmpeg"),
            "reverse" => live["tools"].as_array_mut().unwrap().reverse(),
            "other-environment" => {
                let other = live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "git").unwrap();
                other["environment"]["set"]["FIXTURE_QUERY"] = "changed".into();
            }
            "owner-environment" => {
                let owner = live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "cargo").unwrap();
                owner["environment"]["set"]["FIXTURE_QUERY"] = "changed".into();
            }
            "global-environment" => live["environment"]["base"].as_array_mut().unwrap().push("FIXTURE_QUERY".into()),
            "owner-capacity" => {
                let owner = live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "cargo").unwrap();
                owner["capacity"]["rules"][0]["lightExempt"] = true.into();
                live["tools"].as_array_mut().unwrap().reverse();
            }
            "owner-id" => {
                let other = live["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "git").unwrap();
                other["id"] = "rustc".into();
            }
            "duplicate" => {
                let first = live["tools"][0].clone();
                live["tools"].as_array_mut().unwrap().push(first);
            }
            _ => panic!("unknown query registry edit: {edit}"),
        }
        let source = live.to_string();
        assert!(matches!(observe_execution(source.as_bytes()), ExecutionObservation::Changed), "{name}");
        let selected = observe_query_execution(source.as_bytes(), &command, &arguments);
        assert_eq!(matches!(selected, ExecutionObservation::Trusted(_)), expected, "{name}");
        if let ExecutionObservation::Trusted(policy) = selected {
            assert!(std::ptr::eq(policy, authored()), "{name}");
        }
    }
}
