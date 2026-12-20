use super::super::{
    AdmittedPeer,
    growth::{Funding, ParentPort, Pending, Read, Request, Verdict},
};
use super::*;
use std::sync::mpsc;

const BYTES: u64 = 4096 << 20;
const EXTRA: u64 = 2801;

#[derive(Default)]
pub(super) struct Port {
    pub(super) started: AtomicUsize,
    pub(super) finished: AtomicUsize,
    pub(super) available: AtomicBool,
    released: Arc<AtomicUsize>,
    revocation: Mutex<Vec<mpsc::Sender<String>>>,
}

impl ParentPort for Port {
    fn acquire(&self, parent: &ParentBook, unit: &str, extra: u64, _: Duration, cancelled: &(dyn Fn() -> bool + Send + Sync)) -> Option<Funding> {
        assert_eq!((&parent.grant[..], parent.scope.as_deref(), parent.revision, unit, extra), ("one-grant", Some("prepared"), 2, "crate:lib", EXTRA));
        self.started.fetch_add(1, Ordering::AcqRel);
        wait_for(|| self.available.load(Ordering::Acquire) || cancelled());
        self.finished.fetch_add(1, Ordering::AcqRel);
        if cancelled() {
            return None;
        }
        let (sender, receiver) = mpsc::channel();
        self.revocation.lock().unwrap().push(sender);
        let release = self.released.clone();
        Some(Funding::new(extra, receiver, move || {
            release.fetch_add(1, Ordering::AcqRel);
        }))
    }
}

pub(super) fn issue(attempts: &Attempts, attempt: &super::super::OwnedAttempt, pid: u64) -> (super::super::CompilerUnitCapability, AdmittedPeer) {
    let compiler = process(pid);
    let frame = Frame::verified_shape(1, "growth-attach", attempt.sequence(), SOURCE.into(), INPUT.into()).unwrap();
    let line = r#"{"v":1,"op":"admit"}"#;
    let delivery = attempt.issue_unit_with(compiler, INPUT, line.into(), |_| Some(compiler), |_| true).unwrap();
    let (_, admitted) = attempts.authorize_issued_with(&frame, compiler, |_| true).unwrap().exchange(&frame, || true, |_| true, || Some(line.to_owned() + "\n")).unwrap();
    (delivery, admitted)
}

pub(super) fn request<'a>(parent: &'a ParentBook, peer: &'a AdmittedPeer, gone: Arc<AtomicBool>) -> Request<'a> {
    Request { parent, peer, unit: "crate:lib", predicted_bytes: BYTES, extra_megabytes: EXTRA, wait: BOUND, pulse: Duration::from_millis(5), gone }
}

#[test]
fn growth_port_requires_the_exact_owned_wrapper_birth() {
    for row in include_str!("compiler-birth.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, owner_pid, owner_birth, owner_boot, seen_pid, seen_birth, seen_boot, inside, live, acquires] = fields.as_slice() else { panic!("{row}") };
        let record = |pid: &str, birth: &str, boot: &str| OwnerObservation {
            pid: pid.parse().unwrap(),
            start_ms: birth.parse().unwrap(),
            boot_at_ms: boot.parse().unwrap(),
            now_ms: 1000,
        };
        let child = record(owner_pid, owner_birth, owner_boot);
        let seen = record(seen_pid, seen_birth, seen_boot);
        let attempts = Attempts::default();
        let (book_state, witness) = book();
        let attempt = active(&attempts, witness, 20);
        if *live == "no" { *book_state.lock().unwrap() = None; }
        let port = Arc::new(Port::default());
        port.available.store(true, Ordering::Release);
        let line = r#"{"v":1,"op":"admit"}"#;
        let delivery = attempt.issue_unit_with(
            child, INPUT, line.into(),
            |pid| (pid == child.pid && seen.pid != 0).then_some(seen),
            |root| root.pid == 20 && *inside == "yes",
        );
        if let Some(_delivery) = delivery {
            let frame = Frame::verified_shape(1, "growth-attach", attempt.sequence(), SOURCE.into(), INPUT.into()).unwrap();
            let permit = attempts.authorize_issued_with(&frame, seen, |_| true).unwrap();
            let (_, peer) = permit.exchange(&frame, || true, |_| true, || Some(format!("{line}\n"))).unwrap();
            let pending = Pending::new(Arc::default());
            assert!(matches!(pending.acquire(request(&parent(), &peer, Arc::default()), port.clone(), |_| true, |_| {
                std::thread::sleep(Duration::from_millis(1));
                Read::Idle
            }), Verdict::Funded(_)), "{name}");
        }
        assert_eq!(port.started.load(Ordering::Acquire), acquires.parse::<usize>().unwrap(), "{name}");
    }
}

