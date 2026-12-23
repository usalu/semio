//! 🌱️ Proves grant growth through the broker socket with a fake growth port: a unit above the parent memory grant is granted growth, times out, is cancelled, is queued for a larger machine or refused, exactly as the TypeScript broker does.
//! @see ../../../🌱️growth/🦀️.rs

use super::{json, scratch, ADMISSION};
use crate as broker;
use crate::{growth, Observation};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const GIB: u64 = 1 << 30;

#[derive(Clone, Copy)]
enum Mode { Grant, Partial, Timeout, Authentication, Hold }

struct Fake {
    local: Option<growth::Host>,
    fleet: Option<Vec<growth::Host>>,
    mode: Mode,
    asks: Mutex<Vec<u64>>,
    released: AtomicUsize,
    aborted: AtomicBool,
    hold: AtomicBool,
    revoke: Mutex<Option<Sender<String>>>,
}

fn host(origin: &str, total: u64, available: Option<u64>) -> growth::Host {
    growth::Host { origin: origin.into(), total_megabytes: total, floor_megabytes: 2048, interactive_reserve_megabytes: 4096, budget_basis_points: 10000, available_megabytes: available, foreign_megabytes: None }
}

impl Fake {
    fn new(mode: Mode, fleet: Option<Vec<growth::Host>>) -> Arc<Self> {
        Arc::new(Self { local: Some(host("here", 32768, Some(20000))), fleet, mode, asks: Mutex::default(), released: AtomicUsize::new(0), aborted: AtomicBool::new(false), hold: AtomicBool::new(false), revoke: Mutex::default() })
    }
}

struct Wrapper(Arc<Fake>);

impl growth::Port for Wrapper {
    fn local(&self) -> Option<growth::Host> { self.0.local.clone() }
    fn fleet(&self) -> Option<Vec<growth::Host>> { self.0.fleet.clone() }
    fn acquire(&self, ask: &growth::Ask) -> Result<growth::Booking, growth::Refusal> {
        let fake = self.0.clone();
        let first=fake.asks.lock().unwrap().is_empty();let partial=matches!(fake.mode, Mode::Partial)&&first;
        fake.asks.lock().unwrap().push(ask.extra_megabytes);
        match fake.mode {
            Mode::Timeout => Err(growth::Refusal::Timeout),
            Mode::Authentication => Err(growth::Refusal::Authentication),
            Mode::Hold => loop {
                if (ask.cancelled)() { fake.aborted.store(true, Ordering::Release); return Err(growth::Refusal::Cancelled); }
                std::thread::sleep(Duration::from_millis(10));
            },
            Mode::Grant | Mode::Partial => {
                let (sender, receiver) = channel();
                *fake.revoke.lock().unwrap() = Some(sender);
                Ok(growth::Booking { release: Box::new(move || { fake.released.fetch_add(1, Ordering::AcqRel); }), revoked: Some(receiver), megabytes: partial.then_some(100) })
            }
        }
    }
}

struct Rig { broker: broker::Broker, endpoint: PathBuf, logs: Arc<Mutex<Vec<String>>>, revoked: Arc<Mutex<Vec<String>>>, fake: Arc<Fake> }

fn request(crate_name: &str) -> Value {
    let mut request = json(&ADMISSION)["requests"]["valid"][0].clone();
    request["crate"] = crate_name.into();
    request["source"] = "/nowhere/lib.rs".into();
    request["outDir"] = "/nowhere".into();
    request["crateTypes"] = serde_json::json!(["rlib"]);
    request
}

fn start(name: &str, fake: Arc<Fake>, parent: Option<u64>, peak: u64, policy: growth::Policy, wired: bool) -> Rig {
    let directory = scratch(name);
    let admit: broker::AdmitRequest = serde_json::from_value(request("big")).unwrap();
    let key = broker::unit_key(&admit.package, &admit.crate_name, &admit.version, &admit.target, &admit.crate_types, "dev", admit.codegen_units, admit.lto.as_deref(), admit.emits_link);
    for at in 1..=3 { broker::append_observation(&broker::history_path(&directory), &Observation { v: 1, key: key.clone(), peak_rss_bytes: peak, output_bytes: 0, wall_ms: 1000, cpu_ms: 1000, remaining_ms: 0, at_ms: at, lines: Some(0) }); }
    let (logs, revoked) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
    let (sink, notes, gate) = (logs.clone(), revoked.clone(), fake.clone());
    let growth = wired.then(|| growth::Growth::new(Arc::new(Wrapper(fake.clone()))).with_policy(policy).with_log(move |line| sink.lock().unwrap().push(line.to_owned())).on_revoked(move |reason| { notes.lock().unwrap().push(reason.to_owned()); while gate.hold.load(Ordering::Acquire) { std::thread::sleep(Duration::from_millis(10)); } }));
    let endpoint = directory.join("g.sock");
    let broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 32 * GIB, parent_allowance_bytes: parent, store: directory, profile: "dev".into(), warden_directory: None, holds: false, growth, hint_directory: Some(endpoint.with_file_name("hints")) }).unwrap();
    Rig { broker, endpoint, logs, revoked, fake }
}

