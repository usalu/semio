use super::{Attempts, OwnerObservation, ParentBook, wire::Frame};
use crate::growth::pending::{Claim, Owner, Status};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

const BOUND: Duration = Duration::from_secs(2);
const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INPUT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const OTHER: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn process(pid: u64) -> OwnerObservation {
    OwnerObservation { pid, start_ms: 100 + pid, boot_at_ms: 1, now_ms: 1_000 }
}

fn parent() -> ParentBook {
    ParentBook { grant: "one-grant".into(), scope: Some("prepared".into()), holder: process(10), revision: 2 }
}

fn book() -> (Arc<Mutex<Option<ParentBook>>>, super::BookObserver) {
    let state = Arc::new(Mutex::new(Some(parent())));
    let seen = state.clone();
    (state, Arc::new(move || seen.lock().unwrap().clone()))
}

fn active(attempts: &Attempts, witness: super::BookObserver, pid: u64) -> super::OwnedAttempt {
    let attempt = attempts.reserve(SOURCE, parent(), witness).unwrap();
    assert!(attempt.activate_with(process(pid), |root, holder| root.pid == pid && holder.pid == 10));
    attempt
}

fn detach(seq: u64, source: &str, input: &str) -> Frame {
    Frame::verified_shape(1, "growth-detach", seq, source.into(), input.into()).unwrap()
}

fn wait_for(mut check: impl FnMut() -> bool) {
    let deadline = Instant::now() + BOUND;
    while !check() {
        assert!(Instant::now() < deadline, "fixture did not settle");
        std::thread::sleep(Duration::from_millis(1));
    }
}

struct Booking(Arc<AtomicUsize>);
impl Drop for Booking {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::AcqRel);
    }
}

#[test]
fn positive_handoff_requires_active_exact_peer_book_and_unit() {
    for row in include_str!("attempts.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, started, lineage, change, request, eof, accepted] = fields.as_slice() else { panic!("{row}") };
        let attempts = Attempts::default();
        let (live, witness) = book();
        let owned = attempts.reserve(SOURCE, parent(), witness).unwrap();
        let sequence = owned.sequence();
        if *started == "yes" {
            assert!(owned.activate_with(process(20), |_, _| true));
        }
        let lineage_matches = *lineage == "inside";
        let permit = attempts.authorize_with(sequence, SOURCE, INPUT, move |_| lineage_matches);
        if *change == "gone" {
            *live.lock().unwrap() = None;
        } else {
            let mut observed = live.lock().unwrap();
            let observed = observed.as_mut().unwrap();
            match *change {
                "grant" => observed.grant = "other".into(),
                "scope" => observed.scope = None,
                "holder" => observed.holder.start_ms += 1,
                "rollback" => observed.revision -= 1,
                "advance" => observed.revision += 1,
                "none" => {}
                _ => panic!("{name}"),
            }
        }
        let eof = AtomicBool::new(*eof == "yes");
        let matches = request == &"same";
        let handed = permit.and_then(|permit| permit.detach(sequence, SOURCE, if matches { INPUT } else { OTHER }, &eof, || Some(((), Arc::new(|| {})))));
        assert_eq!(handed.is_some(), *accepted == "yes", "{name}");
    }
}

