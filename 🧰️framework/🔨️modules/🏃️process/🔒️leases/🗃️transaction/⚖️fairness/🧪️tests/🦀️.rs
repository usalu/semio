use super::*;
use std::cell::Cell;

const TURNS: &str = include_str!("../../../⚖️fairness/🧪️tests/🧫️fixtures/🔣️.json");

fn mode(row: &Value) -> LeaseMode {
    match row["mode"].as_str() {
        Some("shared") => LeaseMode::Shared,
        Some("exclusive") => LeaseMode::Exclusive,
        _ => panic!("fixture lease mode required"),
    }
}

fn shared_request() -> Request {
    Request { mode: LeaseMode::Shared, shared_cohort: true, yielding: false, holds_shared: false }
}

fn writer(filed_at_ms: u64, priority: QueuePriority) -> Predecessor {
    Predecessor::observed(LeaseMode::Exclusive, false, false, filed_at_ms, priority).unwrap()
}

#[test]
fn queue_turns_follow_the_portable_fairness_corpus() {
    let turns = &json(TURNS).unwrap()["turns"];
    let policy = FairnessPolicy::authored(None).unwrap();
    assert!(policy.queued_with_resource_leases);
    assert_eq!(policy.default, WriterPreference::Window(turns["writerPreferenceMilliseconds"].as_u64().unwrap()));
    let now = 1_000_000_000_000;
    for row in turns["cases"].as_array().unwrap() {
        let requester = &row["requester"];
        let request = Request {
            mode: mode(requester),
            shared_cohort: requester["sharedCohort"].as_bool().unwrap(),
            yielding: requester["yielding"].as_bool().unwrap(),
            holds_shared: requester["holdsShared"].as_bool().unwrap(),
        };
        let ahead: Vec<_> = row["ahead"].as_array().unwrap().iter().map(|ticket|
            Predecessor::observed(mode(ticket), ticket["sharedCohort"].as_bool().unwrap(),
                ticket["yielding"].as_bool().unwrap(), now - ticket["ageMilliseconds"].as_u64().unwrap(),
                QueuePriority::Agent).unwrap()).collect();
        let actual = may_proceed(request, &ahead, now, "other", policy, &|| false).unwrap();
        assert_eq!(actual, row["proceeds"].as_bool().unwrap(), "{}", row["id"]);
    }
    for row in turns["preferenceCases"].as_array().unwrap() {
        let ahead = [writer(row["arrivalMs"].as_u64().unwrap(), QueuePriority::Agent)];
        let actual = may_proceed(shared_request(), &ahead, row["nowMs"].as_u64().unwrap(),
            row["resource"].as_str().unwrap(), policy, &|| false).unwrap();
        assert_eq!(actual, row["proceeds"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn longest_prefix_keeps_equal_length_precedence_and_real_writer_time() {
    let schema = json(include_str!("../../../🧭️order/🧬️schema/🔣️.json")).unwrap();
    let policy = read_policy(&serde_json::json!({
        "queuedWithResourceLeases": true,
        "reentrantShared": false,
        "writerPreferenceMilliseconds": 120000,
        "writerPreferenceByPrefix": [
            {"prefix": "partition:"},
            {"prefix": "partition:🌽/", "milliseconds": 180000},
            {"prefix": "partition:🌽/", "milliseconds": 240000},
            {"prefix": "partition:🌽/cycle:", "milliseconds": 1000,
             "cycle": {"standAsideMilliseconds": 100, "blockMilliseconds": 200}}
        ]
    }), &schema["definitions"]["Policy"]["properties"]["fairness"]["properties"]).unwrap();
    assert_eq!(policy.preference("partition:plain"), WriterPreference::Unbounded);
    assert_eq!(policy.preference("partition:🌽/x"), WriterPreference::Window(180000));
    assert_eq!(policy.preference("partition:🌽/cycle:y"), WriterPreference::Cycle { stand_aside: 100, block: 200 });
    assert_eq!(policy.preference("other"), WriterPreference::Window(120000));
    assert!(FairnessPolicy::authored(Some(OsStr::new(""))).is_ok());
    assert!(matches!(FairnessPolicy::authored(Some(OsStr::new("override.json"))), Err(LeaseTransactionError::Unavailable)));
    let earlier = writer(10_000_000, QueuePriority::Interactive);
    let later = writer(10_000_000, QueuePriority::Background);
    let priority = &*PRIORITY_ADVANCES.as_ref().unwrap();
    let threshold = match policy.default { WriterPreference::Window(window) => window, _ => unreachable!() };
    for (ticket, offset) in [(earlier, priority[0]), (later, priority[2])] {
        let boundary = u64::try_from(10_000_000 + i128::from(offset) + i128::from(threshold)).unwrap();
        assert!(!may_proceed(shared_request(), &[ticket], boundary - 1, "other", &policy, &|| false).unwrap());
        assert!(may_proceed(shared_request(), &[ticket], boundary, "other", &policy, &|| false).unwrap());
    }
    let holder = Request { holds_shared: true, ..shared_request() };
    assert!(!may_proceed(holder, &[earlier], 10_000_000, "partition:plain", &policy, &|| false).unwrap());
}

#[test]
fn cancellation_stays_bounded_and_unreadable_tickets_keep_the_writer_rule() {
    let policy = FairnessPolicy::authored(None).unwrap();
    let now = 60_000;
    let unreadable = Predecessor::unreadable(now);
    assert!(!may_proceed(shared_request(), &[unreadable], now, "other", policy, &|| false).unwrap());
    assert!(may_proceed(shared_request(), &[unreadable], now, "native-storage-mapping:/x", policy, &|| false).unwrap());
    let shared = Predecessor::observed(LeaseMode::Shared, true, false, now, QueuePriority::Agent).unwrap();
    let samples = Cell::new(0);
    let cancelled = || { samples.set(samples.get() + 1); samples.get() == 3 };
    assert_eq!(may_proceed(shared_request(), &[shared; 1024], now, "other", policy, &cancelled), Err(LeaseTransactionError::Cancelled));
    assert_eq!(samples.get(), 3);
}
