//! 🎞️ The guest trace replayer: every shared projection vector reads as its WIT type and projects back unchanged (the browser recorder
//! runs the same file), and a recorded trace of a small component replays, reproduces its recorded trap, and names a divergence.
//! `SEMIO_GUEST_TRACE=<trace.json> SEMIO_GUEST_COMPONENT=<component.wasm>` replays a browser recording and fails with its first fault.

use super::*;

const VECTORS: &str = include_str!("../../../../🧬️schema/🎞️guest-trace/🧪️tests/🔣️.json");

const CALC: &str = r#"(component
  (import "host" (instance $host (export "now" (func (result u64)))))
  (core func $now (canon lower (func $host "now")))
  (core module $m
    (import "host" "now" (func $now (result i64)))
    (func (export "add") (param i64) (result i64) local.get 0 call $now i64.add)
    (func (export "boom") unreachable))
  (core instance $hi (export "now" (func $now)))
  (core instance $i (instantiate $m (with "host" (instance $hi))))
  (func $add (param "x" u64) (result u64) (canon lift (core func $i "add")))
  (func $boom (canon lift (core func $i "boom")))
  (instance $calc (export "add" (func $add)) (export "boom" (func $boom)))
  (export "test:replay/calc" (instance $calc)))"#;

fn notation(value: &Value) -> TraceType {
    let pairs = |value: &Value| value.as_array().unwrap().iter().map(|pair| (pair[0].as_str().unwrap().to_owned(), pair[1].clone())).collect::<Vec<_>>();
    let optional = |value: &Value| (!value.is_null()).then(|| notation(value));
    match value {
        Value::String(name) => match name.as_str() {
            "bool" => TraceType::Bool, "u8" => TraceType::U8, "u32" => TraceType::U32, "u64" => TraceType::U64, "s64" => TraceType::S64,
            "f64" => TraceType::F64, "char" => TraceType::Char, "string" => TraceType::String,
            other => panic!("unknown vector type {other}"),
        },
        Value::Object(fields) => {
            let (kind, inner) = fields.iter().next().unwrap();
            match kind.as_str() {
                "list" => TraceType::List(Box::new(notation(inner))),
                "option" => TraceType::Option(Box::new(notation(inner))),
                "record" => TraceType::Record(pairs(inner).into_iter().map(|(name, ty)| (name, notation(&ty))).collect()),
                "variant" => TraceType::Variant(pairs(inner).into_iter().map(|(name, ty)| (name, optional(&ty))).collect()),
                "tuple" => TraceType::Tuple(inner.as_array().unwrap().iter().map(notation).collect()),
                "enum" => TraceType::Enum(inner.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect()),
                "flags" => TraceType::Flags(inner.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect()),
                "result" => TraceType::Result(optional(&inner[0]).map(Box::new), optional(&inner[1]).map(Box::new)),
                other => panic!("unknown vector type {other}"),
            }
        }
        other => panic!("unknown vector type {other}"),
    }
}

#[test]
fn every_vector_reads_as_its_type_and_projects_back_unchanged() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let ty = notation(&case["type"]);
        let val = json_to_val(&ty, &case["value"]).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
        assert_eq!(val_to_json(&ty, &val).unwrap(), case["value"], "{}", case["name"]);
    }
    for case in vectors["refusals"].as_array().unwrap() {
        assert!(json_to_val(&notation(&case["type"]), &case["value"]).is_err(), "{} must be refused", case["name"]);
    }
}

#[test]
fn jco_names_follow_the_bridge() {
    assert_eq!((jco_name("operation-reserve-return"), jco_name("u64-list"), jco_name("poll")), ("operationReserveReturn".into(), "u64List".into(), "poll".into()));
}

fn trace(calls: Value) -> Value {
    serde_json::json!({ "schema": GUEST_TRACE_SCHEMA, "actorId": "calc#1", "activationGeneration": { "$int": "1" }, "component": null, "wasmSha256": null, "truncated": false, "calls": calls })
}