#[test]
fn a_new_attempt_can_claim_only_the_exact_confirmed_handoff_once() {
    let attempts = Attempts::default();
    let (book_state, witness) = book();
    let first = active(&attempts, witness.clone(), 20);
    assert!(attempts.reserve(SOURCE, parent(), witness.clone()).is_none());
    let permit = attempts.authorize_with(first.sequence(), SOURCE, INPUT, |root| root.pid == 20).unwrap();
    let unit = permit.growth_unit("crate:lib", 4096 << 20, 2801).unwrap();
    let releases = Arc::new(AtomicUsize::new(0));
    let accounted = releases.clone();
    let owner = Owner::new(Arc::default());
    let gone = Arc::new(AtomicBool::new(false));
    let connected = owner.start(unit.clone(), BOUND, gone.clone(), move |_| Ok::<_, ()>(Booking(accounted))).unwrap();
    let bad_amount = permit.growth_unit("crate:lib", 4096 << 20, 2800).unwrap();
    let frame = detach(first.sequence(), SOURCE, INPUT);
    assert!(permit.detach_growth(&frame, &gone, &bad_amount, &owner, &connected).is_none());
    let carried = permit.detach_growth(&frame, &gone, &unit, &owner, &connected).unwrap();
    assert!(permit.detach_growth(&frame, &gone, &unit, &owner, &connected).is_none());
    gone.store(true, Ordering::Release);
    drop(connected);
    assert_eq!(carried.wait_ready(Duration::ZERO), Status::Closed);
    book_state.lock().unwrap().as_mut().unwrap().revision = 3;
    assert!(first.finish_after_pure_growth_tempfail(INPUT));
    assert_eq!(carried.wait_ready(BOUND), Status::Ready);
    let next = active(&attempts, witness, 21);
    assert!(attempts.authorize_with(next.sequence(), OTHER, INPUT, |_| true).is_none());
    assert!(attempts.authorize_with(next.sequence(), SOURCE, OTHER, |_| false).is_none());
    let resumed = attempts.authorize_with(next.sequence(), SOURCE, INPUT, |root| root.pid == 21).unwrap();
    assert!(matches!(resumed.claim_growth(&carried, &bad_amount, &owner), Some(Claim::WrongUnit)));
    let Some(Claim::Answer(Ok(booking))) = resumed.claim_growth(&carried, &unit, &owner) else {
        panic!("no exact booking");
    };
    assert!(matches!(resumed.claim_growth(&carried, &unit, &owner), Some(Claim::Closed)));
    drop(booking);
    assert_eq!(releases.load(Ordering::Acquire), 1);
}

#[test]
fn ordinary_drop_and_a_book_rollback_withdraw_the_booking() {
    for qualified in [false, true] {
        let attempts = Attempts::default();
        let (parent, witness) = book();
        let attempt = active(&attempts, witness, 30);
        let permit = attempts.authorize_with(attempt.sequence(), SOURCE, INPUT, |_| true).unwrap();
        let unit = permit.growth_unit("crate:lib", 4096 << 20, 2801).unwrap();
        let release = Arc::new(AtomicUsize::new(0));
        let on_drop = release.clone();
        let owner = Owner::new(Arc::default());
        let gone = Arc::new(AtomicBool::new(false));
        let connected = owner.start(unit.clone(), BOUND, gone.clone(), move |_| Ok::<_, ()>(Booking(on_drop))).unwrap();
        assert_eq!(connected.wait_ready(BOUND), Status::Ready);
        let frame = detach(attempt.sequence(), SOURCE, INPUT);
        let carried = permit.detach_growth(&frame, &gone, &unit, &owner, &connected).unwrap();
        gone.store(true, Ordering::Release);
        drop(connected);
        if qualified {
            parent.lock().unwrap().as_mut().unwrap().revision = 3;
            assert!(attempt.finish_after_pure_growth_tempfail(INPUT));
            assert_eq!(carried.wait_ready(BOUND), Status::Ready);
            parent.lock().unwrap().as_mut().unwrap().revision = 2;
        } else {
            drop(attempt);
        }
        assert_eq!(carried.wait_ready(BOUND), Status::Closed);
        wait_for(|| release.load(Ordering::Acquire) == 1);
    }
}

