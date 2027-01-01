use super::*;
use std::cell::Cell;
use std::task::Poll as StdPoll;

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
    let pending = executor.run_until_idle(8);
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
    let pending = executor.run_until_idle(8);
    assert!(pending, "task must be parked");
    drop(executor.detach(id).expect("exact detached future"));
    assert!(!executor.has_pending(), "cancelling the only parked task must clear has_pending");
    let mut reused = None;
    for _ in 0..LOCAL_EXECUTOR_TASK_SLOTS {
        let next = executor.spawn(async move {}).expect("reused fixed executor slot");
        if next as u32 == id as u32 {
            reused = Some(next);
            break;
        }
    }
    let reused = reused.expect("a detached slot must be reusable by a later spawn");
    assert_ne!(reused, id, "slot reuse must advance generation authority");
    assert_eq!(reused as u32, id as u32, "a detached slot must be reusable by a later spawn");
}

#[semio_framework_async_macros::async_test]
async fn spawn_with_id_hands_the_reserved_id_to_the_future_builder_before_it_ever_runs() {
    let executor = ColdFutureExecutor::new();
    let seen_id: Rc<Cell<Option<TaskId>>> = Rc::new(Cell::new(None));
    let seen_id_inner = seen_id.clone();
    let id = executor
        .spawn_with_id(move |id| {
            Box::pin(async move {
                seen_id_inner.set(Some(id));
            })
        })
        .expect("fixed executor admission");
    let pending = executor.run_until_idle(8);
    assert!(!pending);
    assert_eq!(seen_id.get(), Some(id), "the future must observe the SAME id spawn_with_id returned");
}

/// ⏹️ Finishes and frees the slot
#[semio_framework_async_macros::async_test]
async fn cancel_is_idempotent_for_an_unknown_or_already_finished_id() {
    let executor = ColdFutureExecutor::new();
    assert!(executor.detach(999).is_none());
    let id = executor.spawn(async move {}).expect("fixed executor admission");
    let _ = executor.run_until_idle(8);
    assert!(executor.detach(id).is_none());
    assert!(executor.detach(id).is_none());
}

#[semio_framework_async_macros::async_test]
async fn detach_and_reuse_ten_times_capacity_never_accumulates_stale_ready_authority() {
    let executor = ColdFutureExecutor::new();
    for _ in 0..LOCAL_EXECUTOR_TASK_SLOTS * 10 {
        let id = executor.spawn(async move {}).expect("one fixed task slot remains reusable");
        drop(executor.detach(id).expect("ready task detaches by exact generation"));
        let inner = executor.inner.borrow();
        assert_eq!(inner.ready_len, 0);
        assert_eq!(inner.live, 0);
        assert_eq!(inner.free.len(), LOCAL_EXECUTOR_TASK_SLOTS);
    }
}

#[semio_framework_async_macros::async_test]
async fn rejected_reactor_task_is_bounded_disposed_without_drop() {
    struct RejectedTask {
        remaining: usize,
    }
    impl ReactorTask for RejectedTask {
        fn step(&mut self, _budget: ReactorTaskBudget) -> ReactorTaskStep {
            ReactorTaskStep::Blocked { reason: "not admitted" }
        }

        fn close_step(&mut self, _budget: ReactorTaskBudget) -> ReactorTaskStep {
            if self.remaining == 0 {
                ReactorTaskStep::Complete
            } else {
                self.remaining -= 1;
                ReactorTaskStep::Pending { processed_units: 1, processed_bytes: 0 }
            }
        }

        fn terminal_is_empty(&self) -> bool {
            self.remaining == 0
        }
    }

    let executor = ReactorExecutor::new();
    executor.inner.borrow_mut().allocation_admitted = false;
    let mut rejected = match executor.admit(1, 2, 3, 3, Box::new(RejectedTask { remaining: 2 })) {
        Ok(_) => panic!("forced admission failure was accepted"),
        Err(rejected) => rejected,
    };
    let budget = ReactorTaskBudget { operation: 2, generation: 3, cancellation_generation: 3, maximum_units: 1, maximum_bytes: 0, deadline: std::time::Instant::now() + std::time::Duration::from_millis(8) };
    assert!(matches!(rejected.close_step(budget), ReactorTaskStep::Pending { .. }));
    assert!(matches!(rejected.close_step(budget), ReactorTaskStep::Pending { .. }));
    assert_eq!(rejected.close_step(budget), ReactorTaskStep::Complete);
}

#[semio_framework_async_macros::async_test]
async fn reactor_executor_shutdown_drains_every_slot_before_terminal_drop() {
    struct EmptyTask;
    impl ReactorTask for EmptyTask {
        fn step(&mut self, _budget: ReactorTaskBudget) -> ReactorTaskStep {
            ReactorTaskStep::Pending { processed_units: 1, processed_bytes: 0 }
        }

        fn close_step(&mut self, _budget: ReactorTaskBudget) -> ReactorTaskStep {
            ReactorTaskStep::Complete
        }

        fn terminal_is_empty(&self) -> bool {
            true
        }
    }

    let executor = ReactorExecutor::new();
    assert!(executor.pre_admit());
    for operation in 0..LOCAL_EXECUTOR_TASK_SLOTS as u64 {
        assert!(executor.admit(1, operation, 1, 1, Box::new(EmptyTask)).is_ok());
    }
    executor.begin_shutdown();
    let budget = ReactorTaskBudget { operation: 0, generation: 0, cancellation_generation: 0, maximum_units: 1, maximum_bytes: 0, deadline: std::time::Instant::now() + std::time::Duration::from_secs(5) };
    for _ in 0..LOCAL_EXECUTOR_TASK_SLOTS * 3 + 1 {
        if executor.shutdown_step(budget) == ReactorTaskStep::Complete {
            break;
        }
    }
    let inner = executor.inner.borrow();
    assert_eq!(inner.live, 0);
    assert!(inner.free.is_empty());
    assert!(inner.slots.is_empty());
}