fn add(seq: u64, x: u64, outcome: Value) -> Value {
    serde_json::json!({ "seq": seq, "side": "export", "interface": "calc", "function": "add", "args": [{ "$int": x.to_string() }], "outcome": outcome })
}

fn now(seq: u64, answer: u64) -> Value {
    serde_json::json!({ "seq": seq, "side": "import", "interface": "host", "function": "now", "args": [], "outcome": { "ok": { "$int": answer.to_string() } } })
}

fn replay(calls: Value) -> Result<ReplayReport, ReplayFault> {
    semio_framework_async::block_on(replay_guest_trace(CALC.as_bytes(), &trace(calls)))
}

#[test]
fn a_recorded_trace_replays_with_the_recorded_import_answers() {
    let report = replay(serde_json::json!([add(0, 2, serde_json::json!({ "ok": { "$int": "7" } })), now(1, 5), add(2, 1, serde_json::json!({ "ok": { "$int": "10" } })), now(3, 9)])).unwrap();
    assert_eq!(report, ReplayReport { replayed: 2, fault: None, unsettled: None });
}

#[test]
fn a_recorded_trap_reproduces_as_a_typed_fault_naming_its_call() {
    let report = replay(serde_json::json!([add(0, 2, serde_json::json!({ "ok": { "$int": "7" } })), now(1, 5), { "seq": 2, "side": "export", "interface": "calc", "function": "boom", "args": [], "outcome": { "trap": "unreachable" } }])).unwrap();
    let fault = report.fault.unwrap();
    assert_eq!((fault.call, fault.export.as_str(), fault.kind, fault.reproduces_recording), (2, "calc.boom", ReplayFaultKind::Trap, true));
}

#[test]
fn another_outcome_or_an_unrecorded_import_is_a_divergence() {
    let other = replay(serde_json::json!([add(0, 2, serde_json::json!({ "ok": { "$int": "8" } })), now(1, 5)])).unwrap().fault.unwrap();
    assert_eq!((other.call, other.kind, other.reproduces_recording), (0, ReplayFaultKind::Divergence, false));
    let unrecorded = replay(serde_json::json!([add(0, 2, serde_json::json!({ "ok": { "$int": "7" } }))])).unwrap().fault.unwrap();
    assert_eq!(unrecorded.kind, ReplayFaultKind::Divergence);
    assert!(unrecorded.detail.contains("import now"), "{unrecorded}");
}

#[test]
fn a_pending_export_is_replayed_and_named_unsettled() {
    let report = replay(serde_json::json!([add(0, 2, serde_json::json!({ "pending": true })), now(1, 5)])).unwrap();
    assert_eq!(report, ReplayReport { replayed: 1, fault: None, unsettled: Some(0) });
}

#[test]
fn other_component_bytes_and_truncated_traces_are_refused() {
    let mut foreign = trace(serde_json::json!([]));
    foreign["wasmSha256"] = Value::from("0".repeat(64));
    assert_eq!(semio_framework_async::block_on(replay_guest_trace(CALC.as_bytes(), &foreign)).unwrap_err().kind, ReplayFaultKind::Refused);
    let mut truncated = trace(serde_json::json!([]));
    truncated["truncated"] = Value::Bool(true);
    assert_eq!(semio_framework_async::block_on(replay_guest_trace(CALC.as_bytes(), &truncated)).unwrap_err().kind, ReplayFaultKind::Refused);
}

#[test]
fn replays_the_browser_trace_the_environment_names() {
    let (Ok(trace), Ok(component)) = (std::env::var("SEMIO_GUEST_TRACE"), std::env::var("SEMIO_GUEST_COMPONENT")) else { return };
    let trace: Value = serde_json::from_slice(&std::fs::read(&trace).unwrap()).unwrap();
    let report = semio_framework_async::block_on(replay_guest_trace(&std::fs::read(&component).unwrap(), &trace)).unwrap_or_else(|fault| panic!("{fault}"));
    eprintln!("[guest-trace] replayed {} export calls, unsettled {:?}", report.replayed, report.unsettled);
    if let Some(fault) = report.fault { panic!("{fault}") }
}
