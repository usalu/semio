"""Appends the pending-preview maintenance law to the plugin runtime laws of semio-plugin-tests-12-2, live and copy."""
import os,sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from rt_edit import edit
F='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
anchor='    /// 🎯️ M1 decision: an `ActionId.version` beyond one'
law='''    /// 🪜️ LAW: a pending preview keeps its turns: live cleanup between them never repeats a unit that quotes work it cannot finish.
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
        for turn in 0..256 {
            semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the preview turn renews its host turn");
            if app.command_ctx().preview_addressed_command(&invocation, &action_meta, cx).await.expect("the preview advances").is_some() {
                settled = Some(turn);
                break;
            }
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
        eprintln!("PREVIEW LAW settled={settled:?} (units quoting work -> steps, steps without progress)={quoted:?}");
        assert!(settled.is_some_and(|turn| turn < 64), "the pending preview did not settle within 64 turns: {quoted:?}");
        assert!(quoted.values().all(|(_, idle)| *idle < 32), "a unit quotes work it never finishes: {quoted:?}");
        semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("original preview fixture paid terminal close");
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original preview caller paid terminal retirement");
    }

'''
edit(F,anchor,law+anchor)
