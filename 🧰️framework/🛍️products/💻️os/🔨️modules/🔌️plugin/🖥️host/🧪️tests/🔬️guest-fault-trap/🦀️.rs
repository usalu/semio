//! 🩹️ The wasmtime host turns a guest's `pure.report-fault` into the typed `TurnFault::Guest` it reported.

use semio_plugin_guest_contract::TurnFault;
use semio_plugin_host_guest_runtime::classify_guest_trap;

/// 🩹️ A guest that reported its panic through `pure.report-fault` ends the call as that typed fault, never as `Trapped(<backtrace>)`.
#[test]
fn a_reported_guest_panic_is_its_typed_fault_not_an_unreachable_trap() {
    let wire = br#"{"origin":"plugin","code":"plugin.guest-panic","severity":"error","message":"shared original alias must retire or transfer","retainedProgress":{"copiedItems":0,"copiedBytes":0,"retainedCapacityBytes":0,"releasedBytes":0},"params":{"export":"reactor.poll","event":"timer"},"retryable":false}"#;
    let reported = semio_plugin_host_operation::report_guest_fault(wire).unwrap_err().context("error while executing at wasm backtrace:\n    0: 0x30da925 - guest!report");
    let TurnFault::Guest(classified) = classify_guest_trap(&reported) else { panic!("a reported guest panic must be TurnFault::Guest") };
    assert_eq!((classified.code.0.as_str(), classified.message.as_str()), ("plugin.guest-panic", "shared original alias must retire or transfer"));
    let params = classified.params.as_deref().expect("the panic params survive the trap");
    assert_eq!((params.get("export"), params.get("event")), (Some("reactor.poll"), Some("timer")));
}
