pub mod retained_turn_fixtures {
    use super::*;

    fn runner_with(pool: Arc<semio_framework_async::WorkerPool>, owner: Option<ActorTurnOwner>, mailbox: ArtifactMailboxClose) -> Arc<ActorRunner> {
        Arc::new(ActorRunner {
            pool,
            io_reactor: None,
            generation: 1,
            turn: std::sync::Mutex::new(owner),
            terminal_turn: std::sync::Mutex::new(None),
            mailbox,
            private_custody: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            scheduled: std::sync::atomic::AtomicBool::new(false),
            wake_requested: std::sync::atomic::AtomicBool::new(false),
            turn_generation: std::sync::atomic::AtomicU64::new(1),
            deadline_armed: std::sync::atomic::AtomicBool::new(false),
            deadline_generation: std::sync::atomic::AtomicU64::new(1),
            deadline_at_ms: std::sync::atomic::AtomicU64::new(u64::MAX),
            retry_armed: std::sync::atomic::AtomicBool::new(false),
            retry_generation: std::sync::atomic::AtomicU64::new(1),
            retry_job: std::sync::Mutex::new(None),
            terminal_job: std::sync::Mutex::new(None),
            terminal_reason: std::sync::Mutex::new(None),
            terminal_empty_callback: std::sync::Mutex::new(None),
            self_retained: std::sync::Mutex::new(None),
            external_tickets: std::sync::atomic::AtomicUsize::new(0),
            close_requested: std::sync::atomic::AtomicBool::new(false),
            terminal: std::sync::atomic::AtomicBool::new(false),
            complete: std::sync::atomic::AtomicBool::new(false),
        })
    }

    pub fn fixture_runner_handle(pool: Arc<semio_framework_async::WorkerPool>, generation: u64, mailbox: ArtifactMailboxClose) -> ArtifactActorRunnerHandle {
        let runner = runner_with(pool, None, mailbox);
        let runner = Arc::new(ActorRunner { generation, ..Arc::try_unwrap(runner).ok().expect("fixture runner has one owner") });
        *runner.self_retained.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(runner.clone());
        ArtifactActorRunnerHandle { generation, runner }
    }

