/// 🎟️ Typed operation slots: registered dispatch rebase, exact slot pre-admission, slot release by the host call and the microsecond registered factory dispatch.

    #[semio_framework_async_macros::async_test]
    async fn retained_latest_wins_registered_dispatch_rebases_worker_and_publishes_real_document() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_retained_keyed_dispatch::<KeyedTestApp, _, _>(
            keyed_test_registry,
            |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value },
            |value| TestMutation::SetCount(SetCount { value }),
            |snapshot| snapshot.count,
            None,
            mounted_policy,
            &mut identity,
        )
        .await;
    }

    #[semio_framework_async_macros::async_test]
    async fn typed_operation_ingress_pre_admits_the_exact_slot_before_it_mints_an_operation_id() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_slot_preadmission::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn every_admitted_typed_operation_slot_is_released_by_the_host_continuation_that_reports_it_runnable() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_slot_retirement_under_storm::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn a_settled_a_replaced_and_a_cancelled_typed_operation_all_release_their_exact_slot() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_slot_release_on_every_outcome::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn a_mounted_typed_operation_never_parks_a_turn_that_reports_no_runnable_work() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_never_parks_a_turn_that_reports_no_runnable_work::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn a_status_only_host_call_finishes_every_typed_operation_it_admitted() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_completes_under_a_status_only_host_call::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn an_admitting_host_call_hands_back_the_terminal_lane_it_earned() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        test_typed_operation_lands_its_edit_inside_the_admitting_call::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn microsecond_registered_factory_dispatch_preserves_exact_half_ms_fake_clock() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        fn clock() -> Option<u64> {
            Some(1_000)
        }
        test_retained_keyed_dispatch::<KeyedTestApp, _, _>(
            keyed_test_registry,
            |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value },
            |value| TestMutation::SetCount(SetCount { value }),
            |snapshot| snapshot.count,
            Some(clock),
            mounted_policy,
            &mut identity,
        )
        .await;
    }

    #[semio_framework_async_macros::async_test]
    async fn a_batching_turn_grant_drives_a_typed_operation_in_far_fewer_host_crossings_than_a_one_item_grant() {
        let single_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let batched_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 64, ..single_grant };
        let single = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: single_grant, maintenance: single_grant, close: single_grant };
        let batched = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: batched_grant, maintenance: batched_grant, close: batched_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit keyed fixture identity authority");
        let [one, many] = semio_plugin_tests_01::retained_command_test_hosts::retained_command_unit_1::test_typed_operation_batches_worker_steps_into_few_crossings::<KeyedTestApp, _, _>(
            keyed_test_registry,
            "compositeEdit",
            |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value },
            single,
            batched,
            &mut identity,
        )
        .await;
        eprintln!("[CROSSINGS] one-item grant {one}, batched grant {many}");
        assert!(many * 2 <= one, "batching must at least halve the host crossings: one-item grant {one}, batched grant {many}");
    }
    #[semio_framework_async_macros::async_test]
    async fn projection_birth_yields_without_a_grant_and_retries_on_its_original_source() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("projection-birth.json")).unwrap();
        let operation=fixture["operation"].as_u64().unwrap();
        let receipt=[fixture["receiptByte"].as_u64().unwrap() as u8;32];
        let maximum=fixture["maximumBytes"].as_u64().unwrap() as usize;
        let policy=artifact_app_laws::fixture_mounted_policy();
        let mut identity=artifact_app_laws::fixture_identity();
        let mut app=contract_app(policy,&mut identity).await;
        let mounted_policy=app.1;
        let mut scope=artifact_app_laws::OriginalFixtureScope::admit();
        let cx=scope.cx();
        let grant=cx.retained_grant();
        let denied=semio_framework_value::RetainedCloneGrant{maximum_items:fixture["deniedItems"].as_u64().unwrap() as usize,..grant};
        let instance=&mut *app;
        let yielded=cx.with_retained_loan(denied,|same|instance.ingest.begin_projection_capture(&instance.stores.store,meta().instance_id,&instance.stores.store.local_actor_id().0,operation,receipt,maximum,same)).expect("denied turn retains the original capture");
        assert!(!yielded);
        assert!(!instance.ingest.owns_projection_capture_source(cx));
        artifact_app_laws::fixture_next_host_turn(cx).expect("renew the original Source turn");
        assert!(!instance.ingest.begin_projection_capture(&instance.stores.store,meta().instance_id,&instance.stores.store.local_actor_id().0,operation,receipt,maximum,cx).expect("funded retry admits the real birth"));
        assert!(instance.ingest.owns_projection_capture_source(cx));
        let limits:serde_json::Value=serde_json::from_str(include_str!("projection-bound-limits.json")).unwrap();
        assert_eq!(maximum,limits["admittedLimit"].as_u64().unwrap() as usize);
        for changed in limits["changedLimits"].as_array().unwrap(){
            let changed=changed.as_u64().unwrap() as usize;
            assert!(instance.ingest.begin_projection_capture(&instance.stores.store,meta().instance_id,&instance.stores.store.local_actor_id().0,operation,receipt,changed,cx).is_err());
            assert!(instance.ingest.owns_projection_capture_source(cx));
        }
        artifact_app_laws::fixture_next_host_turn(cx).expect("renew the birth admission turn");
        assert!(!instance.ingest.begin_projection_capture(&instance.stores.store,meta().instance_id,&instance.stores.store.local_actor_id().0,operation,receipt,maximum,cx).expect("the retained identity admits its birth"));
        artifact_app_laws::fixture_next_host_turn(cx).expect("renew the original cancellation turn");
        assert!(instance.ingest.projection_capture_cancel_allowed(operation,cx));
        assert!(instance.ingest.projection_capture_begin_cancel(operation,cx).expect("cancel the exact original capture"));
        for _ in 0..fixture["maximumCloseTurns"].as_u64().unwrap(){
            if instance.ingest.projection_capture_terminal_is_empty(){break}
            artifact_app_laws::fixture_next_host_turn(cx).expect("renew the paid close turn");
            cx.with_original_retirement(|same|Ok(instance.ingest.projection_capture_close_step(same))).expect("retain the original close turn").expect("return the original birth");
        }
        assert!(instance.ingest.projection_capture_terminal_is_empty());
        drain_and_close_fixture(instance,mounted_policy,cx);
        drop(scope);
    }

    #[semio_framework_async_macros::async_test]
    async fn pending_foreign_original_refusal_keeps_exact_owner_before_publication() {
        let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let started = std::time::Instant::now();
        let mut progress = |p: semio_framework_value::native_encoding::NativeEncodeProgress| p.owned_bytes <= 1_048_576 && started.elapsed() < std::time::Duration::from_secs(60);
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
        semio_plugin_tests_01::retained_command_test_hosts::retained_command_unit_1::test_pending_foreign_context_custody::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, policy, &mut identity).await;
    }

    #[semio_framework_async_macros::async_test]
    async fn a_refused_admission_keeps_its_own_fault_and_a_cancelled_one_stays_cancelled() {
        let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let started = std::time::Instant::now();
        let mut progress = |p: semio_framework_value::native_encoding::NativeEncodeProgress| p.owned_bytes <= 1_048_576 && started.elapsed() < std::time::Duration::from_secs(60);
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
        semio_plugin_tests_01::retained_command_test_hosts::retained_command_unit_1::test_refused_admission_keeps_its_own_fault::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, policy, &mut identity).await;
    }
