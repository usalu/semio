//! 🎯️ Decides named placement over observations admitted by the fleet request owner.

use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator};
use serde_json::{json, Value};
use std::{ffi::OsString, io::{self, Read, Write}, sync::LazyLock};

#[path = "🏅️ranking/🦀️.rs"]
mod ranking;

const SCHEMA: &str = include_str!("🔣️.json");
const CHECKOUT: &str = include_str!("../../🔬️checkout-test/🧬️schema/🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("named placement schema"));
static PLATFORMS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(CHECKOUT).expect("checkout schema")["definitions"]["ExecutionPlatform"]["enum"].clone());
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let definitions = &CONTRACT["definitions"];
    let request = json!({"definitions":{
        "Properties": definitions["Properties"], "Registration": definitions["Registration"],
        "Observation": definitions["Observation"], "Request": definitions["Request"]
    },"$ref":"#/definitions/Request"});
    OwnedJsonSchemaValidator::compile(&request.to_string()).expect("named placement request validator")
});

fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

fn maximum_bytes() -> usize { protocol()["maximumBytes"].as_u64().expect("named placement input bound") as usize }

/// 📋️ Applies named placement's registration and platform checks to one scheduler roster.
pub fn scheduler_registration(worker: &str, records: &Value) -> Result<(), &'static str> {
    let rows = records.as_array().ok_or("invalid")?;
    if rows.iter().any(|row| row["origin"].as_str().is_none_or(str::is_empty)
        || row["concurrency"].as_f64().is_none() || row["running"].as_f64().is_none()) { return Err("invalid"); }
    let properties = |row: &Value, key: &str| {
        row["properties"].as_array().into_iter().flatten()
            .filter(|property| property["name"] == protocol()["property"][key])
            .filter_map(|property| property["value"].as_str())
            .map(|value| if value.encode_utf16().count() <= protocol()["maximumPropertyLength"].as_u64().unwrap() as usize { value } else { "" })
            .take(protocol()["maximumProperties"].as_u64().unwrap() as usize)
            .map(str::to_owned).collect::<Vec<_>>()
    };
    let registrations: Vec<_> = rows.iter().filter(|row| row["origin"] == worker).take(2)
        .map(|row| json!({"os":properties(row, "os"),"arch":properties(row, "arch")})).collect();
    let request = json!({"version":protocol()["version"],"kind":"platform","observation":{"state":"observed","registrations":registrations}});
    let result = receive(request.to_string().as_bytes()).ok_or("invalid")?;
    match result["fault"].as_str() {
        None => Ok(()),
        Some("worker-registration-missing") => Err("missing"),
        Some("worker-registration-ambiguous") => Err("ambiguous"),
        Some("worker-platform-invalid") => Err("invalid-platform"),
        _ => Err("invalid"),
    }
}

fn platform(observation: &JsonValue) -> Result<String, &'static str> {
    match observation["state"].as_str() {
        Some("timeout") => return Err("worker-observation-timeout"),
        Some("missing") => return Err("worker-observation-missing"),
        _ => {},
    }
    let row = match observation["registrations"].as_array().expect("validated registrations").as_slice() {
        [] => return Err("worker-registration-missing"),
        [row] => row,
        _ => return Err("worker-registration-ambiguous"),
    };
    let invalid = "worker-platform-invalid";
    let host = &CONTRACT["definitions"]["Host"]["const"];
    let normalized = |name: &str| {
        let [value] = row[name].as_array()?.as_slice() else { return None };
        host[name].get(value.as_str()?)?.as_str()
    };
    let value = format!("{}-{}", normalized("os").ok_or(invalid)?, normalized("arch").ok_or(invalid)?);
    if PLATFORMS.as_array().expect("checkout platform enum").iter().any(|entry| entry.as_str() == Some(value.as_str())) { Ok(value) }
    else { Err(invalid) }
}

fn decide(request: &JsonValue) -> Value {
    let version = &protocol()["version"];
    let fault = |code| json!({"version":version,"fault":code});
    if request["kind"].as_str() == Some("platform") {
        return match platform(&request["observation"]) {
            Ok(value) => json!({"version":version,"platform":value}),
            Err(code) => fault(code),
        };
    }
    match (request["ready"].as_bool(), request["claimed"].as_bool()) {
        (Some(false), _) => fault("worker-checkout-unavailable"),
        (_, Some(true)) => fault("worker-claimed"),
        _ => json!({"version":version,"selected":true}),
    }
}

fn receive(input: &[u8]) -> Option<Value> {
    let request = parse_bounded_buffer(std::str::from_utf8(input).ok()?, JsonBufferBounds::for_bytes(maximum_bytes()), &|| false).ok()?;
    REQUEST.validate_value(&request).ok()?;
    Some(decide(&request))
}

/// 🔌️ Receives one bounded placement decision request and emits one closed result.
pub fn try_run(args: &[OsString]) -> Option<i32> {
    if let Some(code) = ranking::try_run(args) { return Some(code); }
    let [argument] = args else { return None };
    if argument != protocol()["argument"].as_str()? { return None; }
    let mut input = Vec::new();
    if io::stdin().lock().take(maximum_bytes() as u64 + 1).read_to_end(&mut input).is_err() || input.len() > maximum_bytes() { return Some(2); }
    let Some(result) = receive(&input) else { return Some(2) };
    Some(if writeln!(io::stdout().lock(), "{result}").is_ok() { 0 } else { 1 })
}

#[cfg(test)]
#[test]
fn named_decisions_match_the_neutral_fixture() {
    let fixtures: Value = serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
    for row in fixtures.as_array().unwrap() {
        let actual = receive(row["request"].to_string().as_bytes()).unwrap_or(Value::Null);
        assert_eq!(actual, row["result"], "{}", row["id"]);
    }
    assert!(receive(br#"{"version":1,"version":1,"kind":"placement","ready":true,"claimed":false}"#).is_none());
}
