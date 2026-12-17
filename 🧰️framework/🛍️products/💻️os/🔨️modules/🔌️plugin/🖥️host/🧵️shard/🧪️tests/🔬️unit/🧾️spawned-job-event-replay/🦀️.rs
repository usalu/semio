/// 🧾️ The ledger rows are the replay of the facts a drive states, the very fixture the TypeScript drive's events are checked against.

#[cfg(test)]
mod spawned_job_event_replay {
    use semio_plugin_host_shard::{decode_job_event, JobEvent, JobLedger};
    use std::sync::Arc;

    fn fixture() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🧾️job-events/🧫️fixtures/🔣️.json")).expect("job event vectors")
    }

    #[test]
    fn replaying_the_fixture_events_yields_the_pinned_rows_including_the_memory_renewal_wait() {
        let fixture = fixture();
        let mut ledger = JobLedger::new();
        for (event, expected) in fixture["events"].as_array().unwrap().iter().zip(fixture["rows"].as_array().unwrap()) {
            let decoded = decode_job_event(event.to_string().as_bytes()).expect("a fixture event decodes");
            ledger.apply(decoded, |_| Arc::new(|| {}));
            let rows: Vec<serde_json::Value> = ledger.snapshot().iter().map(|row| serde_json::json!({ "key": row.job.key, "kind": row.job.kind, "steps": row.steps, "waiting": row.waiting })).collect();
            assert_eq!(&serde_json::Value::Array(rows), expected, "{event}");
        }
    }

    #[test]
    fn malformed_unknown_and_oversized_events_are_refused() {
        for bytes in [&b"{}"[..], br#"{"event":"paused","key":"a#1"}"#, br#"{"event":"waiting"}"#, br#"{"event":"waiting","key":"a#1","extra":1}"#, br#"{"event":"started","key":"a#1","pluginId":"","actorId":"a","instanceId":0,"job":"18446744073709551616","kind":"k","atMs":0}"#, b"not json"] {
            assert_eq!(decode_job_event(bytes), None, "{}", String::from_utf8_lossy(bytes));
        }
        assert!(matches!(decode_job_event(br#"{"event":"finished","key":"a#1"}"#), Some(JobEvent::Finished { .. })));
    }
}
