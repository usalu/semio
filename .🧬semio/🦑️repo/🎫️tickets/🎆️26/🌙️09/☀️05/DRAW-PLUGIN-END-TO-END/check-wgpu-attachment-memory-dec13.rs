use std::sync::{Arc, Barrier, Mutex};

#[derive(Debug, PartialEq, Eq)]
enum ResourceFault { InvalidDescriptor(&'static str) }

type QueueCallback = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct Queue(Mutex<Vec<QueueCallback>>);

impl Queue {
    fn on_submitted_work_done(&self, callback: impl FnOnce() + Send + 'static) {
        self.0.lock().unwrap().push(Box::new(callback));
    }

    fn complete_submissions(&self) {
        let callbacks = std::mem::take(&mut *self.0.lock().unwrap());
        for callback in callbacks {
            callback();
        }
    }
}

struct SessionRoots {
    queue: Queue,
    attachment_memory: Arc<attachment_memory::AttachmentMemoryBudget>,
}

#[derive(Clone)]
struct Session(Arc<SessionRoots>);

#[derive(Clone)]
struct Device { session: Session }

impl Device {
    fn new() -> Self {
        Self { session: Session(Arc::new(SessionRoots { queue: Queue::default(), attachment_memory: Arc::default() })) }
    }
}

#[test]
fn reservations_and_retiring_owners_share_one_device_budget() {
    let owner = Device::new();
    let offscreen = owner.clone();
    owner.configure_attachment_memory(100).unwrap();
    offscreen.configure_attachment_memory(100).unwrap();
    let old = owner.reserve_attachment_memory(72).unwrap().unwrap().into_lease();
    assert!(offscreen.reserve_attachment_memory(29).unwrap().is_none());
    let cancelled = offscreen.reserve_attachment_memory(28).unwrap().unwrap();
    assert_eq!(owner.attachment_memory_bytes(), 100);
    drop(cancelled);
    assert_eq!(owner.attachment_memory_bytes(), 72);
    drop(old);
    assert!(offscreen.reserve_attachment_memory(45).unwrap().is_none());
    assert_eq!(owner.attachment_memory_bytes(), 72);
    owner.session.0.queue.complete_submissions();
    let new = offscreen.reserve_attachment_memory(45).unwrap().unwrap().into_lease();
    assert_eq!(owner.attachment_memory_bytes(), 45);
    drop(new);
    offscreen.session.0.queue.complete_submissions();
    assert_eq!(owner.attachment_memory_bytes(), 0);
}

#[test]
fn unrelated_device_and_immutable_configuration_remain_independent() {
    let first = Device::new();
    let second = Device::new();
    assert!(first.reserve_attachment_memory(20).is_err());
    assert!(first.configure_attachment_memory(0).is_err());
    first.configure_attachment_memory(128).unwrap();
    assert!(first.clone().configure_attachment_memory(128 - 1).is_err());
    second.configure_attachment_memory(80).unwrap();
    assert!(first.reserve_attachment_memory(129).is_err());
    assert!(second.reserve_attachment_memory(0).is_err());
    let pending = first.reserve_attachment_memory(80).unwrap().unwrap();
    assert_eq!(first.attachment_memory_bytes(), 80);
    assert_eq!(second.attachment_memory_bytes(), 0);
    assert!(second.reserve_attachment_memory(80).unwrap().is_some());
    drop(pending);
    assert_eq!(first.attachment_memory_bytes(), 0);
}

#[test]
fn concurrent_device_clones_cannot_admit_over_capacity() {
    let device = Device::new();
    device.configure_attachment_memory(96).unwrap();
    let start = Arc::new(Barrier::new(9));
    let admitted = Arc::new(Barrier::new(9));
    let release = Arc::new(Barrier::new(9));
    let mut contexts = Vec::new();
    for _ in 0..8 {
        let cloned = device.clone();
        let (start, admitted, release) = (start.clone(), admitted.clone(), release.clone());
        contexts.push(std::thread::spawn(move || {
            start.wait();
            let reservation = cloned.reserve_attachment_memory(24).unwrap();
            admitted.wait();
            release.wait();
            reservation.is_some()
        }));
    }
    start.wait();
    admitted.wait();
    assert_eq!(device.attachment_memory_bytes(), 96);
    release.wait();
    assert_eq!(contexts.into_iter().map(|worker| worker.join().unwrap()).filter(|yes| *yes).count(), 4);
    assert_eq!(device.attachment_memory_bytes(), 0);
}

#[test]
fn language_neutral_ledger_matches_separate_gpu_contexts() {
    use std::collections::BTreeMap;

    let first = Device::new();
    let contexts = BTreeMap::from([("live", first.clone()), ("offscreen", first), ("independent", Device::new())]);
    let mut reservations = BTreeMap::new();
    let mut leases = BTreeMap::new();
    let mut actual = Vec::new();
    for &(action, context, id, amount, _, _) in ATTACHMENT_MEMORY_STEPS {
        let device = &contexts[context];
        let status = match action {
            "configure" => if device.configure_attachment_memory(amount).is_ok() { "ok" } else { "error" },
            "reserve" => match device.reserve_attachment_memory(amount) {
                Ok(Some(reservation)) => { assert!(reservations.insert(id, reservation).is_none()); "ready" }
                Ok(None) => "pending",
                Err(_) => "error",
            },
            "commit" => { leases.insert(id, reservations.remove(id).unwrap().into_lease()); "ok" }
            "cancel" => { drop(reservations.remove(id).unwrap()); "ok" }
            "retire" => { drop(leases.remove(id).unwrap()); "ok" }
            "complete" => { device.session.0.queue.complete_submissions(); "ok" }
            _ => panic!("unknown attachment memory step"),
        };
        actual.push((status, device.attachment_memory_bytes()));
    }
    let expected: Vec<_> = ATTACHMENT_MEMORY_STEPS.iter().map(|&(_, _, _, _, status, bytes)| (status, bytes)).collect();
    assert_eq!(actual, expected);
    assert!(reservations.is_empty() && leases.is_empty());
}
