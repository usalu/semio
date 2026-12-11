//! 🧯️ A failed guest job reaches the host as its decoded structured fault, never as stringified wire bytes. Replays `🔣️.json`.

use super::*;
use semio_framework_value::DslValue;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("guest job failure fixture")
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex byte")).collect()
}

fn guest_fault(error: PluginHostError) -> semio_framework_diagnostic::Fault {
    match error {
        PluginHostError::GuestFault(fault) => *fault,
        other => panic!("expected the decoded guest fault, got {other:?}"),
    }
}

#[test]
fn a_pack_encoded_guest_fault_decodes_to_its_code_and_message() {
    let law = law();
    let kind = law["kind"].as_str().expect("job kind");
    for case in law["faults"].as_array().expect("fault cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let pack = store::pack_rt::encode_wire_value(&DslValue::from(&case["wire"]));
        let fault = guest_fault(guest_job_failure(kind, &pack));
        assert_eq!(fault.code.0, case["expect"]["code"].as_str().unwrap_or_default(), "{name}");
        assert_eq!(fault.message, case["expect"]["message"].as_str().unwrap_or_default(), "{name}");
        assert_eq!(fault.retryable, case["wire"]["retryable"].as_bool().unwrap_or_default(), "{name}");
        let shown = guest_job_failure(kind, &pack).to_string();
        assert_eq!(shown, format!("{}: {}", fault.code.0, fault.message), "{name}");
        assert!(shown.chars().all(|character| !character.is_control()), "{name}: no raw wire bytes in `{shown}`");
    }
}

#[test]
fn the_pack_and_the_canonical_json_wire_decode_to_the_same_fault() {
    let law = law();
    let kind = law["kind"].as_str().expect("job kind");
    for case in law["faults"].as_array().expect("fault cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let from_json = guest_fault(guest_job_failure(kind, &serde_json::to_vec(&case["wire"]).expect("json wire")));
        let from_pack = guest_fault(guest_job_failure(kind, &store::pack_rt::encode_wire_value(&DslValue::from(&case["wire"]))));
        assert_eq!((from_json.code, from_json.message, from_json.retryable), (from_pack.code, from_pack.message, from_pack.retryable), "{name}");
    }
}

#[test]
fn undecodable_fault_bytes_stay_bounded_escaped_text() {
    let law = law();
    let kind = law["kind"].as_str().expect("job kind");
    for case in law["undecodable"].as_array().expect("undecodable cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let shown = match guest_job_failure(kind, &hex(case["bytesHex"].as_str().unwrap_or_default())) {
            PluginHostError::Plugin(message) => message,
            other => panic!("{name}: expected a plain plugin failure, got {other:?}"),
        };
        assert!(shown.contains(kind), "{name}: {shown}");
        assert!(shown.chars().all(|character| !character.is_control()), "{name}: no raw bytes in `{shown}`");
    }
}
