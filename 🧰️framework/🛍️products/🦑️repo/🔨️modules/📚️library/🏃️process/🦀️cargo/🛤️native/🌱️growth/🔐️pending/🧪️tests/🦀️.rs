use super::{Claim, Owner, Status};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BOUND: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Unit {
    target: &'static str,
    source: u8,
    extra: u64,
}

struct Booking(Arc<AtomicUsize>);
impl Drop for Booking {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::AcqRel);
    }
}

#[derive(Default)]
struct Port {
    calls: AtomicUsize,
    cancelled: AtomicUsize,
    ready: AtomicBool,
    released: Arc<AtomicUsize>,
}

impl Port {
    fn acquire(&self, stop: impl Fn() -> bool) -> Result<Booking, ()> {
        self.calls.fetch_add(1, Ordering::AcqRel);
        while !stop() {
            if self.ready.load(Ordering::Acquire) {
                return Ok(Booking(self.released.clone()));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        self.cancelled.fetch_add(1, Ordering::AcqRel);
        Err(())
    }
}

fn until(check: impl Fn() -> bool) {
    let end = Instant::now() + BOUND;
    while !check() {
        assert!(Instant::now() < end, "fixture did not settle");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn unit() -> Unit {
    Unit { target: "package:lib", source: 3, extra: 2801 }
}

#[test]
fn the_same_acquire_survives_only_explicit_same_broker_handoff() {
    for row in include_str!("continuity.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, owner, key, handoff, connection, stop, claim, released] = fields.as_slice() else {
            panic!("{row}");
        };
        let stopped = Arc::new(AtomicBool::new(false));
        let connected = Arc::new(AtomicBool::new(false));
        let owner_session = Owner::new(stopped.clone());
        let other_owner = Owner::new(Arc::new(AtomicBool::new(false)));
        let port = Arc::new(Port::default());
        let backend = port.clone();
        let attached = owner_session.start(unit(), BOUND, connected.clone(), move |cancelled| backend.acquire(|| cancelled())).expect(name);
        until(|| port.calls.load(Ordering::Acquire) == 1);
        assert!(other_owner.handoff(&attached).is_none());
        assert!(owner_session.start(unit(), BOUND, connected.clone(), |_| panic!("duplicate acquire")).is_none());
        if *connection == "before" {
            connected.store(true, Ordering::Release);
        }
        let deferred = (*handoff == "yes").then(|| owner_session.handoff(&attached)).flatten();
        if *connection == "before" {
            assert!(deferred.is_none(), "{name}");
        }
        connected.store(true, Ordering::Release);
        drop(attached);
        if *stop == "yes" {
            stopped.store(true, Ordering::Release);
        }
        if *handoff == "no" || *connection == "before" || *stop == "yes" {
            until(|| port.cancelled.load(Ordering::Acquire) == 1);
            drop(deferred);
            assert_eq!(port.released.load(Ordering::Acquire), released.parse().unwrap(), "{name}");
            assert_eq!(port.calls.load(Ordering::Acquire), 1, "{name}");
            continue;
        }
        let deferred = deferred.expect(name);
        assert_eq!(deferred.wait_ready(Duration::ZERO), Status::Pending);
        port.ready.store(true, Ordering::Release);
        assert_eq!(deferred.wait_ready(BOUND), Status::Ready, "{name}");
        let claimant = if *owner == "same" { &owner_session } else { &other_owner };
        let expected = if *key == "same" { unit() } else { Unit { source: 4, ..unit() } };
        match claimant.claim(&deferred, &expected) {
            Claim::Answer(Ok(booking)) if *claim == "yes" => {
                assert!(matches!(claimant.claim(&deferred, &expected), Claim::Closed));
                drop(booking);
            }
            Claim::WrongOwner if *owner == "other" => {}
            Claim::WrongUnit if *key == "other" => {}
            _ => panic!("{name}"),
        }
        drop(deferred);
        until(|| port.released.load(Ordering::Acquire) == released.parse().unwrap());
        assert_eq!(port.released.load(Ordering::Acquire), released.parse().unwrap(), "{name}");
        assert_eq!(port.calls.load(Ordering::Acquire), 1, "{name}");
    }
}

#[test]
fn a_ready_booking_has_one_claimant_and_releases_on_completion() {
    let owner = Owner::new(Arc::new(AtomicBool::new(false)));
    let port = Arc::new(Port::default());
    let backend = port.clone();
    let attached = owner.start(unit(), BOUND, Arc::default(), move |cancelled| backend.acquire(|| cancelled())).unwrap();
    let deferred = owner.handoff(&attached).unwrap();
    drop(attached);
    port.ready.store(true, Ordering::Release);
    assert_eq!(deferred.wait_ready(BOUND), Status::Ready);
    std::thread::scope(|scope| {
        let claim = || owner.claim(&deferred, &unit());
        let first = scope.spawn(claim);
        let second = scope.spawn(claim);
        let count = [first.join().unwrap(), second.join().unwrap()].into_iter().filter(|claim| matches!(claim, Claim::Answer(Ok(_)))).count();
        assert_eq!(count, 1);
    });
    assert_eq!(port.released.load(Ordering::Acquire), 1);
}

#[test]
fn dropping_the_broker_or_reaching_its_deadline_releases_a_ready_booking() {
    for deadline in [false, true] {
        let owner = Owner::new(Arc::new(AtomicBool::new(false)));
        let port = Arc::new(Port::default());
        port.ready.store(true, Ordering::Release);
        let backend = port.clone();
        let wait = if deadline { Duration::from_millis(250) } else { BOUND };
        let attached = owner.start(unit(), wait, Arc::default(), move |cancelled| backend.acquire(|| cancelled())).unwrap();
        let deferred = owner.handoff(&attached).unwrap();
        drop(attached);
        assert_eq!(deferred.wait_ready(BOUND), Status::Ready);
        if !deadline {
            drop(owner);
        }
        until(|| port.released.load(Ordering::Acquire) == 1);
        assert_eq!(deferred.wait_ready(Duration::ZERO), Status::Closed);
    }
}

#[test]
fn cancel_fences_a_late_booking_until_the_original_acquire_has_drained() {
    let owner = Owner::new(Arc::new(AtomicBool::new(false)));
    let port = Arc::new(Port::default());
    let backend = port.clone();
    let attached = owner
        .start(unit(), BOUND, Arc::default(), move |cancelled| {
            backend.calls.fetch_add(1, Ordering::AcqRel);
            until(|| cancelled());
            backend.cancelled.fetch_add(1, Ordering::AcqRel);
            until(|| backend.ready.load(Ordering::Acquire));
            Ok::<_, ()>(Booking(backend.released.clone()))
        })
        .unwrap();
    until(|| port.calls.load(Ordering::Acquire) == 1);
    owner.cancel();
    until(|| port.cancelled.load(Ordering::Acquire) == 1);
    assert!(matches!(attached.claim(), Claim::Closed));
    assert!(owner.start(unit(), BOUND, Arc::default(), |_| panic!("request started before the first drained")).is_none());
    port.ready.store(true, Ordering::Release);
    until(|| port.released.load(Ordering::Acquire) == 1);
    until(|| owner.start(unit(), BOUND, Arc::default(), |_| Err(())).is_some());
}
