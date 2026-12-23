/// 🧭️ Ribbon, menus and surface context: selection phrases, ribbon taxonomy fields, grouped context menus, surface context projection and the scene lane carriers.

    #[semio_framework_async_macros::async_test]
    async fn selection_count_phrase_formats_mixed_selection() {
        assert_eq!(selection_count_phrase(semio_ui_locale::Locale::En, &[(8, SelectionKind::Node), (13, SelectionKind::Edge)]).as_deref(), Some("8 nodes and 13 edges"));
        assert_eq!(selection_count_phrase(semio_ui_locale::Locale::En, &[(1, SelectionKind::Node)]).as_deref(), Some("1 node"));
        assert_eq!(selection_count_phrase(semio_ui_locale::Locale::De, &[(8, SelectionKind::Node), (13, SelectionKind::Edge)]).as_deref(), Some("8 Knoten und 13 Kanten"));
    }

    //#region 🗂️GroupedContextMenu
    #[semio_framework_async_macros::async_test]
    async fn action_definition_with_category_sets_the_ribbon_taxonomy_field() {
        let action = ActionDefinition::bounded_catalog("x", LocalizedLabel::data("X"), ActionKind::Mutation).with_category("view");
        assert_eq!(action.category.as_deref(), Some("view"));
    }

    #[semio_framework_async_macros::async_test]
    async fn menu_group_produces_a_group_row_keyed_by_category() {
        let registry = contract_registry().await;
        let items = Menu::of(&registry, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).action("setLabelRequired").group("export", |m| m.command("incrementViaCommand")).build();
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].id, "menu.group.export");
        assert_eq!(items[1].label, None, "group rows travel with no label — the host resolves it via `ribbon_parent_label`");
        let children: Vec<&str> = items[1].children.as_ref().unwrap().iter().map(|child| child.id.as_str()).collect();
        assert_eq!(children, vec!["incrementViaCommand"]);
    }

    #[semio_framework_async_macros::async_test]
    async fn context_menu_wire_requires_and_forwards_canonical_view_state() {
        assert!(serde_json::from_str::<ContextMenuWireRequest>(r#"{"menu":{"id":"window"}}"#).is_err());
        let wire: ContextMenuWireRequest = serde_json::from_str(r#"{"menu":{"id":"window"},"viewState":{"locale":"de","terminology":"reuse"}}"#).expect("canonical viewState parses");
        let (request, view_state) = wire.into_parts();
        assert_eq!(request.menu.id, "window");
        assert_eq!(view_state.locale, semio_ui_locale::Locale::De);
        assert_eq!(view_state.terminology, semio_ui_locale::Terminology::Reuse);
        assert_eq!(semio_plugin_runtime_ops::ops_surface_render::with_context_menu_view(&request, &view_state, |panel| panel.locale).unwrap(), semio_ui_locale::Locale::De);
        let wire: ContextMenuWireRequest = serde_json::from_value(json!({"menu":{"id":"window"},"windowInstanceId":"unknown","viewState":{"locale":"de","terminology":"reuse"}})).unwrap();
        let (request, view_state) = wire.into_parts();
        assert!(semio_plugin_runtime_ops::ops_surface_render::with_context_menu_view(&request, &view_state, |_| ()).is_err());
    }

    /// 🧹️ Retires the cold ordered maps of one host view a surface law owns.
    fn retired_view(mut view: ViewModel) {
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
        std::mem::take(&mut view.tool_run_trace_cursor_by_window_id).retire_cold();
    }

    /// 🖼️ Renders one mounted surface to its ready turn and retires the render request it opened.
    async fn rendered_surface(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<VcsArtifactApp<TestApp>>, surface: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Vec<semio_ui_contract::PresenceUpdate> {
        let mut presence = None;
        for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
            cx.settle_receiving_scope().expect("previous render turn settles");
            presence = semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(runtime, 7, surface, &mut |source, _| Ok(source.is_some()), cx).await.expect("mounted surface renders");
            if presence.is_some() || cx.should_yield() { break; }
        }
        released_render(runtime, cx);
        presence.expect("the funded mounted render reaches its ready turn")
    }

    /// ♻️ Retires the render work request the live surface fixture still holds.
    fn released_render(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<VcsArtifactApp<TestApp>>, cx: &mut semio_framework_job::StepContext<'_>) {
        cx.settle_receiving_scope().expect("render turn settles");
        let cell = runtime.instances.borrow().get(7).expect("live surface fixture").clone();
        let mut instance = cell.host_instance().expect("render owner is available");
        assert!((0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns()).any(|_| instance.app.close_render_work_request(cx).expect("bounded fixture render retirement") == Some(true)), "the fixture render tree retires");
    }

    /// 🚪️ Retires every mounted surface projection and then the app of the live surface fixture.
    fn closed_surface_fixture(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<VcsArtifactApp<TestApp>>, cx: &mut semio_framework_job::StepContext<'_>) {
        cx.settle_receiving_scope().expect("the last render turn settles");
        let cell = runtime.instances.borrow_mut().take(7).expect("live surface fixture");
        let mut instance = cell.host_instance().expect("the surface fixture instance is retired by its owner");
        let retired = (0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns()).any(|_| {
            semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the surface retirement turn renews its host turn");
            instance.surface_contexts.close_original_step(cx).expect("bounded surface projection retirement")
        });
        assert!(retired && instance.surface_contexts.original_terminal_is_empty(), "every mounted surface projection retires within its turn bound");
        semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app(&mut instance.app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), cx).expect("original surface fixture paid terminal close");
    }

    #[semio_framework_async_macros::async_test]
    async fn surface_context_reaches_real_app_render_and_rejects_hidden_surfaces() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let fixture: Value = serde_json::from_str(include_str!("../../../⚛️reactor/🪟️surfaces/🧪️tests/🧫️fixtures/🪟️surface-context-lifecycle/🔣️.json")).unwrap();
        let host_view: ViewModel = serde_json::from_value(fixture["view"].clone()).unwrap();
        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original surface caller");
        let mut context = caller.context();
        let cx = &mut context;
        let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new({ let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }; semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant } }).expect("explicit test mounted owner policy");
        let app = contract_app_raw(mounted_policy, &mut identity).await;
        let cell = std::sync::Arc::new(semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(AppInstance { id: 7, app, surface_contexts: Default::default() }, runtime.mounted_policy));
        runtime.instances.borrow_mut().insert_admitted(7, cell);
        for surface in fixture["surfaces"].as_array().unwrap() {
            let view = surface["windowId"].as_str().map(|window| host_view.for_window_instance(window).unwrap()).unwrap_or_else(|| host_view.clone());
            semio_plugin_runtime_ops::ops_surface_render::plugin_mount_surface(&runtime, 7, surface["id"].as_str().unwrap().into(), surface["bodyKey"].as_str().unwrap().into(), &semio_plugin_plugin_program::encode_wire_serialized(&view)).await.unwrap();
            retired_view(view);
        }
        for surface in fixture["surfaces"].as_array().unwrap() {
            rendered_surface(&runtime, surface["id"].as_str().unwrap(), cx).await;
            let (body, actual) = RENDER_CONTEXT_PROBE.with(|probe| probe.take().unwrap());
            assert_eq!(body, surface["bodyKey"].as_str().unwrap());
            assert_eq!(actual.window_id.as_deref(), surface["windowId"].as_str());
            assert_eq!(actual.active_utility_id.as_deref(), surface["activeUtilityId"].as_str());
            assert_eq!(actual.locale, host_view.locale);
            assert_eq!(actual.terminology, host_view.terminology);
            retired_view(actual);
        }
        let hidden = fixture["hidden"].as_str().unwrap();
        semio_plugin_runtime_ops::ops_surface_render::plugin_hide_surface(&runtime, 7, hidden).await.unwrap();
        assert!(!semio_plugin_runtime_ops::ops_surface_render::plugin_surface_is_mounted(&runtime, 7, hidden).await.unwrap());
        assert!(semio_plugin_runtime_ops::ops_surface_render::plugin_surface_is_mounted(&runtime, 7, fixture["survivor"].as_str().unwrap()).await.unwrap());
        assert!(semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(&runtime, 7, hidden, &mut |source, _| Ok(source.is_some()), cx).await.is_err());
        rendered_surface(&runtime, fixture["survivor"].as_str().unwrap(), cx).await;
        if let Some((_, actual)) = RENDER_CONTEXT_PROBE.with(|probe| probe.take()) { retired_view(actual); }
        closed_surface_fixture(&runtime, cx);
        retired_view(host_view);
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original surface caller paid terminal retirement");
    }
    //#endregion 🗂️GroupedContextMenu

    #[semio_framework_async_macros::async_test]
    async fn surface_context_refresh_projects_panels_from_focused_window_state() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let fixture: Value = serde_json::from_str(include_str!("../../../⚛️reactor/🪟️surfaces/🧪️tests/🧫️fixtures/🪟️surface-context-lifecycle/🔣️.json")).unwrap();
        let host_view: ViewModel = serde_json::from_value(fixture["view"].clone()).unwrap();
        let focused = host_view.for_window_instance("right").unwrap();
        let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new({ let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }; semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant } }).expect("explicit test mounted owner policy");
        let app = contract_app_raw(mounted_policy, &mut identity).await;
        runtime.instances.borrow_mut().insert_admitted(7, std::sync::Arc::new(semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(AppInstance { id: 7, app, surface_contexts: Default::default() }, runtime.mounted_policy)));
        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original surface caller");
        let mut context = caller.context();
        let cx = &mut context;
        let request = serde_json::to_string(&json!({"viewState":focused,"panels":[{"key":"properties","bodyKey":"properties"}]})).unwrap();
        let mut response = None;
        for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
            cx.settle_receiving_scope().expect("previous refresh turn settles");
            response = semio_plugin_runtime_ops::ops_surface_render::plugin_refresh_ui(&runtime, 7, &request, cx).await.unwrap();
            if response.is_some() || cx.should_yield() { break; }
        }
        released_render(&runtime, cx);
        let response: Value = serde_json::from_str(response.as_deref().expect("refresh response")).unwrap();
        assert_eq!(response["panels"][0]["key"], "properties");
        let (body, actual) = RENDER_CONTEXT_PROBE.with(|probe| probe.take().unwrap());
        assert_eq!(body, "properties");
        let panel = host_view.for_panel();
        assert_eq!(serde_json::to_value(&actual).unwrap(), serde_json::to_value(&panel).unwrap());
        closed_surface_fixture(&runtime, cx);
        [actual, panel, focused, host_view].into_iter().for_each(retired_view);
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original surface caller paid terminal retirement");
    }



    //#region 🚚️World3dSceneLaneCarriers












    //#endregion 🚚️World3dSceneLaneCarriers

    #[semio_framework_async_macros::async_test]
    async fn surface_context_presence_targets_each_concrete_surface() {
        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let fixture: Value = serde_json::from_str(include_str!("../../../⚛️reactor/🪟️surfaces/🧪️tests/🧫️fixtures/🪟️surface-context-lifecycle/🔣️.json")).unwrap();
        let host_view: ViewModel = serde_json::from_value(fixture["view"].clone()).unwrap();
        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original surface caller");
        let mut context = caller.context();
        let cx = &mut context;
        let mut app = interaction_app_raw(mounted_policy, &mut identity).await;
        let mut peers = PeerPresenceRoot::empty();
        peers.insert(fixture["presence"]["actor"].as_str().unwrap().into(), PeerPresence { presence_pack: None, label: None,
            color: Some(3), surface: None,
            interaction: Some(PresenceInteraction {
                app_id: "s.test.synthetic@1/*#editor".into(),
                domains: vec![PresenceDomain { domain: fixture["presence"]["domainId"].as_str().unwrap().into(), granularity: "item".into(), selected: vec![fixture["presence"]["nodeKey"].as_str().unwrap().into()], hovered: Vec::new() }],
            }),
        }).unwrap();
        semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::seed_presence_root(&mut app, peers);
        let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new({ let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }; semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant } }).expect("explicit test mounted owner policy");
        runtime.instances.borrow_mut().insert_admitted(7, std::sync::Arc::new(semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(AppInstance { id: 7, app, surface_contexts: Default::default() }, runtime.mounted_policy)));
        for surface in fixture["surfaces"].as_array().unwrap() {
            let id = surface["id"].as_str().unwrap();
            let view = surface["windowId"].as_str().map(|window| host_view.for_window_instance(window).unwrap()).unwrap_or_else(|| host_view.for_panel());
            semio_plugin_runtime_ops::ops_surface_render::plugin_mount_surface(&runtime, 7, id.into(), surface["bodyKey"].as_str().unwrap().into(), &semio_plugin_plugin_program::encode_wire_serialized(&view)).await.unwrap();
            let presence = rendered_surface(&runtime, id, cx).await;
            retired_view(view);
            if let Some((_, actual)) = RENDER_CONTEXT_PROBE.with(|probe| probe.take()) { retired_view(actual); }
            assert_eq!(presence.len(), 1);
            let mut expected = fixture["presence"]["expected"].clone();
            expected["surface"] = surface["id"].clone();
            assert_eq!(serde_json::to_value(&presence[0]).unwrap(), expected);
        }
        closed_surface_fixture(&runtime, cx);
        retired_view(host_view);
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original surface caller paid terminal retirement");
    }

    /// 🪜️ LAW: a pending preview keeps its turns: live cleanup between them never repeats a unit that quotes work it cannot finish.
    #[semio_framework_async_macros::async_test]
    async fn a_pending_preview_settles_while_live_cleanup_runs_between_its_turns() {
        use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original preview caller");
        let mut context = caller.context();
        let cx = &mut context;
        let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
        let mut app = contract_app_raw(policy, &mut identity).await;
        semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, cx).expect("original preview issuer");
        let invocation = semio_framework::manifest::CommandInvocation {
            address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "test".into(), app_id: TestApp::<false>::APP_ID.into() }, command_id: "incrementViaCommand".into() },
            arguments: Default::default(),
        };
        let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let action_meta = ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..meta() };
        let mut settled = None;
        let mut quoted = std::collections::BTreeMap::<String, (usize, usize)>::new();
        let mut gates = std::collections::BTreeMap::<String, usize>::new();
        for turn in 0..256 {
            semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the preview turn renews its host turn");
            semio_framework_job::StepLedger::clear_silent_gate();
            if app.command_ctx().preview_addressed_command(&invocation, &action_meta, cx).await.expect("the preview advances").is_some() {
                settled = Some(turn);
                break;
            }
            *gates.entry(semio_framework_job::StepLedger::silent_gate_ring().join(">")).or_default() += 1;
            for _ in 0..32 {
                if PluginApp::maintenance_retirement_demands(&app, policy.maintenance.maximum_copy_bytes, cx.fuel_remaining()).expect("maintenance quote") == Default::default() { break; }
                let units: Vec<String> = (0..64).filter_map(|position| app.ladder_ref().maintenance_unit_at(position, 0)).filter(|unit| app.ladder_ref().maintenance_unit_demand(*unit, policy.maintenance.maximum_copy_bytes, cx.fuel_remaining()).ok().flatten().is_some_and(|demand| demand != Default::default())).map(|unit| format!("{unit:?}")).collect();
                let step = PluginApp::maintenance_step(&mut app, cx, policy.maintenance).expect("live cleanup step");
                let moved = matches!(step, PluginLifecycleStep::Progress(progress) | PluginLifecycleStep::Complete(progress) if progress.copied_items != 0);
                let row = quoted.entry(units.join("+")).or_default();
                row.0 += 1;
                row.1 += usize::from(!moved);
            }
        }
        eprintln!("PREVIEW LAW settled={settled:?} (units quoting work -> steps, steps without progress)={quoted:?} silent gates -> turns={gates:?}");
        assert!(settled.is_some_and(|turn| turn < 64), "the pending preview did not settle within 64 turns: {quoted:?}");
        assert!(quoted.values().all(|(_, idle)| *idle < 32), "a unit quotes work it never finishes: {quoted:?}");
        semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("original preview fixture paid terminal close");
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original preview caller paid terminal retirement");
    }

    /// 🎯️ M1 decision: an `ActionId.version` beyond one addresses the versioned verb `name@version`, never the bare
    /// version-one verb, so the command bridge refuses it instead of silently dispatching a stale contract.
    #[semio_framework_async_macros::async_test]
    async fn a_non_v1_action_version_addresses_a_versioned_verb_the_command_bridge_rejects() {
        let command = semio_ui_action::UiIntentCommand {
            address: Default::default(),
            trigger: Trigger::Activate,
            action: ActionId::new(UiText::try_from_str("app").expect("bounded fixture"), UiText::try_from_str("incrementViaCommand").expect("bounded fixture"), 2),
            args: None,
            input: None,
            seq: 3,
        };
        assert_eq!(command.action_name(), "incrementViaCommand@2");
        let (mut args, mut original_fault) = (None, None);
        let error = TestApp::<false>::command_from_action(&command.action_name(), &mut args, &mut original_fault).await.expect_err("a non-v1 action must be rejected, never silently dispatched");
        assert!(error.message.contains("incrementViaCommand@2"), "unexpected error: {}", error.message);
    }

    #[semio_framework_async_macros::async_test]
    async fn ui_dispatch_backstop_rejects_every_non_migrated_action_and_command() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
        let mounted_policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: mounted_grant, maintenance: mounted_grant, close: mounted_grant };
        let identity_started = std::time::Instant::now();
        let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| {
            progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60)
        };
        let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        use semio_framework::InteractiveJobClassification::{BatchOnlyPendingRewrite, Deleted, ForbiddenFromUi, Unclassified};
        use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};

        for classification in [Unclassified, BatchOnlyPendingRewrite, ForbiddenFromUi, Deleted] {
            let mut action_registry = contract_registry().await;
            action_registry.test_set_action_classification("badView", classification);
            let mut action_app = VcsArtifactApp::<TestApp<false, TEST_APP_TOOLS_NONE>>::with_registry(TestApp::<false, TEST_APP_TOOLS_NONE>::default(), action_registry, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, &mut identity).await.expect("the reference snapshot births");
            semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut action_app, mounted_policy);
            semio_plugin_reactor_app::PluginApp::bind_instance_id(&mut action_app, meta().instance_id).await;
            assert!(!action_app.tools.test_registered_tool_keys().iter().any(|key| key.1 == "badView"));
            let action_error = semio_plugin_testing_laws::artifact_app_laws::dispatch_original_fixture_command(&mut action_app, &TestCommand::BadView, &meta(), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect_err("non-migrated action must be rejected before its handler runs");
            assert!(action_error.diagnostic().starts_with("interactive-job.not-ui-safe"),"{}",action_error.diagnostic());
            assert_eq!(action_app.stores.test_snapshot().await.count, 0);

            let mut command_registry = contract_registry().await;
            command_registry.test_set_app_command_classification("incrementViaCommand", classification);
            let mut command_app = VcsArtifactApp::<TestApp<false, TEST_APP_TOOLS_NONE>>::with_registry(TestApp::<false, TEST_APP_TOOLS_NONE>::default(), command_registry, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, &mut identity).await.expect("the reference snapshot births");
            semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut command_app, mounted_policy);
            semio_plugin_reactor_app::PluginApp::bind_instance_id(&mut command_app, meta().instance_id).await;
            assert!(!command_app.tools.test_registered_tool_keys().iter().any(|key| key.1 == "incrementViaCommand"));
            let address = CommandAddress { owner: CommandOwnerAddress::App { plugin_id: "test".into(), app_id: TestApp::<false>::APP_ID.into() }, command_id: "incrementViaCommand".into() };
            let (mut args, mut original_fault, mut command_meta) = (None, None, Some(meta()));
            let command_error = command_app.handle_command(&address, &mut args, &mut original_fault, Some("edit"), false, &mut command_meta, &mut identity, cx).await.expect_err("non-migrated command must be rejected before its handler runs");
            assert!(command_error.diagnostic().starts_with("interactive-job.not-ui-safe"),"{}",command_error.diagnostic());
            assert_eq!(command_app.stores.test_snapshot().await.count, 0);
            artifact_app_laws::close_registered_fixture_app(&mut action_app, mounted_policy,cx).expect("original contract fixture paid terminal close");
            artifact_app_laws::close_registered_fixture_app(&mut command_app, mounted_policy,cx).expect("original contract fixture paid terminal close");
        }

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }
