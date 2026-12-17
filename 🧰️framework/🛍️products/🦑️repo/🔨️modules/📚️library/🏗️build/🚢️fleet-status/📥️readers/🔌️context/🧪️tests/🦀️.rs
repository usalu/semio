use super::*;
use std::sync::atomic::AtomicUsize;

const TICK: Duration = Duration::from_millis(5);
const SHORT: Duration = Duration::from_millis(100);
const LONG: Duration = Duration::from_secs(3);

fn task(id: &'static str, delay: Duration, work: impl FnOnce(Arc<Slot>) -> Result<(), String> + Send + 'static) -> Task<()> {
    Task { id, deadline: Instant::now() + delay, stop: Arc::default(), work: Some(Box::new(work)) }
}

fn check(name: &str, value: &Outcome<()>) {
    let expected = include_str!("🔣️.tsv").lines().filter_map(|line| line.split_once('\t'))
        .find(|(row, _)| *row == name).unwrap().1.rsplit('\t').next().unwrap();
    let observed = match value {
        Outcome::Read(Ok(())) => "read",
        Outcome::Read(Err(error)) => panic!("{name}: {error}"),
        Outcome::Deadline => "deadline",
        Outcome::Cancelled => "cancelled",
    };
    assert_eq!(observed, expected, "{name}");
}

#[test]
fn unwatch_returns_before_a_blocked_reader_and_rewatch_does_not_duplicate_it() {
    let stop = Arc::default();
    let slots = ReaderSlots::default();
    let calls = Arc::new(AtomicUsize::new(0));
    let (release, drain) = mpsc::channel();
    let (entered, observed) = mpsc::channel();
    let (done, completed) = mpsc::channel();
    let (flags, occupancy, first) = (Arc::clone(&stop), slots.clone(), calls.clone());
    let active = task("workers", LONG, move |_| {
        first.fetch_add(1, Ordering::SeqCst);
        entered.send(()).unwrap();
        drain.recv_timeout(LONG).unwrap();
        Ok(())
    });
    let local_stop = active.stop.clone();
    let watcher = std::thread::spawn(move || {
        let result = run(vec![active], &occupancy, &flags, TICK, |_, _| {});
        done.send(result).unwrap();
    });
    observed.recv_timeout(LONG).unwrap();
    stop.store(true, Ordering::Release);
    check("unwatch", &completed.recv_timeout(Duration::from_secs(1)).unwrap()[0].0);
    assert!(local_stop.load(Ordering::Acquire));
    watcher.join().unwrap();

    let attempts = calls.clone();
    let replacement = run(vec![
        task("workers", SHORT, move |_| { attempts.fetch_add(1, Ordering::SeqCst); Ok(()) }),
        task("capacity", LONG, |_| Ok(())),
    ], &slots, &Arc::default(), TICK, |_, _| {});
    check("replacement", &replacement[0].0);
    check("independent", &replacement[1].0);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    release.send(()).unwrap();
    let next = run(vec![task("workers", LONG, move |_| { calls.fetch_add(1, Ordering::SeqCst); Ok(()) })], &slots, &Arc::default(), TICK, |_, _| {});
    check("after-drain", &next[0].0);
}

#[test]
fn physical_child_retains_its_slot_after_outer_reader_returns() {
    let slots = ReaderSlots::default();
    let (release, drain) = mpsc::channel();
    let first = run(vec![task("backlog", LONG, move |slot| {
        std::thread::spawn(move || { let _slot = slot; drain.recv_timeout(LONG).unwrap(); });
        Ok(())
    })], &slots, &Arc::default(), TICK, |_, _| {});
    check("independent", &first[0].0);
    let blocked = run(vec![task("backlog", SHORT, |_| panic!("duplicate physical reader"))], &slots, &Arc::default(), TICK, |_, _| {});
    check("child-still-draining", &blocked[0].0);
    release.send(()).unwrap();
    let fresh = run(vec![task("backlog", LONG, |_| Ok(()))], &slots, &Arc::default(), TICK, |_, _| {});
    check("after-drain", &fresh[0].0);
}

#[test]
fn cancelled_or_expired_wave_does_not_open_a_reader() {
    let slots = ReaderSlots::default();
    let cancel = Arc::new(AtomicBool::new(true));
    let cancelled = run(vec![task("fleet", LONG, |_| panic!("cancelled reader opened"))], &slots, &cancel, TICK, |_, _| {});
    check("pre-cancel", &cancelled[0].0);
    let expired = run(vec![task("fleet", Duration::ZERO, |_| panic!("expired reader opened"))], &slots, &Arc::default(), TICK, |_, _| {});
    check("expired", &expired[0].0);
}

#[test]
fn a_late_success_cannot_replace_the_deadline_outcome() {
    let slots = ReaderSlots::default();
    let (release, drain) = mpsc::channel();
    let (entered, observed) = mpsc::channel();
    let active = task("memory", Duration::from_millis(300), move |_| {
        entered.send(()).unwrap();
        drain.recv_timeout(LONG).unwrap();
        Ok(())
    });
    let physical = slots.clone();
    let collector = std::thread::spawn(move || {
        run(vec![active], &physical, &Arc::default(), TICK, |_, _| {})
    });
    observed.recv_timeout(LONG).unwrap();
    check("active-deadline", &collector.join().unwrap()[0].0);
    release.send(()).unwrap();
    let fresh = run(vec![task("memory", LONG, |_| Ok(()))], &slots, &Arc::default(), TICK, |_, _| {});
    check("after-drain", &fresh[0].0);
}
