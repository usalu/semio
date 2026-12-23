//! 🧪️ Partial results on a job, and the end of a run in which nothing moves.

use super::*;
use std::time::Duration;

/// 🖼️ The frame a guest publishes for one authored envelope: its payload moves to the body and the header keeps its length.
fn framed(envelope: &serde_json::Value) -> Vec<u8> {
    let mut header = envelope.clone();
    let payload: Option<Vec<u8>> = serde_json::from_value(envelope["canonicalPayload"].clone()).unwrap();
    header["canonicalPayload"] = serde_json::json!(payload.as_ref().map(Vec::len));
    semio_framework::encode_inference_frame(header.to_string().as_bytes(), &[payload.as_deref().unwrap_or_default()]).unwrap()
}

const PACE: InferenceWatchPace = InferenceWatchPace { stall: Duration::from_millis(200), tick: Duration::from_millis(5) };

#[test]
fn a_job_shows_the_newest_partial_and_why_one_is_missing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let jobs = JobRegistry::new();
        let job = jobs.begin_worker_owned("inference.run");
        let cancel = InferenceCancel::default();
        for envelope in case["envelopes"].as_array().unwrap() {
            cancel.publish_partial(&framed(envelope));
            relay_inference_partial(&jobs, &job, &cancel.partial().unwrap());
        }
        let snapshot = jobs.snapshot(&job).unwrap().to_json();
        assert_eq!(snapshot.get("partial").cloned().map_or(serde_json::Value::Null, unwrapped), case["partial"], "{}", case["name"]);
        let notes: Vec<_> = jobs.events(&job, 0, 64).unwrap().events.into_iter().filter(|event| !["accepted", "progress"].contains(&event.kind.as_str())).map(|event| event.kind).collect();
        assert_eq!(serde_json::json!(notes), case["notes"], "{}", case["name"]);
    }
}

/// 🎁️ The corpus names each partial by the value it carries; the value itself travels only inside the envelope.
fn unwrapped(mut partial: serde_json::Value) -> serde_json::Value {
    let members = partial.as_object_mut().unwrap();
    assert!(!members.contains_key("payload"));
    let untrusted = members.remove("untrusted").unwrap();
    assert!(untrusted.is_null() || untrusted["provenance"]["source"] == "capability-output");
    members.insert("payload".into(), untrusted["content"].clone());
    partial
}

#[test]
fn a_partial_survives_cancellation_and_never_becomes_the_result() {
    let jobs = JobRegistry::new();
    let job = jobs.begin_worker_owned("inference.run");
    let cancel = InferenceCancel::default();
    let (_, stalled) = watch_guest_inference(&jobs, &job, &cancel, PACE, || (), || {
        cancel.publish_partial(&framed(&serde_json::json!({ "complete": false, "canonicalPayload": [49], "diagnostics": [] })));
        jobs.request_cancel(&job).unwrap();
    });
    jobs.mark_cancelled(&job);
    let snapshot = jobs.snapshot(&job).unwrap().to_json();
    assert!(!stalled);
    assert_eq!(snapshot["status"], "CANCELLED");
    assert_eq!(snapshot["partial"]["untrusted"]["content"], 1);
    assert_eq!(snapshot["result"], serde_json::Value::Null);
}

#[test]
fn a_run_ends_only_when_nothing_moves() {
    let jobs = JobRegistry::new();
    let silent = jobs.begin_worker_owned("inference.run");
    let cancel = InferenceCancel::default();
    let (_, stalled) = watch_guest_inference(&jobs, &silent, &cancel, PACE, || (), || {
        while !cancel.activation().cancel().is_cancelled_now() {
            std::thread::sleep(PACE.tick);
        }
    });
    assert!(stalled);
    let busy = jobs.begin_worker_owned("inference.run");
    let cancel = InferenceCancel::default();
    let (cancelled, stalled) = watch_guest_inference(&jobs, &busy, &cancel, PACE, || (), || {
        let started = std::time::Instant::now();
        while started.elapsed() < PACE.stall * 3 {
            cancel.count_turn();
            std::thread::sleep(PACE.tick);
        }
        cancel.activation().cancel().is_cancelled_now()
    });
    assert!(!stalled && !cancelled);
}
