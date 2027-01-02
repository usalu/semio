/// 🔒️ Close registry and queue shutdown: the modulo collision and contention of the fixed close registry and the shutdown release of handles, pages, create fields, surfaces and events.

#[test]
fn admitted_close_progresses_while_worker_maintenance_queues_are_contended() {
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let mut owner = close_submission(&registry, 27, 31);
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    Arc::get_mut(&mut owner).unwrap().pool = pool.clone();
    let guards: Vec<_> = pool.inner.workers.iter().map(|worker| worker.queues[semio_framework_async::Lane::Maintenance.index()].lock().unwrap()).collect();
    let handle = KernelCloseHandle { owner: owner.clone() };
    assert_eq!(handle.poll(), KernelCloseStatus::Pending);
    drop(handle);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut admitted = false;
    while std::time::Instant::now() < deadline {
        if owner.queue.try_next().is_some() {
            admitted = true;
            break;
        }
        std::thread::yield_now();
    }
    drop(guards);
    owner.finish(KernelCloseStatus::Fault);
    assert!(pool.shutdown().is_ok());
    assert!(admitted);
}

#[test]
fn full_kernel_request_queue_shutdown_wakes_waiting_producer() {
    struct Counter(std::sync::atomic::AtomicUsize);
    impl std::task::Wake for Counter {
        fn wake(self: Arc<Self>) { self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
    }
    let queue = KernelRequestQueue::default();
    for index in 0..KERNEL_REQUEST_QUEUE_CAPACITY {
        assert!(queue.try_push(destroy_request(index as u32), Arc::new(ResponseSlot::default()), None).is_ok());
    }
    let counter = Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let waker = std::task::Waker::from(counter.clone());
    assert!(queue.try_push(destroy_request(100), Arc::new(ResponseSlot::default()), Some(&waker)).is_err());
    assert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(queue.begin_shutdown());
    assert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn admitted_close_faults_when_full_request_queue_shuts_down() {
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let mut owner = close_submission(&registry, 28, 32);
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    Arc::get_mut(&mut owner).unwrap().pool = pool.clone();
    for index in 0..KERNEL_REQUEST_QUEUE_CAPACITY {
        assert!(owner.queue.try_push(destroy_request(index as u32), Arc::new(ResponseSlot::default()), None).is_ok());
    }
    let handle = KernelCloseHandle { owner: owner.clone() };
    assert_eq!(handle.poll(), KernelCloseStatus::Pending);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while owner.phase.load(std::sync::atomic::Ordering::Acquire) != KERNEL_CLOSE_READY && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    let ready = owner.phase.load(std::sync::atomic::Ordering::Acquire) == KERNEL_CLOSE_READY;
    assert!(owner.queue.begin_shutdown());
    while owner.terminal_status().is_none() && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    let status = owner.terminal_status();
    if status.is_none() { owner.finish(KernelCloseStatus::Fault); }
    assert!(pool.shutdown().is_ok());
    assert!(ready);
    assert_eq!(status, Some(KernelCloseStatus::Fault));
}

#[test]
fn kernel_close_completion_notifies_the_latest_waiter_and_late_poll_observes_terminal() {
    struct Counter(std::sync::atomic::AtomicUsize);
    impl std::task::Wake for Counter {
        fn wake(self: Arc<Self>) { self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
    }
    let owner = match destroy_request(19) { KernelRequest::DestroyApp { owner } => owner, _ => unreachable!() };
    let handle = KernelCloseHandle { owner: owner.clone() };
    let first = Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let latest = Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let first_waker = std::task::Waker::from(first.clone());
    let latest_waker = std::task::Waker::from(latest.clone());
    assert_eq!(handle.poll_with_waker(&first_waker), KernelCloseStatus::Pending);
    assert_eq!(handle.poll_with_waker(&latest_waker), KernelCloseStatus::Pending);
    owner.finish(KernelCloseStatus::Complete);
    assert_eq!(first.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(latest.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(handle.poll_with_waker(&first_waker), KernelCloseStatus::Complete);
    owner.finish(KernelCloseStatus::Fault);
    assert_eq!(latest.0.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn admitted_kernel_close_defers_completion_wake_and_releases_pool_use() {
    struct Notify(std::sync::mpsc::Sender<()>);
    impl std::task::Wake for Notify {
        fn wake(self: Arc<Self>) { self.0.send(()).unwrap(); }
    }
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let mut owner = close_submission(&registry, 29, 33);
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    Arc::get_mut(&mut owner).unwrap().pool = pool.clone();
    let handle = KernelCloseHandle { owner: owner.clone() };
    let (sender, receiver) = std::sync::mpsc::channel();
    let waker = std::task::Waker::from(Arc::new(Notify(sender)));
    assert_eq!(handle.poll_with_waker(&waker), KernelCloseStatus::Pending);
    owner.finish(KernelCloseStatus::Complete);
    assert!(receiver.recv_timeout(std::time::Duration::from_secs(5)).is_ok());
    assert_eq!(handle.poll_with_waker(&waker), KernelCloseStatus::Complete);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while matches!(pool.shutdown(), Err(semio_framework_async::WorkerPoolShutdownError::Busy { .. })) {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
}

#[test]
fn kernel_close_completion_racing_registration_is_observed_or_woken() {
    struct Counter(std::sync::atomic::AtomicUsize);
    impl std::task::Wake for Counter {
        fn wake(self: Arc<Self>) { self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
    }
    for _ in 0..128 {
        let owner = match destroy_request(20) { KernelRequest::DestroyApp { owner } => owner, _ => unreachable!() };
        let handle = KernelCloseHandle { owner: owner.clone() };
        let counter = Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
        let waker = std::task::Waker::from(counter.clone());
        let gate = std::sync::Barrier::new(2);
        let status = std::thread::scope(|scope| {
            scope.spawn(|| { gate.wait(); owner.finish(KernelCloseStatus::Complete); });
            gate.wait();
            handle.poll_with_waker(&waker)
        });
        assert!(status == KernelCloseStatus::Complete || status == KernelCloseStatus::Pending && counter.0.load(std::sync::atomic::Ordering::SeqCst) == 1);
    }
}

#[test]
fn fixed_kernel_close_registry_returns_the_exact_modulo_collision_and_reuses_only_after_terminal_generation() {
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let first = close_submission(&registry, 3, 11);
    assert!(first.try_admit());
    assert!(registry.contains(3, 11));
    let collision = close_submission(&registry, 3 + KERNEL_CLOSE_SUBMISSION_CAPACITY as u32, 12);
    assert!(!collision.try_admit());
    assert_eq!(collision.instance, 3 + KERNEL_CLOSE_SUBMISSION_CAPACITY as u32);
    assert_eq!(collision.generation, 12);
    assert!(registry.contains(3, 11));
    first.finish(KernelCloseStatus::Complete);
    assert!(!registry.contains(3, 11));
    assert!(collision.try_admit());
    assert!(registry.contains(3 + KERNEL_CLOSE_SUBMISSION_CAPACITY as u32, 12));
}

#[test]
fn fixed_kernel_close_registry_contention_returns_unadmitted_owner_for_exact_retry() {
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let owner = close_submission(&registry, 8, 21);
    let guard = registry.slots.lock().unwrap();
    assert!(!owner.try_admit());
    assert_eq!(owner.phase.load(std::sync::atomic::Ordering::Acquire), KERNEL_CLOSE_UNADMITTED);
    assert_eq!(owner.instance, 8);
    assert_eq!(owner.generation, 21);
    drop(guard);
    assert!(owner.try_admit());
    assert!(registry.contains(8, 21));
}

#[test]
fn fixed_kernel_request_shutdown_faults_the_retained_close_handle_before_terminal_removal() {
    let queue = KernelRequestQueue::default();
    let owner = match destroy_request(19) {
        KernelRequest::DestroyApp { owner } => owner,
        _ => unreachable!(),
    };
    queue.try_push(KernelRequest::DestroyApp { owner: owner.clone() }, Arc::new(ResponseSlot::default()), None).unwrap_or_else(|_| panic!("fixture request queue admission"));
    assert!(queue.begin_shutdown());
    assert_eq!(queue.shutdown_step(0), (true, 1, 0));
    assert_eq!(owner.terminal_status(), Some(KernelCloseStatus::Fault));
}

#[test]
fn fixed_kernel_request_queue_shutdown_releases_one_real_page_per_grant() {
    let queue = KernelRequestQueue::default();
    queue.try_push(command_request(3, 12, 2), Arc::new(ResponseSlot::default()), None).unwrap_or_else(|_| panic!("fixture request queue admission"));
    assert!(queue.begin_shutdown());
    assert_eq!(queue.shutdown_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES - 1), (false, 0, 0));
    assert_eq!(queue.shutdown_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES), (false, 1, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES));
    assert_eq!(queue.shutdown_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES - 1), (false, 0, 0));
    assert_eq!(queue.shutdown_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES), (true, 1, 4));
}

/// 🎟️ Opens one real CreateApp request owner through the actual scheduler-paid source open.
fn create_owner(plugin: &str, app: &str) -> CreateAppRequestOwner {
    match semio_framework_async::block_on(open_create_app_source(CreateAppBorrowed { path: std::path::Path::new("path"), plugin, app, schema: "schema" })) {
        Ok(owner) => owner,
        Err(_) => panic!("fixture create owner admission"),
    }
}

/// ⏳️ Drives the queue's shutdown until its single request owner has closed on the scheduler, answering the terminal step.
fn settle_shutdown(queue: &KernelRequestQueue) -> (bool, usize, usize) {
    for _ in 0..10_000 {
        let step = queue.shutdown_step(0);
        if step.0 {
            return step;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("the create owner never closed on the scheduler");
}

#[test]
fn fixed_kernel_request_queue_shutdown_releases_create_fields_one_owner_per_grant() {
    let queue = KernelRequestQueue::default();
    queue
        .try_push(KernelRequest::CreateApp { owner: create_owner("plugin", "app"), purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, component_sha256: None, generation: None, close_preparation: None }, Arc::new(ResponseSlot::default()), None)
        .unwrap_or_else(|_| panic!("fixture request queue admission"));
    assert!(queue.begin_shutdown());
    assert_eq!(settle_shutdown(&queue), (true, 1, 0));
}

#[test]
fn fixed_kernel_request_queue_shutdown_releases_surface_and_rejected_events_in_fifo_units() {
    let queue = KernelRequestQueue::default();
    queue
        .try_push(
            KernelRequest::Exchange {
                instance: 1,
                event: QueuedKernelEvent::surface_only("surface".to_string()),
            },
            Arc::new(ResponseSlot::default()),
            None,
        )
        .unwrap_or_else(|_| panic!("fixture request queue admission"));
    queue
        .try_push(KernelRequest::CloseRejectedEvents { owner: RejectedKernelEvents { events: std::collections::VecDeque::from([Event::Wake, Event::Wake]) } }, Arc::new(ResponseSlot::default()), None)
        .unwrap_or_else(|_| panic!("fixture request queue admission"));
    assert!(queue.begin_shutdown());
    assert_eq!(queue.shutdown_step(6), (false, 0, 0));
    assert_eq!(queue.shutdown_step(7), (false, 1, 7));
    assert_eq!(queue.shutdown_step(0), (false, 1, 0));
    assert_eq!(queue.shutdown_step(0), (true, 1, 0));
}

/// 🧩️ LAW (live extension activation, wire schema): `KernelRequest::ActivateExtension` carries the one `ExtensionActivation` schema (parent instance, parent plugin, the registry's own `ExtensionRecord`), is served between slices of its busy PARENT's turn like a new app (it never addresses an instance mid-turn), carries no command credit, and a queue shutdown drains its compile owner exactly as it drains a `CreateApp` of the same fields.
#[test]
fn a_live_extension_activation_is_interleavable_creditless_and_shut_down_like_its_create_owner() {
    use semio_renderer_wgpu_kernel_protocol::{kernel_request_interleavable, ExtensionActivation, ExtensionRecord};
    let owner = || create_owner("ext", "app");
    let activation = ExtensionActivation { parent_instance: 7, parent_plugin: "host".to_string(), extension: ExtensionRecord::installed("ext", &["flow.operator".to_string()]) };
    assert_eq!((activation.extension.extension_id.as_str(), activation.extension.package.0.as_str()), ("ext", "ext"));
    assert_eq!(activation.extension.capability_requests.iter().map(|grant| (grant.capability.as_str(), grant.scope.is_none())).collect::<Vec<_>>(), [("flow.operator", true)], "a manifest's capability names are unscoped REQUESTS");

    let request = KernelRequest::ActivateExtension { owner: owner(), activation: activation.clone(), component_sha256: None, generation: None };
    assert!(kernel_request_interleavable(&request, 7), "served while the parent's own turn is mid-flight");
    assert_eq!(request.command_credits(), (0, 0));

    let drain = |request: KernelRequest| {
        let queue = KernelRequestQueue::default();
        queue.try_push(request, Arc::new(ResponseSlot::default()), None).unwrap_or_else(|_| panic!("fixture request queue admission"));
        assert!(queue.begin_shutdown());
        settle_shutdown(&queue)
    };
    let create = KernelRequest::CreateApp { owner: owner(), purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, component_sha256: None, generation: None, close_preparation: None };
    assert_eq!(drain(request), drain(create), "the extension request's owner closes like a create owner");
}

/// 🧩️ A cancelled queued preflight releases the same bounded source owner as a create request.
#[test]
fn preflight_queue_shutdown_closes_its_source_owner() {
    let queue = KernelRequestQueue::default();
    queue.try_push(KernelRequest::PreflightComponent { owner: create_owner("plugin", ""), component_sha256: [0; 32], expected_bytes: None, generation: None }, Arc::new(ResponseSlot::default()), None).unwrap_or_else(|_| panic!("preflight queue admission"));
    assert!(queue.begin_shutdown());
    assert_eq!(settle_shutdown(&queue), (true, 1, 0));
}

/// 🧪️ A matching digest does not admit malformed component bytes.
#[test]
fn preflight_rejects_digest_matching_malformed_component() {
    let path = std::env::temp_dir().join(format!("semio-preflight-invalid-{}", std::process::id()));
    let bytes = b"not a component";
    std::fs::write(&path, bytes).expect("write candidate");
    let digest = semio_framework_hash::Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let result = semio_framework_async::block_on(KernelClient::get().preflight_component(&path, "preflight-test", &digest, None, None));
    std::fs::remove_file(path).expect("remove candidate");
    assert!(result.is_err());
}

#[test]
fn prepared_close_reserves_before_scheduling_and_drop_starts_the_exact_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("prepared-close.fixture.json")).unwrap();
    let instance = fixture["instance"].as_u64().unwrap() as u32;
    let generation = fixture["generation"].as_u64().unwrap();
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let mut owner = close_submission(&registry, instance, generation);
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    Arc::get_mut(&mut owner).unwrap().pool = pool.clone();
    let prepared = semio_renderer_wgpu_kernel_protocol::KernelPreparedClose::try_prepare(KernelCloseHandle { owner: owner.clone() }).unwrap_or_else(|_| panic!("close reservation"));
    assert!(registry.contains(instance, generation));
    assert_eq!(fixture["registryCapacity"].as_u64().unwrap() as usize, KERNEL_CLOSE_SUBMISSION_CAPACITY);
    let conflict = fixture["conflictingInstance"].as_u64().unwrap() as u32;
    let conflict_generation = fixture["conflictingGeneration"].as_u64().unwrap();
    let mut other = close_submission(&registry, conflict, conflict_generation);
    Arc::get_mut(&mut other).unwrap().pool = pool.clone();
    let denied = semio_renderer_wgpu_kernel_protocol::KernelPreparedClose::try_prepare(KernelCloseHandle { owner: other.clone() });
    assert!(denied.is_err());
    assert_eq!(other.phase.load(std::sync::atomic::Ordering::Acquire), KERNEL_CLOSE_UNADMITTED);
    drop(denied);
    assert!(!registry.contains(conflict, conflict_generation));
    assert_eq!(owner.phase.load(std::sync::atomic::Ordering::Acquire), KERNEL_CLOSE_READY);
    assert!(owner.queue.try_next().is_none());
    drop(prepared);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let request = loop {
        if let Some(request) = owner.queue.try_next() { break request; }
        assert!(std::time::Instant::now() < deadline, "prepared close was not scheduled");
        std::thread::yield_now();
    };
    assert!(matches!(request, (KernelRequest::DestroyApp { owner: close }, _) if Arc::ptr_eq(&close, &owner)));
    owner.finish(KernelCloseStatus::Complete);
    assert!(!registry.contains(instance, generation));
    while owner.reservation.lock().unwrap().is_some() {
        assert!(std::time::Instant::now() < deadline, "close wake reservation was not released");
        std::thread::yield_now();
    }
    assert!(pool.shutdown().is_ok());
}

#[test]
fn abandoned_temporary_create_reply_starts_its_reserved_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("prepared-close.fixture.json")).unwrap();
    let instance = fixture["instance"].as_u64().unwrap() as u32;
    let generation = fixture["generation"].as_u64().unwrap();
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let queue = Arc::new(KernelRequestQueue::default());
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    let preparation = semio_renderer_wgpu_kernel_protocol::KernelClosePreparation::reserve(queue.clone(), pool.clone(), registry.clone(), generation).unwrap();
    assert!(!registry.contains(instance, generation));
    let close = preparation.bind(instance).unwrap_or_else(|_| panic!("temporary close slot"));
    assert!(registry.contains(instance, generation));
    let conflicting = fixture["conflictingInstance"].as_u64().unwrap() as u32;
    let next_generation = fixture["conflictingGeneration"].as_u64().unwrap();
    let rejected = semio_renderer_wgpu_kernel_protocol::KernelClosePreparation::reserve(queue.clone(), pool.clone(), registry.clone(), next_generation).unwrap();
    assert!(rejected.bind(conflicting).is_err());
    assert!(!registry.contains(conflicting, next_generation));
    let slot = Arc::new(ResponseSlot::default());
    slot.state.lock().unwrap().prepared_close = Some(close);
    slot.deliver(KernelOutcome::Created(Ok(instance)));
    drop(slot);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let (request, _) = loop {
        if let Some(request) = queue.try_next() { break request; }
        assert!(std::time::Instant::now() < deadline, "abandoned create did not close");
        std::thread::yield_now();
    };
    let KernelRequest::DestroyApp { owner } = request else { panic!("expected temporary actor close") };
    assert_eq!(owner.instance, instance);
    owner.finish(KernelCloseStatus::Complete);
    while owner.reservation.lock().unwrap().is_some() {
        assert!(std::time::Instant::now() < deadline, "temporary close wake was not released");
        std::thread::yield_now();
    }
    assert!(!registry.contains(instance, generation));
    assert!(pool.shutdown().is_ok());
}

#[test]
fn canceled_unbound_temporary_creation_releases_its_wake() {
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let queue = Arc::new(KernelRequestQueue::default());
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    let preparation = semio_renderer_wgpu_kernel_protocol::KernelClosePreparation::reserve(queue.clone(), pool.clone(), registry, 11).unwrap();
    drop(preparation);
    assert!(queue.try_next().is_none());
    assert!(pool.shutdown().is_ok());
}

#[test]
fn prepared_close_disarm_retains_authority_on_contention_and_releases_without_closing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("prepared-close.fixture.json")).unwrap();
    let instance = fixture["instance"].as_u64().unwrap() as u32;
    let generation = fixture["generation"].as_u64().unwrap();
    let registry = Arc::new(KernelCloseSubmissionRegistry::new());
    let queue = Arc::new(KernelRequestQueue::default());
    let pool = semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1));
    let preparation = semio_renderer_wgpu_kernel_protocol::KernelClosePreparation::reserve(queue.clone(), pool.clone(), registry.clone(), generation).unwrap();
    let close = preparation.bind(instance).unwrap_or_else(|_| panic!("temporary close slot"));
    let held = registry.slots.lock().unwrap();
    let close = match close.disarm() { Err(close) => close, Ok(()) => panic!("contended registry must retain close authority") };
    drop(held);
    assert!(registry.contains(instance, generation));
    assert!(close.disarm().is_ok());
    assert!(!registry.contains(instance, generation));
    assert!(queue.try_next().is_none());
    assert!(pool.shutdown().is_ok());
}