fn quick() -> growth::Policy { growth::Policy { wait: Duration::from_secs(10), progress: Duration::from_millis(100), grace: Duration::from_secs(1), ..growth::Policy::default() } }

struct Unit { stream: UnixStream, reader: BufReader<UnixStream>, queued: usize, growing: usize }

fn connect(rig: &Rig) -> Unit {
    let mut stream = UnixStream::connect(&rig.endpoint).unwrap();
    stream.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
    writeln!(stream, "{}", request("big")).unwrap();
    let reader = BufReader::new(stream.try_clone().unwrap());
    Unit { stream, reader, queued: 0, growing: 0 }
}

impl Unit {
    fn answer(&mut self, seconds: u64) -> Option<Value> {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < deadline {
            let mut line = String::new();
            if self.reader.read_line(&mut line).unwrap_or(0) == 0 { continue; }
            let row: Value = serde_json::from_str(&line).unwrap();
            if row["admitted"] == false { self.queued += 1; self.growing += (row["growing"] == true) as usize; assert!(row["growing"] == true || row["progress"].is_u64(), "a queue line names the progress of the broker: {row}"); continue; }
            return Some(row);
        }
        None
    }
}

fn until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline { if condition() { return true; } std::thread::sleep(Duration::from_millis(10)); }
    false
}

fn said(rig: &Rig, needle: &str) -> bool { rig.logs.lock().unwrap().iter().any(|line| line.contains(needle)) }