#[test]
fn the_checked_port_matches_the_neutral_parent_custody_cases() {
    for row in include_str!("growth.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, layout, connection, settlement, retry, accepted, acquires] = fields.as_slice() else { panic!("{row}") };
        let attempts = Attempts::default();
        let (book_state, witness) = book();
        let root = active(&attempts, witness.clone(), 20);
        let (_delivery, peer) = issue(&attempts, &root, 21);
        let port = Arc::new(Port::default());
        let stop = Arc::new(AtomicBool::new(false));
        let pending = Pending::new(stop.clone());
        let gone = Arc::new(AtomicBool::new(false));
        let mut mounted = parent();
        if *layout == "other" {
            mounted.scope = None;
        }
        let mut frames = Vec::new();
        let first = pending.acquire(
            request(&mounted, &peer, gone.clone()),
            port.clone(),
            |frame| {
                frames.push(frame.to_owned());
                !(*connection == "ack-lost" && frame.contains("growth-detached"))
            },
            |_| {
                wait_for(|| port.started.load(Ordering::Acquire) == 1);
                match *connection {
                    "wait" => {
                        port.available.store(true, Ordering::Release);
                        std::thread::sleep(Duration::from_millis(1));
                        Read::Idle
                    }
                    "eof" => {
                        gone.store(true, Ordering::Release);
                        Read::Closed
                    }
                    "stop" => {
                        stop.store(true, Ordering::Release);
                        Read::Idle
                    }
                    flavor => Read::Frame(Some(detach(root.sequence(), SOURCE, if flavor == "wrong" { OTHER } else { INPUT }))),
                }
            },
        );
        gone.store(true, Ordering::Release);
        let obtained = matches!(first, Verdict::Funded(_));
        if obtained {
            assert_eq!(port.released.load(Ordering::Acquire), 0, "{name}");
        }
        let detached = frames.iter().any(|frame| frame.contains("growth-detached"));
        assert_eq!(detached, matches!(*connection, "detach" | "ack-lost"), "{name} {frames:?}");
        if *settlement == "changed" {
            book_state.lock().unwrap().as_mut().unwrap().scope = None;
        }
        if *settlement == "rollback" {
            let mut observed = book_state.lock().unwrap();
            observed.as_mut().unwrap().revision = 1;
        }
        let mut resumed = false;
        match *settlement {
            "pure" => {
                book_state.lock().unwrap().as_mut().unwrap().revision = 3;
                assert!(root.finish_after_pure_growth_tempfail(INPUT), "{name}");
                port.available.store(true, Ordering::Release);
                let next = active(&attempts, witness, 30);
                let (_delivery, exact) = issue(&attempts, &next, 31);
                let output = pending.acquire(
                    request(&mounted, &exact, Arc::default()),
                    port.clone(),
                    |_| true,
                    |_| {
                        std::thread::sleep(Duration::from_millis(1));
                        Read::Idle
                    },
                );
                resumed = matches!(output, Verdict::Funded(_));
                assert_eq!(port.released.load(Ordering::Acquire), 0);
                assert!(matches!(pending.acquire(request(&mounted, &exact, Arc::default()), port.clone(), |_| true, |_| Read::Closed), Verdict::End));
                drop(next);
            }
            "changed" | "rollback" => {
                assert!(!root.finish_after_pure_growth_tempfail(INPUT), "{name}");
            }
            _ => drop(root),
        }
        assert_eq!(resumed, *retry == "same", "{name}");
        assert_eq!(obtained || resumed, *accepted == "yes", "{name}");
        let count: usize = acquires.parse().unwrap();
        assert_eq!(port.started.load(Ordering::Acquire), count, "{name}");
        wait_for(|| port.finished.load(Ordering::Acquire) == count);
        assert_eq!(port.released.load(Ordering::Acquire), usize::from(obtained || resumed), "{name}");
    }
}

#[test]
fn only_the_funding_peer_can_release_its_booking() {
    let attempts = Attempts::default();
    let (_, witness) = book();
    let root = active(&attempts, witness, 20);
    let (_first_delivery, first) = issue(&attempts, &root, 21);
    let (_second_delivery, second) = issue(&attempts, &root, 22);
    let port = Arc::new(Port::default());
    port.available.store(true, Ordering::Release);
    let pending = Pending::new(Arc::default());
    assert!(matches!(pending.acquire(request(&parent(), &first, Arc::default()), port.clone(), |_| true, |_| Read::Idle), Verdict::Funded(_)));
    assert!(attempts.has_live_funding());
    for row in include_str!("funding-owner.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [peer, released] = fields.as_slice() else { panic!("{row}") };
        match *peer { "foreign" => second.release_funding(), "owner" => first.release_funding(), _ => panic!("{row}") }
        let expected = usize::from(*released == "yes");
        assert_eq!(port.released.load(Ordering::Acquire), expected, "{row}");
        assert_eq!(attempts.has_live_funding(), expected == 0, "{row}");
    }
}
