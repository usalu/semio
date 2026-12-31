/// 🔒️ Close registry and queue shutdown: the modulo collision and contention of the fixed close registry and the shutdown release of handles, pages, create fields, surfaces and events.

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
        .try_push(KernelRequest::CreateApp { owner: create_owner("plugin", "app"), purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, component_sha256: None, generation: None }, Arc::new(ResponseSlot::default()), None)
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
    let create = KernelRequest::CreateApp { owner: owner(), purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, component_sha256: None, generation: None };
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