#[test]
fn a_unit_above_the_grant_is_granted_growth_runs_and_gives_it_back() {
    let rig = start("grown", Fake::new(Mode::Grant, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let mut unit = connect(&rig);
    assert_eq!(unit.answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)));
    assert!(unit.growing >= 1, "the wrapper learns from the line that the unit waits for growth: {} of {}", unit.growing, unit.queued);
    let asks = rig.fake.asks.lock().unwrap().clone();
    assert_eq!(asks.len(), 1);
    assert!(asks[0] >= 2048 && asks[0] <= 3072, "{asks:?}");
    assert!(rig.broker.stats().budget_bytes > GIB);
    assert!(said(&rig, "asking the host to grow the grant") && said(&rig, "Zuteilung um") && said(&rig, "grew to"));
    writeln!(unit.stream, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":1,"userMs":1,"sysMs":1,"startMs":1,"endMs":2,"rmetaMs":null}}"#).unwrap();
    assert!(until(|| rig.fake.released.load(Ordering::Acquire) == 1));
    assert!(until(|| rig.broker.stats().budget_bytes <= GIB));
}

#[test]
fn a_unit_whose_client_leaves_while_it_waits_for_growth_still_leaves_its_known_need() {
    let rig = start("left-need", Fake::new(Mode::Hold, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let unit = connect(&rig);
    assert!(until(|| rig.broker.growth_waits().len() == 1));
    let need = rig.broker.growth_waits()[0].predicted_megabytes;
    drop(unit);
    let package = request("big")["package"].as_str().unwrap().to_owned();
    let hints = rig.endpoint.with_file_name("hints");
    assert!(until(|| semio_framework_capacity_run_request::cargo::read_peak_hint(&hints, semio_framework_capacity_run_request::cargo::UnitKind::of_unit(request("big")["emitsLink"].as_bool().unwrap()), &package) == Some(need)));
}

#[test]
fn a_unit_within_the_grant_asks_for_nothing() {
    let rig = start("fits", Fake::new(Mode::Grant, Some(vec![])), Some(GIB), GIB / 4, quick(), true);
    assert_eq!(connect(&rig).answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)));
    assert!(rig.fake.asks.lock().unwrap().is_empty());
}

#[test]
fn a_unit_no_machine_can_hold_is_queued_for_a_larger_machine_or_refused() {
    let giant = 40 * GIB;
    let rig = start("beyond", Fake::new(Mode::Grant, None), Some(GIB), giant, quick(), true);
    let row = connect(&rig).answer(10).unwrap();
    assert_eq!((row["op"].as_str(), row["reason"].as_str(), row["allowanceBytes"].as_u64()), (Some("refused"), Some("beyond-host"), Some(26624 << 20)));
    assert!(rig.fake.asks.lock().unwrap().is_empty() && said(&rig, "never compiles here") && said(&rig, "nie kompiliert"));
    let larger = start("larger", Fake::new(Mode::Grant, Some(vec![host("big", 131072, None)])), Some(GIB), giant, quick(), true);
    assert_eq!(connect(&larger).answer(10).unwrap()["reason"], "beyond-host");
    let refused = start("refused", Fake::new(Mode::Grant, Some(vec![host("small", 16384, None)])), Some(GIB), giant, quick(), true);
    let row = connect(&refused).answer(10).unwrap();
    assert_eq!((row["reason"].as_str(), row["allowanceBytes"].as_u64()), (Some("no-host-fits"), Some(26624 << 20)));
    assert!(said(&refused, "no machine of the fleet can hold unit"));
}

#[test]
fn a_growth_that_does_not_come_or_cannot_be_authenticated_leaves_the_grant_refused() {
    for (name, mode, needle) in [("timeout", Mode::Timeout, "no grant growth within"), ("auth", Mode::Authentication, "authenticated parent rebuild capacity")] {
        let rig = start(name, Fake::new(mode, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
        let row = connect(&rig).answer(10).unwrap();
        assert_eq!((row["op"].as_str(), row["reason"].as_str(), row["allowanceBytes"].as_u64()), (Some("refused"), Some("parent-memory"), Some(GIB)), "{name}");
        assert!(said(&rig, needle), "{name}");
        assert_eq!(rig.broker.stats().budget_bytes, GIB);
    }
}

#[test]
fn a_booking_that_outlasts_the_guard_is_a_timeout() {
    let policy = growth::Policy { wait: Duration::from_millis(200), grace: Duration::from_millis(100), ..quick() };
    let rig = start("guard", Fake::new(Mode::Hold, Some(vec![])), Some(GIB), 3 * GIB, policy, true);
    assert_eq!(connect(&rig).answer(10).unwrap()["reason"], "parent-memory");
    assert!(until(|| rig.fake.aborted.load(Ordering::Acquire)) && said(&rig, "no grant growth within"));
}

#[test]
fn a_waiting_unit_says_so_and_a_client_that_leaves_cancels_the_wait() {
    let rig = start("cancel", Fake::new(Mode::Hold, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let mut unit = connect(&rig);
    assert!(until(|| rig.broker.growth_waits().len() == 1));
    assert!(unit.answer(1).is_none());
    assert!(unit.queued >= 1 && said(&rig, "still waits for") && said(&rig, "wartet weiter auf"));
    drop(unit);
    assert!(until(|| rig.fake.aborted.load(Ordering::Acquire)));
    assert!(until(|| rig.broker.growth_waits().is_empty()));
    assert!(until(|| said(&rig, "was cancelled")));
    assert_eq!(rig.broker.stats().budget_bytes, GIB);
}

#[test]
fn without_a_port_or_host_facts_the_grant_is_all_a_unit_gets() {
    let unwired = start("unwired", Fake::new(Mode::Grant, None), Some(GIB), 3 * GIB, quick(), false);
    let row = connect(&unwired).answer(10).unwrap();
    assert_eq!((row["reason"].as_str(), row["allowanceBytes"].as_u64()), (Some("parent-memory"), Some(GIB)));
    let mut blind = Fake::new(Mode::Grant, None);
    Arc::get_mut(&mut blind).unwrap().local = None;
    let rig = start("blind", blind, Some(GIB), 3 * GIB, quick(), true);
    assert_eq!(connect(&rig).answer(10).unwrap()["reason"], "parent-memory");
    assert!(rig.fake.asks.lock().unwrap().is_empty());
}

#[test]
fn a_partly_paid_growth_is_counted_exactly_and_the_rest_is_asked_again() {
    let rig = start("partial", Fake::new(Mode::Partial, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let mut unit = connect(&rig);
    assert_eq!(unit.answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)));
    let asks = rig.fake.asks.lock().unwrap().clone();
    assert_eq!(asks.len(), 2, "{asks:?}");
    assert_eq!(asks[1], asks[0] - 100);
    writeln!(unit.stream, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":3221225472,"userMs":1,"sysMs":1,"startMs":1,"endMs":2,"rmetaMs":null}}"#).unwrap();
    assert!(until(|| rig.fake.released.load(Ordering::Acquire) == 2));
}

#[test]
fn a_grant_that_shrank_is_grown_again_for_the_next_unit() {
    let rig = start("again", Fake::new(Mode::Grant, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    for round in 1..=2 {
        let mut unit = connect(&rig);
        assert_eq!(unit.answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)), "round {round}");
        writeln!(unit.stream, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":3221225472,"userMs":1,"sysMs":1,"startMs":1,"endMs":2,"rmetaMs":null}}"#).unwrap();
        assert!(until(|| rig.fake.released.load(Ordering::Acquire) == round));
        assert!(until(|| rig.broker.stats().budget_bytes <= GIB));
    }
    assert_eq!(rig.fake.asks.lock().unwrap().len(), 2);
}

#[test]
fn a_waiter_whose_shared_growth_is_returned_is_refused_and_can_rebook() {
    let rig = start("shrink-waiter", Fake::new(Mode::Grant, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let mut first = connect(&rig);
    assert_eq!(first.answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)));
    let mut waiting = connect(&rig);
    assert!(until(|| rig.broker.stats().waiting == 1));
    assert_eq!(rig.fake.asks.lock().unwrap().len(), 1);
    writeln!(first.stream, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":3221225472,"userMs":1,"sysMs":1,"startMs":1,"endMs":2,"rmetaMs":null}}"#).unwrap();
    let refusal = waiting.answer(5).expect("waiting unit must be refused after its shared grant shrinks");
    assert_eq!((refusal["op"].as_str(), refusal["reason"].as_str(), refusal["allowanceBytes"].as_u64(), refusal["retryable"].as_bool()), (Some("refused"), Some("parent-memory"), Some(GIB), None));
    assert!(until(|| rig.fake.released.load(Ordering::Acquire) == 1));
    assert!(until(|| rig.broker.stats().waiting == 0));
    let mut retry = connect(&rig);
    assert_eq!(retry.answer(10).map(|row| row["admitted"].clone()), Some(Value::Bool(true)));
    assert_eq!(rig.fake.asks.lock().unwrap().len(), 2);
    writeln!(retry.stream, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":3221225472,"userMs":1,"sysMs":1,"startMs":1,"endMs":2,"rmetaMs":null}}"#).unwrap();
    assert!(until(|| rig.fake.released.load(Ordering::Acquire) == 2));
}

#[test]
fn a_revoked_booking_reaches_the_custody_callback() {
    let rig = start("revoked", Fake::new(Mode::Grant, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let unit = connect(&rig);
    let mut unit = unit;
    assert!(unit.answer(10).is_some());
    rig.fake.revoke.lock().unwrap().as_ref().unwrap().send("preempted".into()).unwrap();
    assert!(until(|| rig.revoked.lock().unwrap().as_slice() == ["preempted"]));
}

#[test]
fn a_booking_is_not_given_back_before_the_compiler_settled_after_a_revocation() {
    let rig = start("settled", Fake::new(Mode::Partial, Some(vec![])), Some(GIB), 3 * GIB, quick(), true);
    let mut unit = connect(&rig);
    assert!(unit.answer(10).is_some());
    rig.fake.hold.store(true, Ordering::Release);
    rig.fake.revoke.lock().unwrap().as_ref().unwrap().send("preempted".into()).unwrap();
    assert!(until(|| rig.revoked.lock().unwrap().as_slice() == ["preempted"]));
    drop(unit);
    assert!(until(|| rig.broker.stats().running == 0));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(rig.fake.released.load(Ordering::Acquire), 0, "held until the custody callback returned");
    rig.fake.hold.store(false, Ordering::Release);
    assert!(until(|| rig.fake.released.load(Ordering::Acquire) == 2));
}
