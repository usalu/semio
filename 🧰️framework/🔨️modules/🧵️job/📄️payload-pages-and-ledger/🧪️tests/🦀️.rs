//! 🪦️ A failing law with a live retained payload reports its own panic and never aborts the process.

use super::*;
use std::cell::RefCell;

thread_local! {
    static HELD: RefCell<Option<RetainedJobPayload>> = const { RefCell::new(None) };
}

fn live_payload() -> RetainedJobPayload {
    let mut payload = RetainedJobPayload::empty(JobPayloadStream::Preview);
    payload.ledger = ManuallyDrop::new(Some(Arc::new(JobPayloadOperationLedger::new(OperationId(1), Generation(1)))));
    payload
}

fn message(error: Box<dyn std::any::Any + Send>) -> String {
    error.downcast_ref::<String>().cloned().or_else(|| error.downcast_ref::<&str>().map(|text| text.to_string())).unwrap_or_default()
}

#[test]
fn failing_law_reports_its_own_panic_when_the_live_payload_sits_in_thread_local_storage() {
    let outcome = std::thread::spawn(|| {
        HELD.with(|held| *held.borrow_mut() = Some(live_payload()));
        panic!("law assertion failed");
    })
    .join();
    assert_eq!(message(outcome.unwrap_err()), "law assertion failed");
}

#[test]
fn failing_law_reports_its_own_panic_when_the_live_payload_unwinds() {
    let outcome = std::thread::spawn(|| {
        let _payload = live_payload();
        panic!("law assertion failed");
    })
    .join();
    assert_eq!(message(outcome.unwrap_err()), "law assertion failed");
}

#[test]
fn abandoning_a_live_payload_on_a_healthy_thread_still_fails_loudly() {
    let outcome = std::thread::spawn(|| drop(live_payload())).join();
    assert_eq!(message(outcome.unwrap_err()), "retained job payload abandoned original pages or operation ledger");
}
