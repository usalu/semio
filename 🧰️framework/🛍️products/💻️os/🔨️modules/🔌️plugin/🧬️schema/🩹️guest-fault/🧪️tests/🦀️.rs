//! 🩹️ Guest panic faults: the language-neutral vectors' faults are exactly what the guest encodes, and a real native panic
//! inside an entered export reaches the installed `pure` host as that typed fault with export, event and location.

use super::*;
use semio_framework_value::serde_json::{self, Value};
use std::cell::RefCell;
use std::rc::Rc;

const VECTORS: &str = include_str!("🔣️.json");

fn projection(fault: &Value) -> Value {
    serde_json::json!({ "origin": fault["origin"], "code": fault["code"], "message": fault["message"], "params": fault["params"], "retryable": fault["retryable"] })
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

#[test]
fn every_vector_fault_is_what_the_guest_encodes() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let location = case["location"].as_object().map(|location| (location["file"].as_str().unwrap(), location["line"].as_u64().unwrap() as u32, location["column"].as_u64().unwrap() as u32));
        let call = GuestCallContext { export: leak(case["export"].as_str().unwrap()), event: case["event"].as_str().map(leak) };
        let fault = guest_panic_fault(case["message"].as_str().unwrap(), location, call);
        let encoded: Value = serde_json::from_slice(&semio_framework_diagnostic::encode_fault_bytes(&fault)).unwrap();
        assert_eq!(projection(&encoded), case["fault"], "{}", case["name"]);
        let decoded: Value = serde_json::from_slice(&semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::decode_fault_bytes(&semio_framework_diagnostic::encode_fault_bytes(&fault)))).unwrap();
        assert_eq!(projection(&decoded), case["fault"], "{} survives a host decode", case["name"]);
    }
}

#[derive(Default)]
struct Recorder(RefCell<Vec<Vec<u8>>>);

impl crate::pure::NativePureHost for Recorder {
    fn log(&self, _: &str, _: &str) {}
    fn now_ms(&self) -> i64 { 0 }
    fn operation_clock_us(&self, _: u64) -> Option<u64> { None }
    fn actor_execution_clock_us(&self, _: u64) -> Option<u64> { None }
    fn trace_span(&self, _: &str) {}
    fn original_query_actor(&self, _index: u32) -> i32 { -1 }
    fn operation_begin(&self) -> Result<u64, u32> { Err(6) }
    fn operation_progress(&self, _: u64, _: u64, _: u64) -> u32 { 6 }
    fn operation_allocation(&self, _: u64, _: u64, _: u64, _: u64) -> u32 { 6 }
    fn operation_reserve_return(&self, _: crate::pure::OperationReturnAllocation, _: u64) -> u32 { 6 }
    fn operation_finish(&self, _: u64) -> u32 { 6 }
    fn report_fault(&self, fault: &[u8]) { self.0.borrow_mut().push(fault.to_vec()) }
}

#[test]
fn a_native_panic_inside_an_export_reaches_the_host_as_its_typed_fault() {
    let recorder = Rc::new(Recorder::default());
    let _host = crate::pure::install_native_host(recorder.clone());
    let line = line!() + 4;
    let outcome = std::panic::catch_unwind(|| {
        let _call = enter("reactor.poll");
        note_event("timer");
        panic!("deliberate guest panic");
    });
    assert!(outcome.is_err());
    assert_eq!(current(), GuestCallContext { export: "", event: None }, "the unwound call restores the idle context");
    let reported = recorder.0.borrow();
    assert_eq!(reported.len(), 1);
    let fault = semio_framework_diagnostic::decode_fault_bytes(&reported[0]);
    assert_eq!(fault.code.0, GUEST_PANIC_CODE);
    assert_eq!(fault.message, "deliberate guest panic");
    let params = fault.params.as_deref().unwrap();
    assert_eq!((params.get("export"), params.get("event"), params.get("line")), (Some("reactor.poll"), Some("timer"), Some(line.to_string().as_str())));
    assert!(params.get("file").is_some_and(|file| file.ends_with("🦀️.rs")));
}
