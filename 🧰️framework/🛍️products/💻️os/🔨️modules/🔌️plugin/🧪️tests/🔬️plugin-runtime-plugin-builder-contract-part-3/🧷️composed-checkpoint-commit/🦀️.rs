/// 🧷️ Composed checkpoint commit: the reserved spawn job, one ready unit per turn, cancellation between units, child pins and child content publication.

    /// 🧪️ Runs the reserved spawn-job the host would for `admitted` and answers the bytes its
    /// `JobCompleted` carries.
    async fn finish_reserved_spawn_job(admitted: &semio_framework::InvocationResult) -> (u64, Result<Vec<u8>, Fault>) {
        let (job, input) = admitted
            .requested_effects
            .iter()
            .find_map(|effect| match effect {
                Effect::SpawnJob { job, kind, input, .. } if kind == semio_framework::kernel::FRAMEWORK_RESERVED_JOB_KIND => Some((*job, input.clone())),
                _ => None,
            })
            .expect("a reserved route admits its spawn-job");
        let mut scope = semio_plugin_testing_laws::artifact_app_laws::OriginalFixtureScope::admit();
        let output = Ok(semio_plugin_reactor_jobs::reserved::drive_framework_reserved_registry_job(job, input, scope.cx(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn).expect("reserved registry job output").0);
        drop(scope);
        (job, output)
    }

    /// 🧪️ Polls one publication as one host turn of the persistent publication caller, the way the host births one turn per native event.
    fn continuation_unit_is_ready_on_first_poll(app:&mut VcsArtifactApp<TestApp,TestMembers>,host:&mut semio_plugin_testing_caller::OriginalFixtureCaller){
        let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
        host.host_turn(|original|{
            let mut task=std::task::Context::from_waker(std::task::Waker::noop());
            let mut unit=std::pin::pin!(PluginApp::advance_typed_operation_publication(app,&mut identity,original));
            match std::future::Future::poll(unit.as_mut(),&mut task){std::task::Poll::Ready(result)=>result.map_err(Into::into),std::task::Poll::Pending=>panic!("a reserved commit unit suspended inside its original turn")}
        }).expect("original continuation unit");
    }

    /// ⚖️ A composed `commitCheckpoint` is a job driven across turns: the host's `JobCompleted` only
    /// queues the commit, every continuation unit completes on its first poll, the commit takes one
    /// unit per composed child plus the parent's own, reports that progress while it runs, and
    /// publishes its result — pins included — only after the last unit.
    #[semio_framework_async_macros::async_test]
    async fn a_composed_checkpoint_commit_is_driven_one_ready_unit_per_turn_with_progress() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let mut publication_host=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original publication host caller admission");
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        for child in ["child-1", "child-2"] {
            register_test_child(&mut app, child).await;
            app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: child.into(), child_value: 7 }, &meta(), &mut identity,cx).await.expect("composite edit");
        }
        let admitted = artifact_app_laws::dispatch_fixture_action(&mut *app, "commitCheckpoint", Some(dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await.expect("admit checkpoint");
        let (job, output) = finish_reserved_spawn_job(&admitted).await;
        assert!(PluginApp::admit_reserved_spawned_job(&mut *app, job, output).expect("JobCompleted queues the commit"));
        assert!(PluginApp::has_runnable_typed_operations(&*app), "a queued commit keeps the actor's turn armed");
        let mut progress = Vec::new();
        let mut units = 0;
        let outcome = loop {
            continuation_unit_is_ready_on_first_poll(&mut app,&mut publication_host);
            units += 1;
            if let Some(outcome) = PluginApp::take_reserved_commit_outcome(&mut *app) {
                break outcome;
            }
            progress.push(PluginApp::reserved_commit_progress(&*app).expect("a running commit reports progress"));
            assert!(units < 2048, "the checkpoint commit never finished");
        };
        let result = outcome.expect("checkpoint commit");
        assert!(units > 3, "two composed children, the parent commit and its original repin are more than three units");
        assert_eq!(progress.iter().take(2).map(|step| (step.applied, step.total)).collect::<Vec<_>>(), vec![(1, 3), (2, 3)]);
        assert!(progress.iter().all(|step| step.operation == job && step.applied < step.total), "a running commit never reports itself complete");
        assert!(progress.windows(2).all(|pair| pair[0].applied <= pair[1].applied && pair[0].total <= pair[1].total), "progress only advances");
        assert!(result.events.iter().any(|event| event.kind == "history-changed"));
        assert!(PluginApp::reserved_commit_progress(&*app).is_none());
        let checkpoint = app.stores.test_store().await.current_checkpoint_id().map(str::to_string).expect("parent checkpoint exists");
        let pins = app.stores.test_store().await.envelope().vcs.checkpoints.iter().find(|entry| entry.id == checkpoint).map(|entry| entry.composition_pins.clone()).expect("checkpoint found");
        assert_eq!(pins.iter().map(|pin| pin.child_ref.artifact_id.as_str()).collect::<Vec<_>>(), ["child-1", "child-2"]);
        publication_host.retire_host().expect("original publication host paid terminal retirement");


        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");
    
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// ⚖️ Cancelling the operation between units stops a composed checkpoint before the parent
    /// commits: the outcome is `interactive-job.cancelled`, no parent checkpoint exists, and the app
    /// still closes to terminal emptiness.
    #[semio_framework_async_macros::async_test]
    async fn a_composed_checkpoint_commit_cancels_between_units() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let mut publication_host=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original publication host caller admission");
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        for child in ["child-1", "child-2"] {
            register_test_child(&mut app, child).await;
            app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: child.into(), child_value: 7 }, &meta(), &mut identity,cx).await.expect("composite edit");
        }
        let admitted = artifact_app_laws::dispatch_fixture_action(&mut *app, "commitCheckpoint", Some(dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await.expect("admit checkpoint");
        let (job, output) = finish_reserved_spawn_job(&admitted).await;
        assert!(PluginApp::admit_reserved_spawned_job(&mut *app, job, output).expect("JobCompleted queues the commit"));
        continuation_unit_is_ready_on_first_poll(&mut app,&mut publication_host);
        assert_eq!(PluginApp::reserved_commit_progress(&*app).map(|step| step.applied), Some(1));
        assert!(app.tool_cancellation_handle().cancel_document(semio_plugin_operation::ArtifactDocumentAuthority(meta().instance_id)).expect("cancel the document's operations"));
        let mut answer = None;
        for _ in 0..256 {
            continuation_unit_is_ready_on_first_poll(&mut app,&mut publication_host);
            answer = PluginApp::take_reserved_commit_outcome(&mut *app);
            if answer.is_some() { break; }
        }
        let fault = answer.expect("a cancelled commit answers once its owners retire").expect_err("cancelled");
        assert_eq!(fault.code.0, "interactive-job.cancelled");
        assert!(app.stores.test_store().await.current_checkpoint_id().is_none(), "a cancelled checkpoint never commits the parent");
        assert!(!PluginApp::has_runnable_typed_operations(&*app));
        publication_host.retire_host().expect("original publication host paid terminal retirement");


        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");
    
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 🌱️ A child without any history is pinned at its baseline, so a checkout undoes what was first changed in it later.
    #[semio_framework_async_macros::async_test]
    async fn a_checkout_takes_back_a_child_that_was_untouched_at_the_checkpoint() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        register_test_child(&mut app, "child-1").await;
        let untouched = reads_child_count(&app).await;
        app.dispatch_typed(TestCommand::Increment, &meta(), &mut identity,cx).await.expect("an edit of the parent alone");
        app.dispatch_action("commitCheckpoint", Some(&dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity,cx).await.expect("checkpoint");
        let checkpoint = app.stores.test_store().await.current_checkpoint_id().map(str::to_string).expect("parent checkpoint exists");
        app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: 42 }, &meta(), &mut identity,cx).await.expect("the first edit of the child");
        assert_eq!(reads_child_count(&app).await, 42);
        app.dispatch_action("checkoutCheckpoint", Some(&dv(serde_json::json!({ "checkpointId": checkpoint }))), &meta(), &mut identity,cx).await.expect("checkout");
        assert_eq!(reads_child_count(&app).await, untouched, "a child that was untouched at the checkpoint goes back to its untouched state");

        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 📌️ Checkpoint the parent: the cascade must commit the dirty child first, then pin the
    /// child checkpoint that commit produced.
    ///
    /// ⏭️ Move both forward, past the pin.
    ///
    /// ⏮️ Checking the parent out to the pinned checkpoint must drag the child back with it —
    /// otherwise a restored composition silently mixes an old parent with a new child.
    #[semio_framework_async_macros::async_test]
    async fn a_checkpoint_pins_its_children_and_a_checkout_cascades_back_to_them() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        register_test_child(&mut app, "child-1").await;
        app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: 7 }, &meta(), &mut identity,cx).await.expect("first composite edit");

        app.dispatch_action("commitCheckpoint", Some(&dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity,cx).await.expect("checkpoint");
        let pinned_checkpoint = app.stores.test_store().await.current_checkpoint_id().map(str::to_string).expect("parent checkpoint exists");
        let pins = app.stores.test_store().await.envelope().vcs.checkpoints.iter().find(|checkpoint| checkpoint.id == pinned_checkpoint).map(|checkpoint| checkpoint.composition_pins.clone()).expect("checkpoint found");
        assert_eq!(pins.len(), 1, "a composing document's checkpoint must pin its children");
        assert_eq!(pins[0].child_ref.artifact_id, "child-1");

        app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: 42 }, &meta(), &mut identity,cx).await.expect("second composite edit");
        let live = reads_child_count(&app);
        assert_eq!(live.await, 42);

        app.dispatch_action("checkoutCheckpoint", Some(&dv(serde_json::json!({ "checkpointId": pinned_checkpoint }))), &meta(), &mut identity,cx).await.expect("checkout");
        assert_eq!(reads_child_count(&app).await, 7, "checkout did not cascade to the pinned child");

        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 🧾️ The command capture this law holds IS the alias that blocks the retiring root's close —
    /// a real captured root is released when its operation retires, and every assertion above has
    /// already run against it.
    #[semio_framework_async_macros::async_test]
    async fn child_content_publication_path_copies_fixed_pages_and_command_capture_retains_one_root() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        register_test_child(&mut app, "child-a").await;
        let admitted = ChildContentView::clone(&app.child_composition.child_content_root);
        let admitted_root = admitted.root.as_ref().expect("published root").clone();
        assert!(std::sync::Arc::ptr_eq(&admitted_root, app.child_composition.child_content_root.root.as_ref().expect("live root")), "command capture retains exactly one immutable root Arc");

        register_test_child(&mut app, "child-b").await;
        let current_root = app.child_composition.child_content_root.root.as_ref().expect("advanced root");
        assert!(!std::sync::Arc::ptr_eq(&admitted_root, current_root), "a child lifecycle event publishes a new root");
        assert!(admitted.typed_read::<TestSnapshot>("slot", "child-a").is_ok(), "the admitted root remains exact after later publication");
        assert!(admitted.typed_read::<TestSnapshot>("slot", "child-b").is_err(), "the admitted root never observes a later child");
        assert!(ChildContentView::clone(&app.child_composition.child_content_root).typed_read::<TestSnapshot>("slot", "child-b").is_ok());
        assert!(!app.child_composition.child_content_retirements.is_empty(), "the replaced nonempty root remains under explicit retirement authority");
        drop(admitted);
        drop(admitted_root);
        drain_and_close_composed_fixture(&mut app, mounted_policy,cx);

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 🧾️ A checkpoint's completion remains owned until its metadata and lease retire and its outbox can accept the witness.
    #[semio_framework_async_macros::async_test]
    async fn checkpoint_completion_waits_for_retirement_and_outbox_capacity() {
        let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller");
        let mut context = caller.context();
        let cx = &mut context;
        let result = async {
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
            let policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant };
            let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
            let mut app = contract_composed_app(policy, &mut identity).await;
            register_test_child(&mut app, "child-1").await;
            app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: 7 }, &meta(), &mut identity, cx).await.expect("edit");
            let admitted = artifact_app_laws::dispatch_fixture_action(&mut *app, "commitCheckpoint", Some(dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await.expect("checkpoint admission");
            let (job, output) = finish_reserved_spawn_job(&admitted).await;
            assert!(PluginApp::admit_reserved_spawned_job(&mut *app, job, output).expect("queue checkpoint"));
            let capacity = app.tools.typed_completion_outbox.capacity;
            app.tools.typed_completion_outbox.capacity = app.tools.typed_completion_outbox.len();
            for _ in 0..1024 {
                if app.pending.reserved_commits.front().is_some_and(|commit| commit.sealed.is_some()) { break; }
                artifact_app_laws::fixture_next_host_turn(cx).expect("next host turn");
                app.command_ctx().step_framework_reserved_commit(cx).await.expect("checkpoint unit");
            }
            assert!(app.pending.reserved_commits.front().is_some_and(|commit| commit.sealed.is_some()), "semantic checkpoint must seal");
            assert!(!app.tools.typed_completion_outbox.items.iter().any(|entry| entry.operation == job), "completion cannot precede original retirement");
            for _ in 0..1024 {
                if app.pending.reserved_commits.front().is_some_and(|commit| commit.meta.terminal_is_empty() && commit.permit.lease.is_retired()) { break; }
                artifact_app_laws::fixture_next_host_turn(cx).expect("next host turn");
                app.command_ctx().step_framework_reserved_commit(cx).await.expect("retire checkpoint owners");
            }
            assert!(app.pending.reserved_commits.front().is_some_and(|commit| commit.meta.terminal_is_empty() && commit.permit.lease.is_retired()), "original owners retire even when the completion outbox is full");
            artifact_app_laws::fixture_next_host_turn(cx).expect("next host turn");
            app.command_ctx().step_framework_reserved_commit(cx).await.expect("backpressured completion");
            assert!(app.pending.reserved_commit_outcome.is_none(), "the sealed outcome remains owned while the witness is backpressured");
            assert!(!app.tools.typed_completion_outbox.items.iter().any(|entry| entry.operation == job));
            app.tools.typed_completion_outbox.capacity = capacity;
            artifact_app_laws::fixture_next_host_turn(cx).expect("next host turn");
            app.command_ctx().step_framework_reserved_commit(cx).await.expect("publish checkpoint completion");
            assert_eq!(app.tools.typed_completion_outbox.items.iter().filter(|entry| entry.operation == job).count(), 1);
            assert!(PluginApp::take_reserved_commit_outcome(&mut *app).expect("checkpoint outcome").is_ok());
            artifact_app_laws::close_registered_fixture_app(&mut app.0, app.1, cx).expect("terminal close");
        }.await;
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("caller retirement");
        result
    }

    /// 📇️ The whole load path: saved bytes opened in the reactor. A pair closed by its history head opens into the same
    /// document, history and revision as one that replays (both into one host document, whose id the revision covers), and in nearly as few units for a long history as for a short one.
    #[semio_framework_async_macros::async_test]
    async fn a_saved_pair_loads_by_its_head_as_it_loads_by_replay() {
        let law: Value = serde_json::from_str(include_str!("🔣️.json")).expect("head load law");
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;
        let result = async {
        let mounted_policy = artifact_app_laws::fixture_mounted_policy();
        let mut by_head = Vec::new();
        for count in law["headLoad"]["edits"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()) {
            let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
            let mut source = contract_composed_app(mounted_policy, &mut identity).await;
            for _ in 0..count {
                source.dispatch_typed(TestCommand::Increment, &meta(), &mut identity, cx).await.expect("edit");
            }
            let headed = source.stores.test_store().await.snapshot_pack().await.expect("the pair saves with its head");
            let plain = store::os_store::text_format::print_document_pack(source.stores.test_store().await.envelope()).await.expect("the pair saves without a head");
            assert_ne!(headed.spr, plain.spr, "{count} edits: the saved pair carries a head");
            let files = PluginApp::read_state(&mut *source, law["stateRead"]["files"].to_string().as_bytes()).await.expect("binary state read");
            assert_eq!(files, protocol::encode_document_files(&plain.pack, &plain.spr));
            let ops = PluginApp::read_state(&mut *source, law["stateRead"]["ops"].to_string().as_bytes()).await.expect("text history state read");
            assert_eq!(ops, plain.ops.as_bytes());
            artifact_app_laws::close_registered_fixture_app(&mut source.0,source.1,cx).expect("source fixture paid terminal close");
            let mut opened = Vec::new();
            let mut app = contract_composed_app(mounted_policy, &mut identity).await;
            for files in [headed, plain] {
                let load = semio_framework::kernel::Effect::LoadDocument { pack: files.pack, spr: files.spr };
                let before = cx.original_work_units_spent();
                assert_eq!(artifact_app_laws::load_published_documents(&mut *app, std::slice::from_ref(&load), &mut identity, cx).await.expect("load"), 1);
                let units = cx.original_work_units_spent() - before;
                let projection = app.snapshot().expect("projection").count;
                let store = app.stores.test_store().await;
                let history = (store.applied_edit_ids().iter().cloned().collect::<Vec<_>>(), store.redo_edit_ids().iter().cloned().collect::<Vec<_>>(), store.current_checkpoint_id().map(str::to_string), store.content_revision());
                opened.push((units, projection, history));
            }
            artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("loaded fixture paid terminal close");
            let (head, replay) = (&opened[0], &opened[1]);
            assert_eq!((head.1, &head.2), (replay.1, &replay.2), "{count} edits: both openings give the same document and history");
            eprintln!("load of {count} edits: {} units by head, {} by replay", head.0, replay.0);
            by_head.push(head.0);
        }
        let bound = law["headLoad"]["growthBound"].as_f64().unwrap();
        assert!((by_head[by_head.len() - 1] as f64) <= by_head[0] as f64 * bound, "loading by head grows with the history: {by_head:?} units");
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 🐢️ A member whose history takes more status polls to decode than the load's stall ceiling still loads: every poll that
    /// moved the member open counts as progress, although neither a record nor a member completes.
    #[semio_framework_async_macros::async_test]
    async fn a_member_history_longer_than_the_poll_ceiling_loads() {
        let law: Value = serde_json::from_str(include_str!("🔣️.json")).expect("long member history law");
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
        let mut source = contract_composed_app(mounted_policy, &mut identity).await;
        register_test_child(&mut source, "child-1").await;
        let values: Vec<i32> = law["longMemberHistory"]["memberValues"].as_array().expect("member values").iter().map(|value| i32::try_from(value.as_i64().expect("member value")).expect("member value fits")).collect();
        for value in &values {
            source.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: *value }, &meta(), &mut identity, cx).await.expect("member edit");
        }
        let archive = source.child_composition.document_archive(&source.stores).await.expect("the composed document saves");
        artifact_app_laws::close_registered_fixture_app(&mut source.0,source.1,cx).expect("source fixture paid terminal close");

        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        let operation = artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION;
        artifact_app_laws::admit_document_archive_load(&mut *app, operation, archive, cx).expect("the archive is admitted");
        let measure = artifact_app_laws::settle_document_archive_load_measured(&mut *app, operation, &mut identity, cx).await.expect("a long member history loads");
        let ceiling = law["longMemberHistory"]["pollCeiling"].as_u64().expect("poll ceiling");
        assert!(u64::try_from(measure.polls).expect("polls fit") > ceiling, "the law needs a load longer than the ceiling: {} polls", measure.polls);
        assert_eq!(reads_child_count(&app).await, *values.last().expect("at least one member value"), "the member arrives with its whole history applied");
        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("loaded fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// ⏪️ A load over a composed document keeps parent and member: undo brings both back, and a checkpoint from before the
    /// load is still there to check out, which drags the member back to its pinned state.
    #[semio_framework_async_macros::async_test]
    async fn an_undone_load_restores_member_and_checkpoints_of_a_composed_document() {
        let law: Value = serde_json::from_str(include_str!("🔣️.json")).expect("composed load-undo law");
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
        let mut app = contract_composed_app(mounted_policy, &mut identity).await;
        let other = app.child_composition.document_archive(&app.stores).await.expect("the childless document to load later");

        register_test_child(&mut app, "child-1").await;
        let member = |key: &str| i32::try_from(law[key]["member"].as_i64().expect("member count")).expect("member count fits");
        app.dispatch_typed(TestCommand::Increment, &meta(), &mut identity, cx).await.expect("parent edit");
        app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: member("atCheckpoint") }, &meta(), &mut identity, cx).await.expect("member edit");
        let parent_at_checkpoint = app.snapshot().expect("projection").count;
        app.dispatch_action("commitCheckpoint", Some(&dv(serde_json::json!({ "message": "v1" }))), &meta(), &mut identity, cx).await.expect("checkpoint");
        let checkpoint = app.stores.test_store().await.current_checkpoint_id().map(str::to_string).expect("parent checkpoint exists");

        app.dispatch_typed(TestCommand::Increment, &meta(), &mut identity, cx).await.expect("second parent edit");
        app.dispatch_typed(TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: member("beforeLoad") }, &meta(), &mut identity, cx).await.expect("second member edit");
        let parent_before_load = app.snapshot().expect("projection").count;
        assert_ne!(parent_before_load, parent_at_checkpoint);

        let load = semio_framework::kernel::Effect::LoadDocument { pack: other.parent_pack.clone(), spr: other.parent_spr.clone() };
        let kept = app.child_composition.keep_load_effect(&app.stores, load, "importDocument").await.expect("the load keeps the replaced document");
        assert_eq!(artifact_app_laws::load_published_documents(&mut *app, std::slice::from_ref(&kept), &mut identity, cx).await.expect("load"), 1);
        assert_eq!(app.child_composition.archive_member_entries().await.expect("members").len(), 0, "the loaded document has no member");

        let admitted = artifact_app_laws::dispatch_fixture_action(&mut *app, "undo", None, &meta(), &mut identity, cx, mounted_policy.maintenance).await.expect("undo admission");
        let mut settled = artifact_app_laws::settle_framework_reserved_admission(&mut *app, admitted, cx).await.expect("undo commit");
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut *app, meta().instance_id, artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect("undo publication");
        settled.requested_effects.extend(receipt.effects);
        assert_eq!(artifact_app_laws::load_published_documents(&mut *app, &settled.requested_effects, &mut identity, cx).await.expect("restore"), 1, "undo publishes one whole-document load");
        assert_eq!(app.snapshot().expect("projection").count, parent_before_load, "undo restores the parent");
        assert_eq!(reads_child_count(&app).await, member("beforeLoad"), "undo restores the member");

        app.dispatch_action("checkoutCheckpoint", Some(&dv(serde_json::json!({ "checkpointId": checkpoint }))), &meta(), &mut identity, cx).await.expect("checkout of a checkpoint from before the load");
        assert_eq!(app.snapshot().expect("projection").count, parent_at_checkpoint, "checkout moves the parent");
        assert_eq!(reads_child_count(&app).await, member("atCheckpoint"), "checkout cascades to the member");

        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }
