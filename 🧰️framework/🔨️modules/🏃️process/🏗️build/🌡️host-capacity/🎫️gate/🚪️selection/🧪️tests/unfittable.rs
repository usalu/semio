//! 🚫️ A request above everything the host can give out never waits for ever: a cargo build starts with what is free once that covers its reduced start, and what no release can ever serve is refused with both languages.
use super::*;
use semio_framework_capacity_ledger::Roster;
use std::process::Command;

fn vector() -> Value { serde_json::from_str(include_str!("../../../🧪️tests/🚫️unfittable-request/🧫️fixtures/🔣️.json")).unwrap() }

fn cargo_prepared(fixture: &Value, policy: &Policy) -> Prepared {
    use request::cargo;
    let words: Vec<String> = ["test", "-p", "demo", "-j1"].map(String::from).to_vec();
    let lineage = cargo::lineage(&words).unwrap();
    let total = fixture["totalMegabytes"].as_u64().unwrap();
    let sized = policy.size_cargo("cargo-1234", None, total, 1, 10000, 60000, false, fixture["request"]["perJobMegabytes"].as_u64().unwrap(), cargo::reduced_start(&lineage)).unwrap();
    let mut command = Command::new("cargo");
    command.args(&words).current_dir(std::env::temp_dir().canonicalize().unwrap());
    Prepared::for_tool(sized.request, &command).unwrap()
}

fn host(gate: &GatePolicy, fixture: &Value, room: u64, now: u64) -> Value {
    let floor = semio_framework_capacity_decision::floor(gate.plan.document(), fixture["totalMegabytes"].as_f64().unwrap()) as u64;
    let available = floor + room;
    json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":fixture["totalMegabytes"],"availableMegabytes":available,"pressure":"normal",
        "swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":100,"openFilesMaximum":250000,"attachedImages":null})
}

fn owner(now: u64) -> HolderSample { HolderSample { pid: u64::from(std::process::id()), start_ms: now - 50, boot_at_ms: now - 900_000, now_ms: now, footprint: semio_framework_capacity_ledger::FootprintSample::Unmeasured } }

#[test]
fn a_cargo_build_above_what_the_host_can_give_out_is_admitted_with_what_is_free() {
    let (gate, policy) = setup();
    let fixture = vector();
    let now = 1_000_000;
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row.get("minimumMegabytes").is_some()) {
        let prepared = cargo_prepared(&fixture, &policy);
        assert_eq!(prepared.request.minimum_booking().unwrap(), row["floorMegabytes"].as_u64().unwrap(), "{}", row["name"]);
        let root = std::env::temp_dir();
        let pending = Pending::new(&root, &prepared, owner(now), None).unwrap();
        let roster = Roster { grants: vec![], waiters: vec![pending.waiter.clone()] };
        let picked = policy::pick(&gate, &pending, &host(&gate, &fixture, row["roomMegabytes"].as_u64().unwrap(), now), &roster, now, &|| false).unwrap();
        let expected = &row["expected"];
        match picked {
            policy::Choice::Admit { memory, reason, .. } => {
                assert_eq!((expected["verdict"].as_str().unwrap(), expected["reason"].as_str().unwrap(), expected["reservedMegabytes"].as_u64().unwrap()), ("admit", reason, memory), "{}", row["name"]);
            }
            policy::Choice::Wait(Wait::Capacity(capacity)) | policy::Choice::Unreachable { capacity, .. } => {
                assert_eq!((expected["verdict"].as_str().unwrap(), expected["reason"].as_str().unwrap()), ("wait", capacity.reason.as_str()), "{}", row["name"]);
            }
            _ => panic!("{}", row["name"]),
        }
    }
}

#[test]
fn the_native_waiter_publishes_and_clears_its_unreachable_clock() {
    let (_, policy) = setup();
    let fixture: Value = serde_json::from_str(include_str!("reachability.json")).unwrap();
    let root = Scratch::new("waiter-reachability");
    let prepared = cargo_prepared(&vector(), &policy);
    let arrival = fixture["waiter"]["arrival"].as_u64().unwrap();
    let minimum = fixture["waiter"]["minimum"].as_u64().unwrap();
    assert_eq!(minimum, prepared.request.minimum_booking().unwrap());
    let mut pending = Pending::new(&root.0, &prepared, owner(arrival), None).unwrap();
    let mut transaction = LedgerTransaction::try_acquire(&root.0).unwrap().unwrap();
    transaction.enqueue(&pending.wire).unwrap();
    pending.published = true;
    let original_wire = pending.wire.clone();
    for row in fixture["steps"].as_array().unwrap() {
        let now = row["at"].as_u64().unwrap();
        let host = json!({"totalMegabytes": 16384, "availableMegabytes": row["observedRoom"]});
        let full = json!({"floorMegabytes": 3276, "reachableMegabytes": row["reachable"]});
        let reason = row["reason"].as_str().unwrap();
        let since = policy::unreachable_wait(&full, &host, minimum, true, reason)
            .map(|_| pending.unreachable_since.unwrap_or(now));
        assert!(pending.set_unreachable_since(&mut transaction, since).unwrap());
        let roster = transaction.roster(&|| false).unwrap();
        let [live] = roster.waiters.as_slice() else { panic!("exactly one published arrival") };
        assert_eq!(live["unreachableSinceMs"], row["since"]);
        assert_eq!(live["arrivedAtMs"], arrival);
        assert!(same_waiter(&pending.waiter, live));
        if since.is_some() {
            assert!(transaction.set_waiter_unreachable_since(&original_wire, None).unwrap().is_none());
        } else {
            assert!(live.get("unreachableSinceMs").is_none());
        }
    }
    assert!(transaction.withdraw(&pending.wire).unwrap());
}

#[test]
fn a_request_that_waits_for_memory_no_release_can_give_is_refused_once_waiting_cannot_help() {
    let (_, policy) = setup();
    let mut document = policy.document().clone();
    document["wait"]["unreachableMilliseconds"] = 150.into();
    let gate = GatePolicy::from_policy(Policy::from_document(document).unwrap()).unwrap();
    let fixture = vector();
    let root = Scratch::new("unreachable");
    let row = fixture["cases"].as_array().unwrap().last().unwrap();
    let prepared = cargo_prepared(&fixture, &policy);
    let started = Instant::now();
    let mut sample = || Some(Sample { host: host(&gate, &fixture, row["roomMegabytes"].as_u64().unwrap(), clock()), swapped_out_megabytes: None });
    let result = wait_owned(&root.0, &prepared, &gate, Ports { session: None, sample: &mut sample, holder: &observe_holder, now: &clock, warden: &|| Ok(None), cancelled: &|| false, progress: &mut |_| {}, deadline: Some(started + Duration::from_secs(10)) });
    let Err(Error::Unreachable { text, requested_megabytes, grantable_megabytes }) = result else { panic!("an unreachable request must be refused, not wait: {:?}", result.map(|_| ())) };
    assert_eq!(requested_megabytes, 2112, "the typed refusal carries the least need");
    assert!(grantable_megabytes < requested_megabytes, "the typed refusal carries what the host could grant");
    assert!(started.elapsed() >= Duration::from_millis(150), "the refusal waits the authored unreachable time");
    let (english, german) = text.split_once(" / ").unwrap();
    assert!(english.contains("even if every run of ours ended") && english.contains("cargo needs at least 2112 MB"), "{english}");
    assert!(german.contains("selbst wenn jeder Lauf von uns endete"), "{german}");
    assert!(root.0.join("queue").read_dir().unwrap().next().is_none(), "the refused request leaves the queue");
}
