//! 🧪️ Public cold executor spawn, wake and cancellation laws.
use semio_plugin_actor_host::executor::{ColdFutureExecutor};
use std::{cell::{Cell, RefCell}, future::Future, pin::Pin, rc::Rc, task::{Context, Poll as StdPoll, Waker}};


struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> StdPoll<()> {
        if self.yielded {
            StdPoll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            StdPoll::Pending
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn spawn_runs_a_ready_task_to_completion() {
    let executor = ColdFutureExecutor::new();
    let ran = Rc::new(Cell::new(false));
    let ran_inner = ran.clone();
    executor
        .spawn(async move {
            ran_inner.set(true);
        })
        .expect("fixed executor admission");
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(ran.get(), "task body must have run");
    assert!(!pending, "no task should remain pending");
}

#[semio_framework_async_macros::async_test]
async fn a_self_waking_task_is_polled_again_within_the_same_pass() {
    let executor = ColdFutureExecutor::new();
    executor.spawn(YieldOnce { yielded: false }).expect("fixed executor admission");
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(!pending, "YieldOnce must complete within the iteration budget");
}

#[semio_framework_async_macros::async_test]
async fn a_task_that_never_wakes_stays_pending_until_woken() {
    let executor = ColdFutureExecutor::new();
    let waker_cell: Rc<RefCell<Option<Waker>>> = Rc::new(RefCell::new(None));
    let waker_cell_inner = waker_cell.clone();
    struct ParkForever {
        cell: Rc<RefCell<Option<Waker>>>,
        done: Rc<Cell<bool>>,
    }
    impl Future for ParkForever {
        type Output = ();
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> StdPoll<()> {
            if self.done.get() {
                StdPoll::Ready(())
            } else {
                *self.cell.borrow_mut() = Some(cx.waker().clone());
                StdPoll::Pending
            }
        }
    }
    let done = Rc::new(Cell::new(false));
    let done_inner = done.clone();
    executor.spawn(ParkForever { cell: waker_cell_inner, done: done_inner }).expect("fixed executor admission");
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(pending, "task must stay parked until its waker fires");
    assert!(!executor.has_ready(), "a parked task must not remain in the ready queue");

    done.set(true);
    waker_cell.borrow().as_ref().expect("poll must have captured a waker").wake_by_ref();
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(!pending, "waking must let the task observe `done` and complete");
}

#[semio_framework_async_macros::async_test]
async fn cancel_before_the_first_run_until_idle_drops_the_future_without_ever_polling_it() {
    struct DropFlag(Rc<Cell<bool>>);
    impl Drop for DropFlag {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let executor = ColdFutureExecutor::new();
    let polled = Rc::new(Cell::new(false));
    let dropped = Rc::new(Cell::new(false));
    let polled_inner = polled.clone();
    let flag = DropFlag(dropped.clone());
    let id = executor
        .spawn(async move {
            let _flag = flag;
            polled_inner.set(true);
        })
        .expect("fixed executor admission");
    let detached = executor.detach(id).expect("exact detached future");
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(!polled.get(), "a cancelled task's body must never run");
    assert!(!dropped.get(), "detaching must not synchronously drop the future");
    drop(detached);
    assert!(dropped.get(), "the explicit disposal owner controls the future's final drop");
    assert!(!pending, "nothing should remain pending after cancelling the only task");
}

/// 🔁️ The freed slot comes back — cancel must not leak the index forever. The fixed arena hands
/// its slots out FIFO from a pool pre-filled with every index, so the detached one is handed back
/// after one full rotation, not on the very next spawn; walking the rotation is what proves it was
/// returned to the pool at all, and the generation clause is asserted on that exact handback.
#[semio_framework_async_macros::async_test]
async fn cancel_of_a_parked_task_drops_it_and_frees_its_slot_for_reuse() {
    let executor = ColdFutureExecutor::new();
    let waker_cell: Rc<RefCell<Option<Waker>>> = Rc::new(RefCell::new(None));
    let waker_cell_inner = waker_cell.clone();
    struct ParkForever {
        cell: Rc<RefCell<Option<Waker>>>,
    }
    impl Future for ParkForever {
        type Output = ();
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> StdPoll<()> {
            *self.cell.borrow_mut() = Some(cx.waker().clone());
            StdPoll::Pending
        }
    }
    let id = executor.spawn(ParkForever { cell: waker_cell_inner }).expect("fixed executor admission");
    let pending = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(pending, "task must be parked");
    drop(executor.detach(id).expect("exact detached future"));
    assert!(!executor.has_pending(), "cancelling the only parked task must clear has_pending");
    let mut reused = None;
    loop {
        let Ok(next) = executor.spawn(async move {}) else { break };
        if next as u32 == id as u32 {
            reused = Some(next);
            break;
        }
    }
    let reused = reused.expect("a detached slot must be reusable by a later spawn");
    assert_ne!(reused, id, "slot reuse must advance generation authority");
    assert_eq!(reused as u32, id as u32, "a detached slot must be reusable by a later spawn");
}

/// ⏹️ Finishes and frees the slot
#[semio_framework_async_macros::async_test]
async fn cancel_is_idempotent_for_an_unknown_or_already_finished_id() {
    let executor = ColdFutureExecutor::new();
    assert!(executor.detach(999).is_none());
    let id = executor.spawn(async move {}).expect("fixed executor admission");
    let _ = executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8));
    assert!(executor.detach(id).is_none());
    assert!(executor.detach(id).is_none());
}

