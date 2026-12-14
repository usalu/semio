use super::*;
use std::sync::atomic::AtomicU64;

const VECTORS: &str = include_str!("🔣️.json");

fn shape(stats: BTreeMap<String, BTreeMap<String, Timing>>) -> Value {
    Value::Object(stats.into_iter().map(|(backend, group)| (backend, Value::Object(group.into_iter().map(|(phase, row)| (phase, serde_json::json!({"started": row.started, "active": row.active, "milliseconds": row.milliseconds}))).collect()))).collect())
}

fn clock() -> (Arc<AtomicU64>, impl Fn() -> f64 + Send + Sync + 'static) { let now = Arc::new(AtomicU64::new(0)); let read = now.clone(); (now, move || read.load(Ordering::SeqCst) as f64) }

#[test]
fn timings_isolate_backends_include_active_spans_and_drop_deferred_observers() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    let ((now, tick_a), (_, _)) = (clock(), clock());
    let (mounted, fixed) = (Timings::new(tick_a), Timings::new({ let read = now.clone(); move || read.load(Ordering::SeqCst) as f64 }));
    let first = Observation::new("mounted-image", mounted.observer());
    let end_inventory = first.start("imageInventory").unwrap();
    now.store(3, Ordering::SeqCst);
    let second = Observation::new("directory-partition", fixed.observer());
    let end_usage = second.start("allocatedUsage").unwrap();
    now.store(9, Ordering::SeqCst);
    let mut pending = shape(mounted.stats());
    pending.as_object_mut().unwrap().extend(shape(fixed.stats()).as_object().unwrap().clone());
    assert_eq!(pending, vectors["pending"]);
    assert_eq!((mounted.stats().keys().map(String::as_str).collect::<Vec<_>>(), fixed.stats().keys().map(String::as_str).collect::<Vec<_>>()), (vec!["mounted-image"], vec!["directory-partition"]));
    end_inventory();
    end_usage();
    first.close();
    assert!(first.start("journalRead").is_none());
    let mut settled = shape(mounted.stats());
    settled.as_object_mut().unwrap().extend(shape(fixed.stats()).as_object().unwrap().clone());
    assert_eq!(settled, vectors["settled"]);
}

#[test]
fn ending_twice_counts_once_and_unknown_backends_and_phases_observe_nothing() {
    let (now, tick) = clock();
    let timings = Timings::new(tick);
    let observation = Observation::new("mounted-image", timings.observer());
    let end = observation.start("journalRead").unwrap();
    now.store(5, Ordering::SeqCst);
    let again = observation.start("journalRead").unwrap();
    end();
    now.store(8, Ordering::SeqCst);
    again();
    let row = timings.stats()["mounted-image"]["journalRead"];
    assert_eq!((row.started, row.active, row.milliseconds), (2, 0, 8));
    assert!(observation.start("unknownPhase").is_none());
    assert!(Observation::new("loop-mount", timings.observer()).start("journalRead").is_none());
}

#[test]
fn a_failing_observer_cannot_change_a_result_or_replace_a_primary_error() {
    let bad: Observer = Arc::new(|_, _| panic!("diagnostics"));
    assert_eq!(Observation::new("mounted-image", bad.clone()).observe("volumeIdentity", || 7), 7);
    let bad_end: Observer = Arc::new(|_, _| Some(Box::new(|| panic!("end")) as End));
    assert_eq!(Observation::new("mounted-image", bad_end).observe("volumeIdentity", || 8), 8);
    let result: Result<(), &str> = Observation::new("mounted-image", bad).observe("imageInventory", || Err("primary"));
    assert_eq!(result, Err("primary"));
}

#[test]
fn the_gate_phases_are_counted_once_each_like_the_gate_vector() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    let (_, tick) = clock();
    let timings = Timings::new(tick);
    let observation = Observation::new("mounted-image", timings.observer());
    for phase in ["physicalGateVerify", "physicalGateJoin", "physicalGateCached"] { observation.observe(phase, || ()); }
    for (phase, started) in vectors["gate"].as_object().unwrap() { assert_eq!(timings.stats()["mounted-image"][phase].started, started.as_u64().unwrap(), "{phase}"); }
}
