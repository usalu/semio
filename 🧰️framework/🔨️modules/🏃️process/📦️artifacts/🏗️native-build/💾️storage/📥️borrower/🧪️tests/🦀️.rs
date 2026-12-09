use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::time::Duration;

struct Held(Arc<AtomicUsize>);

impl Lease for Held {}

impl Drop for Held { fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); } }

fn borrower() -> (Borrower, Arc<AtomicUsize>) { let released = Arc::new(AtomicUsize::new(0)); (Borrower::accept(Box::new(Held(released.clone()))), released) }

#[test]
fn operations_beyond_the_pending_table_queue_in_order_and_a_closed_borrower_refuses() {
    let (borrower, released) = borrower();
    let (active, peak, order) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..100).map(|index| { let (borrower, active, peak, order) = (&borrower, &active, &peak, &order); scope.spawn(move || borrower.operate(|_| { let now = active.fetch_add(1, Ordering::SeqCst) + 1; peak.fetch_max(now, Ordering::SeqCst); std::thread::sleep(Duration::from_millis(2)); active.fetch_sub(1, Ordering::SeqCst); order.lock().unwrap().push(index); Ok(index) })) }).collect();
        for handle in handles { handle.join().unwrap().unwrap(); }
    });
    assert!(peak.load(Ordering::SeqCst) <= 32);
    assert_eq!(order.lock().unwrap().len(), 100);
    assert!(borrower.close().is_ok());
    assert!(borrower.released() && released.load(Ordering::SeqCst) == 1);
    assert!(borrower.operate(|_| Ok(())).unwrap_err().contains("released"));
}

#[test]
fn a_queued_operation_is_refused_when_the_borrower_closes_and_close_drains_the_accepted_ones() {
    let (borrower, released) = borrower();
    let gate = Arc::new(Barrier::new(33));
    std::thread::scope(|scope| {
        let blockers: Vec<_> = (0..32).map(|_| { let (borrower, gate) = (&borrower, gate.clone()); scope.spawn(move || borrower.operate(|_| { gate.wait(); Ok(()) })) }).collect();
        std::thread::sleep(Duration::from_millis(150));
        let queued = scope.spawn(|| borrower.operate(|_| Ok(())));
        std::thread::sleep(Duration::from_millis(60));
        let closing = scope.spawn(|| borrower.close());
        assert!(queued.join().unwrap().unwrap_err().contains("admission closed or full"));
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(released.load(Ordering::SeqCst), 0);
        gate.wait();
        for blocker in blockers { blocker.join().unwrap().unwrap(); }
        assert!(closing.join().unwrap().is_ok());
    });
    assert_eq!(released.load(Ordering::SeqCst), 1);
}

#[test]
fn a_hundred_nested_operations_complete_in_one_frame_and_the_frame_drains_before_it_ends() {
    let (borrower, _) = borrower();
    let done = AtomicUsize::new(0);
    borrower.operate(|frame| {
        std::thread::scope(|scope| { for _ in 0..100 { let (frame, done) = (frame, &done); scope.spawn(move || frame.operate(|_| { std::thread::sleep(Duration::from_millis(1)); done.fetch_add(1, Ordering::SeqCst); Ok(()) }).unwrap()); } });
        Ok(())
    }).unwrap();
    assert_eq!(done.load(Ordering::SeqCst), 100);
    borrower.stop();
    assert!(borrower.operate(|_| Ok(())).unwrap_err().contains("closed or full"));
}

#[test]
fn the_failures_of_accepted_work_are_reported_after_the_confirmed_release() {
    let (borrower, released) = borrower();
    assert_eq!(borrower.operate::<()>(|_| Err("first".to_owned())).unwrap_err(), "first");
    assert_eq!(borrower.operate::<()>(|_| Err("second".to_owned())).unwrap_err(), "second");
    assert_eq!(borrower.close().unwrap_err(), ["first", "second"]);
    assert_eq!(released.load(Ordering::SeqCst), 1);
}

#[test]
fn an_operation_identity_names_only_its_live_frame() {
    let (borrower, _) = borrower();
    let kept = Mutex::new(None);
    borrower.operate(|frame| { let identity = frame.identity()?; frame.require(identity)?; *kept.lock().unwrap() = Some(identity); frame.operate(|nested| { assert!(nested.require(identity).is_err()); Ok(()) }) }).unwrap();
    assert!(kept.lock().unwrap().is_some());
}