#[test]
fn the_owned_compiler_connection_requires_one_issued_peer_and_exact_admit_bytes() {
    for row in include_str!("compiler-unit.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, issued, peer, input, operation, changed, expected_ack, accepted] = fields.as_slice() else {
            panic!("{row}");
        };
        let attempts = Attempts::default();
        let (live, witness) = book();
        let root = active(&attempts, witness, 20);
        let unit = process(21);
        let request = format!(r#"{{"v":1,"op":"admit","pid":21,"localInputKey":"{INPUT}"}}"#);
        let mut delivery = None;
        if *issued != "no" {
            let cap = root.issue_unit_with(unit, INPUT, request.clone(), |_| Some(unit), |cargo| cargo.pid == 20).unwrap();
            assert_eq!(cap.attempt(), root.sequence());
            assert_eq!(cap.source_digest(), SOURCE);
            assert_eq!(cap.local_input_key(), INPUT);
            assert!(root.issue_unit_with(unit, INPUT, request.clone(), |_| Some(unit), |_| true).is_none());
            if *issued == "yes" {
                delivery = Some(cap);
            }
        }
        let peer = match *peer {
            "exact" => unit,
            "sibling" => process(22),
            "reused" => OwnerObservation { start_ms: unit.start_ms + 1, ..unit },
            _ => panic!("{name}"),
        };
        let frame = Frame::verified_shape(1, operation, root.sequence(), SOURCE.into(), if *input == "same" { INPUT.into() } else { OTHER.into() }).unwrap();
        let connected = AtomicBool::new(true);
        let acknowledges = AtomicUsize::new(0);
        let result = attempts.authorize_issued_with(&frame, peer, |cargo| cargo.pid == 20).and_then(|attached| {
            attached.exchange(
                &frame,
                || connected.load(Ordering::Acquire),
                |ack| {
                    assert_eq!(ack, format!(r#"{{"v":1,"op":"growth-attached","attempt":{},"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#, root.sequence()));
                    acknowledges.fetch_add(1, Ordering::AcqRel);
                    true
                },
                || {
                    match *changed {
                        "eof" => {
                            connected.store(false, Ordering::Release);
                            return None;
                        }
                        "book" => {
                            live.lock().unwrap().as_mut().unwrap().revision = 1;
                        }
                        "bytes" => return Some(request.replace("\"admit\"", "\"growth-detach\"") + "\n"),
                        "none" => {}
                        _ => panic!("{name}"),
                    }
                    Some(request.clone() + "\n")
                },
            )
        });
        assert_eq!(acknowledges.load(Ordering::Acquire), usize::from(*expected_ack == "yes"), "{name}");
        assert_eq!(result.is_some(), *accepted == "yes", "{name}");
        if *expected_ack == "yes" {
            assert!(attempts.authorize_issued_with(&frame, peer, |_| true).is_none(), "{name}");
        }
        drop(delivery);
    }
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn a_native_owned_child_tree_delivers_the_issued_unit_over_its_peer_socket() {
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::net::{UnixListener, UnixStream},
        process::{Command, Stdio},
    };
    const ROLE: &str = "SEMIO_COMPILER_ISSUER_FIXTURE_ROLE";
    const SOCKET: &str = "SEMIO_COMPILER_ISSUER_FIXTURE_SOCKET";
    let (_, module) = module_path!().split_once("::").unwrap();
    let test = format!("{module}::a_native_owned_child_tree_delivers_the_issued_unit_over_its_peer_socket");
    let expected_reply = |op: &str| {
        include_str!("growth-reply.tsv")
            .lines()
            .skip(1)
            .find_map(|line| {
                let (name, rest) = line.split_once('\t')?;
                let (valid, wire) = rest.split_once('\t')?;
                (name == op && valid == "yes").then_some(wire)
            })
            .unwrap()
    };
    let actor = |role: &str, path: &std::path::Path| {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", &test, "--nocapture", "--test-threads=1"]).env(ROLE, role).env(SOCKET, path);
        command
    };
    if let Some(role) = std::env::var_os(ROLE) {
        let path = std::env::var_os(SOCKET).unwrap();
        if role == "cargo" {
            let mut compiler = actor("wrapper", std::path::Path::new(&path)).stdout(Stdio::null()).spawn().unwrap();
            println!("controlled-wrapper={}", compiler.id());
            std::io::stdout().flush().unwrap();
            assert!(compiler.wait().unwrap().success());
        } else {
            assert_eq!(role, "wrapper");
            let mut stream = UnixStream::connect(path).unwrap();
            stream.set_read_timeout(Some(BOUND)).unwrap();
            writeln!(stream, r#"{{"v":1,"op":"growth-attach","attempt":1,"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#).unwrap();
            let mut reply = String::new();
            BufReader::new(&stream).read_line(&mut reply).unwrap();
            assert_eq!(reply.trim_end(), format!(r#"{{"v":1,"op":"growth-attached","attempt":1,"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#));
            writeln!(stream, r#"{{"v":1,"op":"admit","pid":{},"localInputKey":"{INPUT}"}}"#, std::process::id()).unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            reply.clear();
            reader.read_line(&mut reply).unwrap();
            assert_eq!(reply.trim_end(), expected_reply("growth-pending"));
            writeln!(stream, r#"{{"v":1,"op":"growth-detach","attempt":1,"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#).unwrap();
            reply.clear();
            reader.read_line(&mut reply).unwrap();
            assert_eq!(reply.trim_end(), expected_reply("growth-detached"));
        }
        return;
    }
    let path = std::path::PathBuf::from(format!("compiler-issuer-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut cargo = actor("cargo", &path).stdout(Stdio::piped()).spawn().unwrap();
    let parent = ParentBook { holder: semio_framework_process_identity::observe(u64::from(std::process::id())).unwrap(), ..parent() };
    let observed = parent.clone();
    let witness: super::BookObserver = Arc::new(move || Some(observed.clone()));
    let attempts = Attempts::default();
    let owned = attempts.reserve(SOURCE, parent.clone(), witness.clone()).unwrap();
    assert!(owned.activate(cargo.id()));
    let mut lines = BufReader::new(cargo.stdout.take().unwrap());
    let pid = (&mut lines).lines().map_while(Result::ok).find_map(|line| line.split_once("controlled-wrapper=")?.1.split_ascii_whitespace().next()?.parse::<u32>().ok()).expect("observed compiler PID");
    let request = format!(r#"{{"v":1,"op":"admit","pid":{pid},"localInputKey":"{INPUT}"}}"#);
    let wrapper = semio_framework_process_identity::observe(u64::from(pid)).expect("observed wrapper child");
    let issued = owned.issue_unit(wrapper, INPUT, request.clone()).expect("registered wrapper child");
    assert_eq!(issued.attempt(), 1);
    assert_eq!(issued.source_digest(), SOURCE);
    assert_eq!(issued.local_input_key(), INPUT);
    let mut accepted = None;
    wait_for(|| match listener.accept() {
        Ok((stream, _)) => {
            accepted = Some(stream);
            true
        }
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => false,
        Err(error) => panic!("controlled accept: {error}"),
    });
    let mut stream = accepted.unwrap();
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(BOUND)).unwrap();
    let peer = crate::peer::observe_unix(&stream).unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim_end(), format!(r#"{{"v":1,"op":"growth-attach","attempt":1,"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#));
    let frame = Frame::verified_shape(1, "growth-attach", 1, SOURCE.into(), INPUT.into()).unwrap();
    let admitted = attempts.authorize(&frame, peer).expect("exact peer admission");
    let (actual, permit) = admitted
        .exchange(
            &frame,
            || true,
            |reply| writeln!(stream, "{reply}").is_ok(),
            || {
                let mut bytes = String::new();
                reader.read_line(&mut bytes).ok()?;
                Some(bytes)
            },
        )
        .expect("scoped admission bytes");
    assert_eq!(actual, request + "\n");
    assert!(permit.current());
    let owner = super::growth::Pending::new(Arc::default());
    let port = Arc::new(checked_growth::Port::default());
    let gone = Arc::new(AtomicBool::new(false));
    let verdict = owner.acquire(
        checked_growth::request(&parent, &permit, gone.clone()),
        port.clone(),
        |reply| writeln!(stream, "{reply}").is_ok(),
        |_| {
            let mut detach_line = String::new();
            if !matches!(reader.read_line(&mut detach_line), Ok(count) if count > 0) {
                return super::growth::Read::Closed;
            }
            assert_eq!(detach_line.trim_end(), format!(r#"{{"v":1,"op":"growth-detach","attempt":1,"sourceDigest":"{SOURCE}","localInputKey":"{INPUT}"}}"#));
            super::growth::Read::Frame(Some(detach(1, SOURCE, INPUT)))
        },
    );
    assert!(matches!(verdict, super::growth::Verdict::End));
    gone.store(true, Ordering::Release);
    let mut status = None;
    wait_for(|| {
        status = cargo.try_wait().unwrap();
        status.is_some()
    });
    assert!(status.unwrap().success());
    assert!(!permit.current());
    assert!(owned.finish_after_pure_growth_tempfail(INPUT));
    wait_for(|| port.started.load(Ordering::Acquire) == 1);
    let next = attempts.reserve(SOURCE, parent.clone(), witness).unwrap();
    assert!(next.activate_with(process(30), |_, _| true));
    let (_delivery, retried) = checked_growth::issue(&attempts, &next, 32);
    port.available.store(true, Ordering::Release);
    let verdict = owner.acquire(
        checked_growth::request(&parent, &retried, Arc::default()),
        port.clone(),
        |_| true,
        |_| {
            std::thread::sleep(Duration::from_millis(1));
            super::growth::Read::Idle
        },
    );
    assert!(matches!(verdict, super::growth::Verdict::Funded(_)));
    assert_eq!(port.started.load(Ordering::Acquire), 1);
    drop(next);
    std::fs::remove_file(path).unwrap();
}

#[path = "🔌️growth.rs"]
mod checked_growth;
