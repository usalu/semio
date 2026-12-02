/// 🥾️ Operation action, stack and peer presence: the kernel op with its true inverse, the ephemeral interaction snapshot, the bounded thread stack, peer presence capture and roster saturation.

    #[semio_framework_async_macros::async_test]
    async fn operation_action_emits_kernel_op_with_true_inverse() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_app(mounted_policy, &mut identity).await;
        let result = app.dispatch_typed(TestCommand::Increment, &meta(), &mut identity,cx).await.expect("increment");
        assert_eq!(result.mutations.len(), 1);
        assert_eq!(result.mutations[0].diff.payload.to_vec_owner(), ::protocol::OpBinary::encode_op(&TestMutation::SetCount(SetCount { value: 1 })).unwrap());
        assert_eq!(result.mutations[0].inverse.inverse_diff.payload.to_vec_owner(), protocol::encode_ops_vec(&[::protocol::OpBinary::encode_op(&TestMutation::SetCount(SetCount { value: 0 })).unwrap()]));
        assert_eq!(result.inverse_group.mutations.len(), 1);
        assert_eq!(app.stores.test_snapshot().await.count, 1);

        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 👥️ Contract-freeze §C7.6, "zero app-side code": an app that merely DECLARES an interaction
    /// domain with `broadcast: true` (nothing app-specific) must see its live selection show up in
    /// `ephemeral_snapshot().interaction` — assembled purely from `AppDefinition.interactions` plus
    /// the framework-owned `interaction_store`/`interaction_hover` state.
    ///
    /// 🧪️ `interaction_topology`'s fixture only knows "item-1" once `doc.snapshot.label` is
    /// non-empty (see that fn's own doc comment) — without this seed, `validate_state` prunes
    /// the pick as an unknown id and the domain never shows up in `interaction_state()`.
    #[semio_framework_async_macros::async_test]
    async fn ephemeral_snapshot_carries_encoded_interaction_from_declared_broadcast_specs() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = interaction_app_under_test(mounted_policy, &mut identity).await;
        app.dispatch_typed(TestCommand::SetLabel { value: "seed".into() }, &meta(), &mut identity,cx).await.expect("seed label");
        reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, Some(&interaction_target_args(json!({ "domainId": "items", "merge": "replace", "method": "pick" }), "item-1")), &mut identity, cx).await;

        let snapshot = app.ephemeral_snapshot().await;
        assert!(!snapshot.interaction.is_empty(), "a broadcasting domain with a live selection must not encode to empty bytes");
        let mut pos = 0usize;
        let decoded = protocol::decode_presence_interaction(&snapshot.interaction, &mut pos).await.expect("interaction bytes decode");
        assert_eq!(decoded.app_id, app.app_id().await);
        assert_eq!(decoded.domains.len(), 1);
        assert_eq!(decoded.domains[0].domain, "items");
        assert_eq!(decoded.domains[0].selected, vec!["item-1".to_string()]);

        artifact_app_laws::close_registered_fixture_app(&mut app.0,app.1,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 📏️ The unoptimized-build thread stack the bounded-route law runs under. The plugin guest's real shadow stack is
    /// 8 MiB (`.cargo/config.toml` `-zstack-size`) and only optimized frames run there; the law measures DEBUG frames, whose
    /// async state machines are several times larger. Measured on this build: constructing the interaction fixture needs
    /// between 4 and 8 MiB, the select dispatch on top between 8 and 16 MiB, so 16 MiB is the smallest power-of-two bound
    /// that still fails on a runaway recursion or a re-inlined generator.
    const BOUNDED_THREAD_STACK_BYTES: usize = 16 * 1024 * 1024;

    /// 🧵️ Every world/graph pick is one framework-reserved `interactionSelect` dispatch, and it must fit
    /// a bounded thread stack. `dispatch_framework_reserved_action` used to spell all nineteen reserved
    /// routes as separate `run_framework_reserved_job` awaits inside ONE generator; an unoptimized build
    /// gives each such await its own non-overlapping slot, so that single resume frame reserved 1.80 MiB
    /// and every pick aborted the process with `fatal runtime error: stack overflow` on the 2 MiB stack a
    /// plain OS thread gets (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
    /// `📓️selection-overflow-2026-09-09.md`). 2 MiB is exactly that default thread; the whole
    /// construct-select-close lifecycle measures ~1.75 MiB against it today, and measured ≥3.3 MiB
    /// before the split.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn one_framework_reserved_route_fits_a_bounded_thread_stack() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        std::thread::Builder::new()
            .stack_size(BOUNDED_THREAD_STACK_BYTES)
            .spawn(move || {
                let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original worker fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;

                let identity_started = std::time::Instant::now();
                let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
                    progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
                };
                let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

                semio_framework_async::block_on(async {
                    let mut app = interaction_app_under_test(mounted_policy, &mut identity).await;
                    reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, Some(&interaction_target_args(json!({ "domainId": "items", "merge": "replace", "method": "pick" }), "item-1")), &mut identity, cx).await;
                    artifact_app_laws::close_registered_fixture_app(&mut *app, mounted_policy,cx).expect("original contract fixture paid terminal close");
                });

                let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original worker fixture paid terminal retirement");
            })
            .expect("bounded-stack worker")
            .join()
            .expect("one interactionSelect must fit the bounded thread stack");
    }

    /// 🧮️ The drive bound was a hand-picked 16 calls; the retirement needs 21 (three item releases,
    /// then the peer's own bytes one at a time). The count is a property of the fixture's roster, not
    /// of the product, so it is replaced by the stronger statement it was standing in for: EVERY
    /// bounded call must release something until the authority is terminal — a stall or a block now
    /// fails at the exact call it happened on instead of hiding under a larger number.
    #[semio_framework_async_macros::async_test]
    async fn peer_presence_capture_is_one_arc_and_retirement_waits_for_then_drains_the_exact_root() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut app = contract_app_raw(mounted_policy, &mut identity).await;
        let alice = sample_presence_peer("user:alice#s1", Some(3), true);
        let bob = sample_presence_peer("user:bob#s1", Some(5), false);
        let first_roster = publish_presence_roster(&mut app, 1, Some(9), &[alice.clone(), bob], 1000,cx).await;
        assert!(first_roster.fault.is_none(), "the first roster publishes: {:?}", first_roster.fault);
        for _ in 0..semio_plugin_testing_laws::artifact_app_laws::OriginalFixtureCaller::maximum_turns(){
            if app.roster.peer_presence_retirements.is_empty(){break}
            app.maintenance.maintenance_stage=5;app_maintenance_turn(&mut app,cx).expect("original empty root physically retires before held-root law");
        }
        assert!(app.roster.peer_presence_retirements.is_empty());
        let (captured, typed_captured) = app.dispatch_ctx().test_capture_presence_roots(&TestCommand::Increment, &meta()).await.expect("actual shared typed capture helper");
        assert!(std::sync::Arc::ptr_eq(&captured, app.roster.peer_presence.as_ref().expect("live peer capture root")), "operation capture clones one peer root Arc");

        let second_roster = publish_presence_roster(&mut app, 2, Some(9), &[alice], 2000,cx).await;
        assert!(second_roster.fault.is_none(), "the second roster publishes: {:?}", second_roster.fault);
        assert_eq!(captured.len, 2, "captured roster remains revision-stable");
        assert_eq!(app.roster.peer_presence_root().len, 1, "live roster advances independently");
        assert_maintenance_reports_block(&mut app, 5, "the shared old peer root",cx);
        app.maintenance.maintenance_stage = 6;
        let _ = app_maintenance_turn(&mut app,cx).expect("app-typed retirement selects its displaced entry");
        assert_maintenance_reports_block(&mut app, 6, "the captured app-typed peer root",cx);

        drop(captured);
        drop(typed_captured);
        for calls in 0..(MAINTENANCE_STAGES as usize * ARTIFACT_LIVE_OUTPUT_SLOTS) {
            if app.roster.peer_presence_retirements.is_empty() {
                break;
            }
            app.maintenance.maintenance_stage = 5;
            match app_maintenance_turn(&mut app,cx).expect("bounded peer root retirement progresses") {
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress) if progress == store::RetainedCloneProgress::default() => panic!("the old peer root retirement stalled after {calls} bounded calls"),
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Blocked { reason } => panic!("the old peer root retirement blocked after {calls} bounded calls: {reason}"),
                _ => {}
            }
        }
        assert!(app.roster.peer_presence_retirements.is_empty(), "old peer root reaches terminal-empty without a whole-roster drop");
        for calls in 0..(MAINTENANCE_STAGES as usize * ARTIFACT_LIVE_OUTPUT_SLOTS) {
            if app.roster.presence_peer_retirements.is_empty() {
                break;
            }
            app.maintenance.maintenance_stage = 6;
            match app_maintenance_turn(&mut app,cx).expect("bounded app-typed peer retirement progresses") {
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress) if progress == store::RetainedCloneProgress::default() => panic!("the app-typed peer retirement stalled after {calls} bounded calls"),
                semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Blocked { reason } => panic!("the app-typed peer retirement blocked after {calls} bounded calls: {reason}"),
                _ => {}
            }
        }
        assert!(app.roster.presence_peer_retirements.is_empty(), "displaced app-typed peer reaches its domain-owned terminal witness");
        drain_and_close_fixture(&mut app, mounted_policy,cx);

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 👥️ Two peers' packs decode across several turns under the real interactive grant, publish one terminal outcome and a root of length two, and the app closes empty.
    #[semio_framework_async_macros::async_test]
    async fn two_peer_roster_decodes_across_turns_and_publishes_a_two_entry_root() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");
        let mut app = contract_app_raw(mounted_policy, &mut identity).await;
        let alice = sample_presence_peer("user:alice#s1", Some(3), true);
        let bob = sample_presence_peer("user:bob#s1", Some(5), true);
        let (outcome, _) = publish_presence_roster_observed(&mut app, 1, Some(9), &[alice, bob], 1000, cx).await;
        assert!(outcome.fault.is_none(), "the two-peer roster publishes: {:?}", outcome.fault);
        assert_eq!(app.roster.peer_presence_root().len, 2, "the live metadata root holds both peers");
        assert_eq!(app.stores.presence_store.peers_root().len(), 2, "the app-typed root holds both decoded packs");
        assert!(app.roster.peer_roster_publications.is_empty(), "the terminal publication left its slot");
        drain_and_close_fixture(&mut app, mounted_policy,cx);
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// ⏳️ A pack larger than one turn's grant publishes after several turns: every turn makes progress, none exceeds the mounted item grant, and the cumulative progress only grows.
    #[semio_framework_async_macros::async_test]
    async fn pack_decode_larger_than_one_turn_grant_publishes_after_monotone_turns() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");
        let grant_items = mounted_policy.maintenance.maximum_items;
        let mut app = contract_app_raw(mounted_policy, &mut identity).await;
        let alice = sample_presence_peer("user:alice#s1", Some(3), true);
        let (outcome, turns) = publish_presence_roster_observed(&mut app, 1, Some(9), &[alice], 1000, cx).await;
        assert!(outcome.fault.is_none(), "the resumed roster publishes: {:?}", outcome.fault);
        assert_eq!(app.roster.peer_presence_root().len, 1);
        let mut cumulative = 0usize;
        let mut previous = 0usize;
        for (turn, progress) in turns.iter().enumerate() {
            assert!(progress.copied_items > 0, "turn {turn} of the resumed decode made no progress");
            assert!(progress.copied_items <= grant_items, "turn {turn} spent {} items above the mounted grant of {grant_items}", progress.copied_items);
            cumulative += progress.copied_items;
            assert!(cumulative > previous, "cumulative progress must grow on turn {turn}");
            previous = cumulative;
        }
        assert!(cumulative > grant_items, "one pack decode ({cumulative} items) must exceed one turn's grant ({grant_items}) to prove resumption");
        assert!(turns.len() > 1, "a pack larger than one grant spans several turns");
        drain_and_close_fixture(&mut app, mounted_policy,cx);
        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    /// 🎡️ One maintenance call now runs every stage that still has something to give, so the whole
    /// call's `released_items` is not this stage's answer. What the clause prices is unchanged and is
    /// asserted exactly: a grant one byte short of the retained page releases NO bytes, and the page
    /// stays mounted (next line).
    #[semio_framework_async_macros::async_test]
    async fn peer_roster_saturation_cancel_stale_and_interrupted_close_preserve_exact_authority() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let mut retained = contract_app_raw(mounted_policy, &mut identity).await;
        let admission = retained.reserve_presence_ingress(1).expect("retained roster admission");
        let alias = admission.cancel.clone();
        let generation = admission.generation();
        let cursor = protocol::PresenceCommandCursor::admit_page(1, None, 0, FixedCommandPage::try_copy_from(&[]).unwrap()).map_err(|(error, _)| error).unwrap();
        retained.admit_presence_ingress(admission, cursor, 0);
        for _ in 0..64 {
            retained.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut retained, cx).expect("retained roster maintenance");
        }
        assert_eq!(retained.roster.peer_presence_generation, generation, "the roster commits exactly once before cancellation retirement");
        assert!(retained.roster.peer_roster_publications.get(generation).is_some(), "a child alias keeps the original publication mounted");
        assert!(retained.take_presence_outcome().is_none(), "outcome waits for the original cancellation owner");
        drop(alias);
        for _ in 0..64 {
            if retained.roster.peer_roster_publications.get(generation).is_some_and(|owner| owner.terminal_is_empty()) { break; }
            retained.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut retained, cx).expect("retained roster retirement");
        }
        assert!(retained.roster.peer_roster_publications.get(generation).is_some_and(|owner| owner.terminal_is_empty()));
        retained.maintenance.maintenance_stage = 7;
        let demand = retained.maintenance_retirement_demands(mounted_grant.maximum_copy_bytes, cx.fuel_remaining()).expect("terminal roster handoff quote");
        assert!(demand.copy_bytes > 0);
        let exact = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, ..fixture_close_grant(demand) };
        let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..exact };
        let denied = semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx, short, demand, |same, grant| Ok((retained.maintenance_step(same, grant)?, retained.maintenance_terminal_is_empty()))).expect("short roster handoff");
        assert_eq!(denied.progress().unwrap_or_default(), RetainedCloneProgress::default());
        assert!(retained.roster.peer_roster_publications.get(generation).is_some());
        assert!(retained.take_presence_outcome().is_none());
        retained.maintenance.maintenance_stage = 7;
        let paid = semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx, exact, demand, |same, grant| Ok((retained.maintenance_step(same, grant)?, retained.maintenance_terminal_is_empty()))).expect("paid roster handoff");
        assert_eq!(paid.progress().unwrap_or_default().copied_bytes, demand.copy_bytes);
        assert!(retained.take_presence_outcome().expect("retired roster outcome").fault.is_none());
        assert_eq!(retained.roster.peer_presence_generation, generation);
        drain_and_close_fixture(&mut retained, mounted_policy, cx);

        fn roster_close_turn<P: PluginApp>(app: &mut P, cx: &mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let demand = app.close_retirement_demands(grant.maximum_copy_bytes)?;
            semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx, grant, demand, |same, grant| Ok((app.close_step(same, grant)?, app.close_terminal_is_empty())))
        }
        let mut closing = contract_app_raw(mounted_policy, &mut identity).await;
        let admission = closing.reserve_presence_ingress(2).expect("closing roster admission");
        let alias = admission.cancel.clone();
        let generation = admission.generation();
        let cursor = protocol::PresenceCommandCursor::admit_page(2, None, 0, FixedCommandPage::try_copy_from(&[]).unwrap()).map_err(|(error, _)| error).unwrap();
        closing.admit_presence_ingress(admission, cursor, 0);
        for _ in 0..512 {
            let _ = roster_close_turn(&mut closing, cx, mounted_grant).expect("bounded roster app close");
            if closing.roster.peer_roster_publications.get(generation).is_some_and(|owner| owner.cancel.is_none() && owner.close_demands(32768, closing.roster.peer_roster_scope.as_ref().unwrap()).unwrap().release_bytes > 0) { break; }
        }
        for _ in 0..4 { let _ = roster_close_turn(&mut closing, cx, mounted_grant).expect("blocked roster app close"); }
        assert!(closing.roster.peer_roster_publications.get(generation).is_some(), "app close keeps the original aliased publication");
        assert!(closing.roster.peer_roster_scope.is_some(), "app close keeps the exact parent witness alive");
        drop(alias);
        artifact_app_laws::close_registered_fixture_app(&mut closing, mounted_policy, cx).expect("roster closes after its alias returns");

        let mut saturated = contract_app_raw(mounted_policy, &mut identity).await;
        for seq in 0..ARTIFACT_LIVE_OUTPUT_SLOTS as u64 {
            let admission = saturated.reserve_presence_ingress(seq).expect("fixed roster slot admits before decode");
            let cursor = protocol::PresenceCommandCursor::admit_page(seq, None, 0, FixedCommandPage::try_copy_from(&[]).expect("empty fixed page")).map_err(|(error, _)| error).expect("empty roster cursor");
            saturated.admit_presence_ingress(admission, cursor, 0);
        }
        let saturation = match saturated.reserve_presence_ingress(ARTIFACT_LIVE_OUTPUT_SLOTS as u64) {
            Ok(_) => panic!("maximum plus one must fail before payload decode"),
            Err(fault) => fault,
        };
        assert_eq!(saturation.code.0, "interactive-job.peer-roster-saturated");
        for _ in 0..ARTIFACT_LIVE_OUTPUT_SLOTS * 16 {
            saturated.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut saturated,cx).expect("one bounded saturation cleanup turn");
            if saturated.roster.peer_roster_publications.is_empty() {
                break;
            }
        }
        assert!(saturated.roster.peer_roster_publications.is_empty(), "every admitted publication reaches its exact outcome slot");
        for _ in 0..ARTIFACT_LIVE_OUTPUT_SLOTS {
            assert!(saturated.take_presence_outcome().is_some(), "every admitted roster has one ordered outcome");
        }

        drain_and_close_fixture(&mut saturated, mounted_policy,cx);

        let mut cancelled = contract_app_raw(mounted_policy, &mut identity).await;
        let admission = cancelled.reserve_presence_ingress(1).expect("cancel roster admission");
        let cancel = admission.cancel.clone();
        let page = FixedCommandPage::try_copy_from(&[0xA5; 17]).expect("fixed retained peer page");
        let cursor = protocol::PresenceCommandCursor::admit_page(1, None, 1, page).map_err(|(error, _)| error).expect("cancel cursor");
        let generation = admission.generation();
        cancelled.admit_presence_ingress(admission, cursor, 0);
        cancel.cancel_now();
        cancelled.maintenance.maintenance_stage = 7;
        let quote = cancelled.maintenance_retirement_demands(16,cx.fuel_remaining()).expect("quoted cancelled roster demand");
        let exact = fixture_close_grant(quote);
        let short = store::RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes.saturating_sub(1), maximum_capacity_bytes: quote.capacity_bytes.saturating_sub(1), maximum_release_bytes: quote.release_bytes.saturating_sub(1), ..exact };
        let interrupted = semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,short,quote,|same,grant|Ok((cancelled.maintenance_step(same,grant)?,cancelled.maintenance_terminal_is_empty()))).expect("original sub-page close grant");
        assert!(matches!(interrupted, semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress) if progress.released_bytes == 0), "interrupted close released bytes under a grant one short of its retained page: {interrupted:?}");
        assert!(cancelled.roster.peer_roster_publications.get(generation).is_some(), "cancelled publication stays mounted until its retained page closes");
        for _ in 0..32 {
            cancelled.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut cancelled, cx).expect("cancelled roster waits for its child alias");
        }
        assert!(cancelled.roster.peer_roster_publications.get(generation).is_some(), "fault cleanup retains the aliased cancellation owner");
        assert!(cancelled.take_presence_outcome().is_none());
        drop(cancel);
        for _ in 0..64 {
            cancelled.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut cancelled,cx).expect("bounded cancelled roster close");
            if cancelled.roster.peer_roster_publications.is_empty() {
                break;
            }
        }
        let outcome = cancelled.take_presence_outcome().expect("cancelled roster outcome");
        assert_eq!(outcome.fault.expect("cancel is observable").code.0, "interactive-job.peer-roster-cancelled");
        assert!(cancelled.roster.peer_presence_root().is_empty(), "cancelled roster never publishes metadata");
        assert_eq!(cancelled.stores.presence_store.peers_root().len(), 0, "cancelled roster never publishes app-typed presence");

        drain_and_close_fixture(&mut cancelled, mounted_policy,cx);

        let mut stale = contract_app_raw(mounted_policy, &mut identity).await;
        let admission = stale.reserve_presence_ingress(9).expect("stale roster admission");
        let cursor = protocol::PresenceCommandCursor::admit_page(9, None, 0, FixedCommandPage::try_copy_from(&[]).expect("empty fixed page")).map_err(|(error, _)| error).expect("stale empty roster cursor");
        stale.admit_presence_ingress(admission, cursor, 0);
        stale.roster.peer_roster_processed_generation = 1;
        for _ in 0..64 {
            stale.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(&mut stale,cx).expect("bounded stale roster close");
            if stale.roster.peer_roster_publications.is_empty() {
                break;
            }
        }
        let outcome = stale.take_presence_outcome().expect("stale roster outcome");
        assert_eq!(outcome.fault.expect("stale generation is observable").code.0, "interactive-job.peer-roster-publication-authority");
        assert!(stale.roster.peer_presence_root().is_empty(), "stale roster never changes the live peer root");
        assert_eq!(stale.stores.presence_store.peers_root().len(), 0, "stale roster never changes the typed peer root");
        drain_and_close_fixture(&mut stale, mounted_policy,cx);

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }
