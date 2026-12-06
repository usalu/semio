//! 🧪️ Checks the report and REAPI decoder against the language-neutral observation.

use super::{local_only, object, parse, render, Arguments, Value};
use semio_framework_pack_json::to_string;

const ENDPOINT: &str = "http://127.0.0.1:8980";
const SCHEDULER: &str = "http://127.0.0.1:8981";

#[test]
fn current_fleet_capabilities_are_decoded_from_raw_protobuf() {
    let fixture = parse(include_str!("🧫️fixtures/status.json")).unwrap();
    let frame = object([
        ("version", 1u64.into()),
        ("resolution", object([("endpoint", ENDPOINT.into()), ("endpointFrom", "fleet-facts".into()), ("factsGeneration", 13u64.into())])),
        ("scheduler", SCHEDULER.into()),
        ("grpc", object([("milliseconds", 9u64.into()), ("bytes", fixture["capabilitiesHex"].clone()), ("detail", "".into())])),
        ("server", "{\"unexpected\":true}".into()),
    ]);
    let env = |name: &str| (name == "SEMIO_REMOTE_EXECUTION_WORKER_TOKEN").then(|| "private-token".to_owned());
    let output = render(Some(to_string(&frame).as_bytes()), &Arguments::default(), &env, &||false).unwrap();
    let result = parse(&output).unwrap();
    assert_eq!(result["grpc"], fixture["grpc"]);
    assert_eq!(result["contract"]["endpoint"], ENDPOINT);
    assert_eq!(result["resolution"]["endpointFrom"], "fleet-facts");
    assert_eq!(result["resolution"]["factsGeneration"].as_u64(), Some(13));
    assert_eq!(result["token"]["present"], Value::Bool(true));
    assert_eq!(result["server"], Value::Null);
    assert!(!output.contains("private-token"));
    let inconsistent = |name: &str| (name == "SEMIO_REMOTE_EXECUTION_ENDPOINT").then(|| "http://elsewhere:8980".to_owned());
    assert!(render(Some(to_string(&frame).as_bytes()), &Arguments::default(), &inconsistent, &||false).is_err());
    assert!(render(Some(to_string(&frame).as_bytes()), &Arguments::default(), &env, &||true).is_err());
}

#[test]
fn join_only_retains_its_scheduler_and_unconfigured_report() {
    let join = Arguments::parse(&[], &["--join".to_owned(), SCHEDULER.to_owned()]).unwrap();
    let env = |_: &str| None;
    assert!(local_only(&Arguments::default(), true, &env));
    assert!(!local_only(&join, true, &env));
    let frame = object([
        ("version", 1u64.into()), ("resolution", Value::Null), ("scheduler", SCHEDULER.into()), ("grpc", Value::Null), ("server", Value::Null),
    ]);
    let result = parse(&render(Some(to_string(&frame).as_bytes()), &join, &env, &||false).unwrap()).unwrap();
    assert_eq!(result["configured"], Value::Bool(false));
    assert_eq!(result["scheduler"], SCHEDULER);
    assert_eq!(result["resolution"], Value::Null);
    let result = parse(&render(None, &Arguments::default(), &env, &||false).unwrap()).unwrap();
    assert_eq!(result["scheduler"], Value::Null);
    assert_eq!(result["grpc"], Value::Null);
}

#[test]
fn malformed_packed_capabilities_and_observation_fields_are_bounded() {
    let failed = super::capabilities::status(&[0x0a, 0x03, 0x0a, 0x01, 0x80], 1);
    assert!(failed.is_err());
    let frame = br#"{"version":1,"resolution":null,"scheduler":null,"grpc":null,"server":null,"credential":"unexpected"}"#;
    assert!(render(Some(frame), &Arguments::default(), &|_|None, &||false).is_err());
}

#[test]
fn explicitly_configured_status_uses_only_the_authored_loopback_scope() {
    let fixture = super::parse(include_str!("loopback-status.json")).unwrap();
    let route = &super::WIRE_VALUE["definitions"]["LoopbackSchedulerRead"]["const"];
    assert_eq!(route["method"], fixture["method"]);
    assert_eq!(route["path"], fixture["path"]);
    for row in fixture["cases"].as_array().unwrap() {
        let join = row["address"].as_str().or_else(||fixture["address"].as_str()).unwrap();
        let args = super::Arguments { join: Some(join.into()), language: None };
        let env = |name: &str| row["environment"][name].as_str().map(str::to_owned);
        let local = super::LoopbackStatus::select(&args, true, &env);
        if row["retained"] == true {
            assert!(local.is_none(), "{}", row["name"]);
        } else {
            assert_eq!(local.unwrap().local.bearer.as_deref(), row["bearer"].as_str(), "{}", row["name"]);
        }
        assert!(super::LoopbackStatus::select(&args, false, &env).is_none());
    }
}
