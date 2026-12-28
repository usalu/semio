//! 🕵️ The stored audit lane leaves out pictures and nothing else.

use std::fs;
use crate::audit::{redact_error, redact_input, redact_message, AgentAuditEvent, AuditDecision, AuditSink, ClientInfo, FileAuditSink, SENSITIVE_KEYS};
use crate::errors::{GatewayError, GatewayErrorCode};
use serde_json::Value;

fn expanded(value: &Value) -> Value {
    match value {
        Value::Object(map) => match map.get("repeat") {
            Some(Value::String(text)) => Value::String(text.repeat(map["times"].as_u64().unwrap() as usize)),
            Some(Value::Array(items)) => Value::Array(std::iter::repeat_n(items, map["times"].as_u64().unwrap() as usize).flatten().cloned().collect()),
            _ => Value::Object(map.iter().map(|(key, value)| (key.clone(), expanded(value))).collect()),
        },
        Value::Array(items) => Value::Array(items.iter().map(expanded).collect()),
        other => other.clone(),
    }
}

fn law() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn only_a_real_picture_is_replaced_by_its_record() {
    for case in law()["cases"].as_array().unwrap() {
        let input = expanded(&case["input"]);
        let expected = case.get("redacted").cloned().unwrap_or_else(|| input.clone());
        assert_eq!(redact_input(&input, SENSITIVE_KEYS), expected, "{}", case["name"]);
    }
}

#[test]
fn an_error_message_loses_only_the_pictures_it_quotes() {
    for case in law()["messages"].as_array().unwrap() {
        let message = expanded(&case["message"]).as_str().unwrap().to_owned();
        let expected = case.get("redacted").and_then(Value::as_str).unwrap_or(&message).to_owned();
        assert_eq!(redact_message(message.clone()), expected, "{}", case["name"]);
        let error = redact_error(GatewayError::new(GatewayErrorCode::InputInvalid, message.clone()).with_details(serde_json::json!({ "quoted": message })));
        assert_eq!((error.message, error.details["quoted"].as_str().unwrap().to_owned()), (expected.clone(), expected), "{}", case["name"]);
    }
}

#[test]
fn a_replaced_picture_leaves_no_metadata_in_the_audit_file() {
    let law = law();
    let directory = std::env::temp_dir().join(format!("semio-mcp-audit-picture-bytes-{}", std::process::id()));
    let sink = FileAuditSink::new(&directory).unwrap();
    let mut payloads = Vec::new();
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case.get("redacted").is_some()) {
        payloads.extend(case["input"]["payload"].as_str().map(str::to_owned));
        sink.append(&AgentAuditEvent {
            invocation_id: "inv-picture".into(),
            ts_ms: 1,
            principal: "agent:local".into(),
            session: "sess_1".into(),
            capability: "draw.drawing.importImage".into(),
            input_hash: "hash".into(),
            input_redacted: redact_input(&case["input"], SENSITIVE_KEYS),
            decision: AuditDecision::Allowed,
            preview_hash: None,
            txn_id: None,
            edit_ids: Vec::new(),
            revision_before: None,
            revision_after: None,
            outcome: "committed".into(),
            error: None,
            duration_ms: 0,
            undo_token: None,
            client: ClientInfo { name: "test".into(), version: "1.0.0".into() },
        })
        .unwrap();
    }
    let stored = fs::read_to_string(sink.path()).unwrap();
    assert!(!stored.contains(law["marker"].as_str().unwrap()));
    assert!(!payloads.is_empty() && payloads.iter().all(|payload| !stored.contains(payload.as_str())));
    fs::remove_dir_all(&directory).ok();
}