    #[test]
    fn terminal_future_close_is_blocked_only_for_private_custody() {
        use std::sync::atomic::{AtomicUsize,Ordering};
        struct Sentinel(Arc<AtomicUsize>);
        impl Drop for Sentinel { fn drop(&mut self) { self.0.fetch_add(1,Ordering::SeqCst); } }
        let law=include_str!("future-close.txt");
        assert!(law.lines().any(|line|line=="ordinary=closed"));
        assert!(law.lines().any(|line|line=="private=retained"));
        for protected in [false,true] {
            let pool=Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1)));
            pool.shutdown().unwrap();
            let drops=Arc::new(AtomicUsize::new(0));
            let sentinel=Sentinel(drops.clone());
            let future:ActorTurnFuture=Box::pin(async move { let _owner=sentinel; std::future::pending::<(Box<ArtifactActor>,ArtifactDrive)>().await });
            let (_,receiver)=artifact_mailbox_pair();
            let runner=runner_with(pool,Some(ActorTurnOwner::Future(future)),receiver.close_handle());
            runner.private_custody.store(protected,Ordering::Release);
            runner.cancel();
            if let Some(job)=runner.take_terminal_job(){runner.close_terminal_job(job);}
            assert_eq!(runner.close_one_terminal_owner(),!protected);
            assert_eq!(drops.load(Ordering::SeqCst),usize::from(!protected));
            if protected {
                runner.private_custody.store(false,Ordering::Release);
                assert!(runner.close_one_terminal_owner());
                assert_eq!(drops.load(Ordering::SeqCst),1);
            }
        }
    }

    #[test]
    fn cancelled_private_turn_recovery_polls_only_the_retained_future() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().unwrap();
        let polls = Arc::new(AtomicUsize::new(0));
        let observed = polls.clone();
        let future: ActorTurnFuture = Box::pin(std::future::poll_fn(move |_| {
            observed.fetch_add(1, Ordering::SeqCst);
            std::task::Poll::Pending
        }));
        let (_, receiver) = artifact_mailbox_pair();
        let runner = runner_with(pool, Some(ActorTurnOwner::Future(future)), receiver.close_handle());
        runner.private_custody.store(true, Ordering::Release);
        runner.begin_terminal(ArtifactActorTerminalReason::Cancelled);
        assert!(include_str!("future-close.txt").lines().any(|line| line == "cancelled-private=poll"));
        assert!(runner.poll_terminal_private_turn());
        assert_eq!(polls.load(Ordering::SeqCst), 1);
        assert!(matches!(*runner.terminal_turn.lock().unwrap(), Some(ActorTurnOwner::Future(_))));
        runner.scheduled.store(true, Ordering::Release);
        let generation = runner.turn_generation.load(Ordering::Acquire);
        runner.request_wake(generation.wrapping_sub(1));
        assert!(!runner.wake_requested.load(Ordering::Acquire));
        runner.request_wake(generation);
        assert!(runner.wake_requested.swap(false, Ordering::AcqRel));
        runner.scheduled.store(false, Ordering::Release);
        *runner.terminal_reason.lock().unwrap() = Some(ArtifactActorTerminalReason::TurnFault);
        assert!(!runner.poll_terminal_private_turn());
        assert_eq!(polls.load(Ordering::SeqCst), 1);
        runner.private_custody.store(false, Ordering::Release);
        assert!(runner.close_one_terminal_owner());
    }

    #[test]
    fn stale_generation_wake_cannot_schedule_or_mutate_current_turn() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (_, receiver) = artifact_mailbox_pair();
        let runner = runner_with(pool, None, receiver.close_handle());
        runner.request_wake(0);
        assert!(!runner.scheduled.load(std::sync::atomic::Ordering::Acquire));
        assert!(!runner.terminal.load(std::sync::atomic::Ordering::Acquire));
        runner.request_wake(1);
        assert_eq!(*runner.terminal_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner), Some(ArtifactActorTerminalReason::Pool(semio_framework_async::WorkerSubmitErrorKind::Shutdown)));
        assert!(runner.take_terminal_job().is_some(), "shutdown returns the exact rejected closure to observable terminal ownership");
    }

    #[test]
    fn retained_readiness_wake_after_turn_release_is_observed_once() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        let worker_entered = Arc::new(std::sync::Barrier::new(2));
        let worker_release = Arc::new(std::sync::Barrier::new(2));
        let worker_entered_job = worker_entered.clone();
        let worker_release_job = worker_release.clone();
        pool.submit(
            semio_framework_async::Lane::UserVisible,
            Box::new(move || {
                worker_entered_job.wait();
                worker_release_job.wait();
            }),
        );
        worker_entered.wait();
        let polls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let future_polls = polls.clone();
        let future: ActorTurnFuture = Box::pin(std::future::poll_fn(move |_| {
            future_polls.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            std::task::Poll::Pending
        }));
        let (_, receiver) = artifact_mailbox_pair();
        let runner = runner_with(pool.clone(), Some(ActorTurnOwner::Future(future)), receiver.close_handle());
        runner.scheduled.store(true, std::sync::atomic::Ordering::Release);
        let observed = runner.release_scheduled_after_turn_with(|| {
            assert!(!runner.scheduled.load(std::sync::atomic::Ordering::Acquire));
            runner.request_wake(runner.turn_generation.load(std::sync::atomic::Ordering::Acquire));
        });
        assert!(observed);
        assert!(!runner.wake_requested.load(std::sync::atomic::Ordering::Acquire));
        assert!(runner.scheduled.load(std::sync::atomic::Ordering::Acquire));
        worker_release.wait();
        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        while runner.scheduled.load(std::sync::atomic::Ordering::Acquire) && std::time::Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert_eq!(polls.load(std::sync::atomic::Ordering::Acquire), 1);
        assert!(!runner.scheduled.load(std::sync::atomic::Ordering::Acquire));
        runner.cancel();
        let cancel_deadline = std::time::Instant::now() + Duration::from_secs(1);
        while !runner.complete.load(std::sync::atomic::Ordering::Acquire) && std::time::Instant::now() < cancel_deadline {
            std::thread::yield_now();
        }
        assert!(runner.complete.load(std::sync::atomic::Ordering::Acquire));
        pool.shutdown().expect("fixture pool shuts down after exact readiness successor");
    }

    #[test]
    fn turn_fault_and_cancel_retain_then_close_one_owner_per_grant() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (sender, receiver) = artifact_mailbox_pair();
        sender.send(ArtifactActorMsg::ExternalChanged).expect("first terminal mailbox owner");
        sender.send(ArtifactActorMsg::Detach).expect("second terminal mailbox owner");
        let fault: ActorTurnFuture = Box::pin(async { panic!("fixture turn fault") });
        let runner = runner_with(pool, Some(ActorTurnOwner::Future(fault)), receiver.close_handle());
        runner.scheduled.store(true, std::sync::atomic::Ordering::Release);
        runner.clone().run_job();
        assert_eq!(*runner.terminal_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner), Some(ArtifactActorTerminalReason::TurnFault));
        assert!(runner.close_one_terminal_owner());
        assert!(runner.mailbox.has_pending());
        assert!(runner.close_one_terminal_owner());
        assert!(!runner.mailbox.has_pending());
        assert!(runner.close_one_terminal_owner(), "retained fault future is a distinct terminal owner");

        let (_, receiver) = artifact_mailbox_pair();
        let cancelled: ActorTurnFuture = Box::pin(async { std::future::pending::<(Box<ArtifactActor>, ArtifactDrive)>().await });
        let cancelled_runner = runner_with(runner.pool.clone(), Some(ActorTurnOwner::Future(cancelled)), receiver.close_handle());
        cancelled_runner.cancel();
        assert_eq!(*cancelled_runner.terminal_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner), Some(ArtifactActorTerminalReason::Cancelled));
    }

    #[test]
    fn cancellation_cannot_complete_before_an_inflight_turn_returns_its_exact_owner() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        let worker_entered = Arc::new(std::sync::Barrier::new(2));
        let worker_release = Arc::new(std::sync::Barrier::new(2));
        let worker_entered_job = worker_entered.clone();
        let worker_release_job = worker_release.clone();
        pool.submit(
            semio_framework_async::Lane::UserVisible,
            Box::new(move || {
                worker_entered_job.wait();
                worker_release_job.wait();
            }),
        );
        worker_entered.wait();

        let turn_entered = Arc::new(std::sync::Barrier::new(2));
        let turn_release = Arc::new(std::sync::Barrier::new(2));
        let turn_entered_future = turn_entered.clone();
        let turn_release_future = turn_release.clone();
        let future: ActorTurnFuture = Box::pin(std::future::poll_fn(move |_| {
            turn_entered_future.wait();
            turn_release_future.wait();
            std::task::Poll::Pending
        }));
        let (_, receiver) = artifact_mailbox_pair();
        let runner = runner_with(pool.clone(), Some(ActorTurnOwner::Future(future)), receiver.close_handle());
        runner.scheduled.store(true, std::sync::atomic::Ordering::Release);
        let active = runner.clone();
        let active_turn = std::thread::spawn(move || active.run_job());
        turn_entered.wait();
        runner.cancel();
        assert!(runner.scheduled.load(std::sync::atomic::Ordering::Acquire));
        assert!(!runner.complete.load(std::sync::atomic::Ordering::Acquire));
        assert!(runner.terminal_turn.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none());
        turn_release.wait();
        active_turn.join().expect("inflight turn returns");
        assert!(runner.terminal_turn.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some());
        assert!(!runner.complete.load(std::sync::atomic::Ordering::Acquire));
        worker_release.wait();
        while !runner.complete.load(std::sync::atomic::Ordering::Acquire) {
            std::thread::yield_now();
        }
        pool.shutdown().expect("fixture pool closes after exact terminal owner");
    }

    #[test]
    fn quiet_pool_saturation_retains_exact_successor_for_timer_wheel_retry() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        let started = Arc::new(std::sync::Barrier::new(2));
        let release = Arc::new(std::sync::Barrier::new(2));
        let worker_started = started.clone();
        let worker_release = release.clone();
        pool.submit(
            semio_framework_async::Lane::UserVisible,
            Box::new(move || {
                worker_started.wait();
                worker_release.wait();
            }),
        );
        started.wait();
        let mut rejected = None;
        for _ in 0..semio_framework_async::WORKER_JOBS_PER_LANE {
            if let Err(error) = pool.try_submit(semio_framework_async::Lane::UserVisible, Box::new(|| {})) {
                rejected = Some(error);
                break;
            }
        }
        if let Some(error) = rejected {
            let kind = error.kind();
            let job = error.into_job();
            release.wait();
            pool.shutdown().expect("fixture pool shuts down without retained uses");
            job();
            panic!("fill exact quiet queue slot: {kind:?}");
        }
        let (_, receiver) = artifact_mailbox_pair();
        let runner = runner_with(pool, None, receiver.close_handle());
        runner.enqueue(false);
        assert!(runner.retry_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some());
        assert!(runner.retry_armed.load(std::sync::atomic::Ordering::Acquire));
        release.wait();
    }

    #[test]
    fn idle_runner_is_strongly_retained_and_quiet_late_wake_schedules_once() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (_, receiver) = artifact_mailbox_pair();
        let handle = fixture_runner_handle(pool, 41, receiver.close_handle());
        let weak = Arc::downgrade(&handle.runner);
        let runner = handle.runner.clone();
        drop(handle);
        drop(runner);
        let retained = weak.upgrade().expect("idle runner must retain itself until terminal close");
        for _ in 0..8 {
            retained.request_wake(retained.turn_generation.load(std::sync::atomic::Ordering::Acquire));
        }
        assert!(matches!(*retained.terminal_reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner), Some(ArtifactActorTerminalReason::Pool(semio_framework_async::WorkerSubmitErrorKind::Shutdown))));
        assert!(retained.terminal_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some(), "wake storm retains one exact rejected job");
        let cleanup = ArtifactActorRunnerHandle { generation: 41, runner: retained };
        while cleanup.close_step() {}
        assert!(cleanup.terminal_is_empty());
    }

    #[test]
    fn external_ticket_held_across_close_delays_completion_until_exact_return() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (_, receiver) = artifact_mailbox_pair();
        let handle = fixture_runner_handle(pool, 73, receiver.close_handle());
        let host = Arc::new(std::sync::Mutex::new(ArtifactHostState::new()));
        let ticket = handle.issue_ticket(host, None);
        handle.cancel();
        while handle.close_step() {}
        assert!(!handle.terminal_is_empty(), "external ticket is a retained close authority");
        assert!(!handle.runner.complete.load(std::sync::atomic::Ordering::Acquire));
        ticket.return_to_host();
        assert!(handle.terminal_is_empty());
        assert!(handle.runner.complete.load(std::sync::atomic::Ordering::Acquire));
    }

    #[test]
    fn external_ticket_dropped_before_close_and_generation_aba_are_exact() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (_, old_receiver) = artifact_mailbox_pair();
        let old = fixture_runner_handle(pool.clone(), 91, old_receiver.close_handle());
        let host = Arc::new(std::sync::Mutex::new(ArtifactHostState::new()));
        let old_ticket = old.issue_ticket(host.clone(), None);
        assert_eq!(old_ticket.generation(), 91);
        drop(old_ticket);
        old.cancel();
        while old.close_step() {}
        assert!(old.terminal_is_empty(), "returned-before-close ticket cannot delay retirement");

        let (_, current_receiver) = artifact_mailbox_pair();
        let current = fixture_runner_handle(pool, 92, current_receiver.close_handle());
        let current_ticket = current.issue_ticket(host, None);
        assert_eq!(current.runner.external_tickets.load(std::sync::atomic::Ordering::Acquire), 1);
        assert_eq!(old.runner.external_tickets.load(std::sync::atomic::Ordering::Acquire), 0, "old ticket return cannot decrement the reused generation");
        drop(current_ticket);
        current.cancel();
        while current.close_step() {}
        assert!(current.terminal_is_empty());
    }

    #[semio_framework_async_macros::async_test]
    async fn idle_then_late_send_upgrades_the_host_retained_runner_once() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        let host = ArtifactHost::new(pool);
        let channels = host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: "quiet".into(), schema: "fixture/v1".into(), bindings: Vec::new(), watch_external: false, actor: "fixture".into() }).await;
        let runner = channels.runner.runner.upgrade().expect("host retains the quiet runner");
        for _ in 0..10_000 {
            if !runner.scheduled.load(std::sync::atomic::Ordering::Acquire) {
                break;
            }
            std::thread::yield_now();
        }
        assert!(!runner.scheduled.load(std::sync::atomic::Ordering::Acquire), "runner reaches wake-driven idle without polling");
        channels.cmd_tx.send(ArtifactActorMsg::ExternalChanged).expect("late owner admitted");
        for _ in 0..10_000 {
            if !runner.mailbox.has_pending() {
                break;
            }
            std::thread::yield_now();
        }
        assert!(!runner.mailbox.has_pending(), "late send wakes and consumes exactly its mailbox owner");
        let generation = host.close("quiet").expect("host transfers the runner into closing ownership");
        channels.runner.return_to_host();
        assert_eq!(generation, runner.generation);
    }

    #[test]
    fn detach_while_pending_retains_future_then_cancel_closes_one_owner() {
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
        pool.shutdown().expect("fixture pool shuts down without retained uses");
        let (_, receiver) = artifact_mailbox_pair();
        let pending: ActorTurnFuture = Box::pin(async { std::future::pending::<(Box<ArtifactActor>, ArtifactDrive)>().await });
        let runner = runner_with(pool, Some(ActorTurnOwner::Future(pending)), receiver.close_handle());
        *runner.self_retained.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(runner.clone());
        runner.request_close();
        assert!(runner.close_requested.load(std::sync::atomic::Ordering::Acquire));
        assert!(runner.terminal_turn.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some(), "fatal close scheduling retains the pending future");
        let handle = ArtifactActorRunnerHandle { generation: 1, runner };
        while handle.close_step() {}
        assert!(handle.terminal_is_empty());
    }

}
