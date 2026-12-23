use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_layout_layout_model::LayoutCamera;
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::config::*;
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::config_record::*;
use semio_plugin::WindowConfigOwner as _;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutWindowTransientMutation;
use protocol::{ColdMutation, Mutation, MutationDiff, OpBinary, OpText};

fn block_on_layout_windows<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// 🎁️ Builds a large future on the heap, so no caller of the law keeps a slot of its size on its stack.
fn on_heap<F: std::future::Future>(make: impl FnOnce() -> F) -> std::pin::Pin<Box<F>> {
    Box::pin(make())
}

/// 🔢️ The JSON tree with every number read as a float, so `12` and `12.0` agree.
fn numeric_tree(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
        serde_json::Value::Array(items) => items.iter().map(numeric_tree).collect(),
        serde_json::Value::Object(entries) => entries.iter().map(|(key, entry)| (key.clone(), numeric_tree(entry))).collect(),
        other => other.clone(),
    }
}

#[test]
fn layout_window_ownership_runtime_isolates_restores_and_resets_exact_windows() {
    std::thread::Builder::new()
        .name("layout-window-ownership-law".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| block_on_layout_windows(on_heap(|| async {
            use semio_s_artifact_layout_layout_editor_commands::{canvas_drag_over, set_camera};
            use semio_s_artifact_layout_layout_editor::{create_layout_app, LayoutCommand, LayoutPlayApp};
            use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_BODY_BLUEPRINT;
            use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutBlueprintWindowTransientOwner;
            use semio_plugin::{artifact_app_laws, ActionMeta, App, EditorApp, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

            async fn dispatch(app: &mut VcsArtifactApp<EditorApp<LayoutPlayApp>>, command: LayoutCommand, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(usize, usize), String> {
                let meta = ActionMeta { instance_id: 81, view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
                let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
                on_heap(|| semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, cx)).await.map_err(|error| format!("{error:?}"))?;
                let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
                let receipt = on_heap(|| artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, cx)).await.map_err(|error| format!("{error:?}"))?;
                Ok((
                    receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count(),
                    receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowTransient).count(),
                ))
            }

            async fn scene(app: &mut VcsArtifactApp<EditorApp<LayoutPlayApp>>, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::Canvas2dScene, String> {
                let json = artifact_app_laws::render_registered_fixture_app(app, LAYOUT_PLAY_BODY_BLUEPRINT, view, cx).await.map_err(|error| format!("{error:?}"))?;
                artifact_app_laws::decode_fixture_scene(&json).map_err(str::to_string)
            }

            let manifest = || App { definition: create_layout_app(), examples: Vec::new() };
            let view = ViewModel {
                window_instances: vec![
                    ViewWindowInstance { id: "layout-left".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() },
                    ViewWindowInstance { id: "layout-right".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() },
                    ViewWindowInstance { id: "layout-preview".into(), window_kind_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW.into() },
                ],
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            };
            let left = view.for_window_instance("layout-left").unwrap();
            let right = view.for_window_instance("layout-right").unwrap();
            let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
            let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
            let mut app = Box::new(on_heap(|| artifact_app_laws::new_app_with_registry::<EditorApp<LayoutPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity)).await);
            app.bind_instance_id(81).await;
            let outcome: Result<(), String> = async {
                let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                let mut lanes = (0, 0);
                for (context, camera) in [
                    (&left, LayoutCamera { x: 12.0, y: -8.0, zoom: 2.0 }),
                    (&right, LayoutCamera { x: -21.0, y: 5.0, zoom: 0.75 }),
                ] {
                    let next = on_heap(|| dispatch(&mut app, LayoutCommand::SetCamera(set_camera::SetCamera { surface_id: None, camera }), context, scope.cx())).await?;
                    lanes.0 += next.0;
                    lanes.1 += next.1;
                }
                let next = on_heap(|| dispatch(&mut app, LayoutCommand::CanvasDragOver(canvas_drag_over::CanvasDragOver { surface_id: None, kind: "text".into(), x: 4.0, y: 9.0, width: 800.0, height: 600.0 }), &left, scope.cx())).await?;
                lanes.0 += next.0;
                lanes.1 += next.1;
                if lanes != (2, 1) { return Err(format!("Layout exact-window lane count changed: {lanes:?}")); }
                let left_transient = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Layout left transient missing")?;
                let right_transient = app.window_transient_snapshot(&right).map_err(|error| format!("{error:?}"))?.ok_or("Layout right transient missing")?;
                if left_transient.get::<LayoutBlueprintWindowTransientOwner>().is_none_or(|state| state.drop_preview.kind != "text")
                    || right_transient.get::<LayoutBlueprintWindowTransientOwner>() != Some(&LayoutWindowTransient::default())
                { return Err("Layout drag preview crossed exact window partitions".into()); }
                let left_scene = on_heap(|| scene(&mut app, &left, scope.cx())).await?;
                let right_scene = on_heap(|| scene(&mut app, &right, scope.cx())).await?;
                if (left_scene.camera_x, left_scene.camera_y, left_scene.zoom) != (12.0, -8.0, 2.0)
                    || (right_scene.camera_x, right_scene.camera_y, right_scene.zoom) != (-21.0, 5.0, 0.75)
                {
                    return Err("Layout camera crossed exact window partitions".into());
                }
                let document_after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                if document_before.pack != document_after.pack || document_before.spr != document_after.spr { return Err("Layout window publication changed document bytes".into()); }
                let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
                on_heap(|| semio_plugin::artifact_app_laws::load_document(&mut app, &document_before, &mut identity, scope.cx())).await.map_err(|error| format!("{error:?}"))?;
                let cleared = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Layout transient owner missing after reload")?;
                if cleared.get::<LayoutBlueprintWindowTransientOwner>() != Some(&LayoutWindowTransient::default()) { return Err("Layout transient survived same-byte reload".into()); }
                for context in [&left, &right] {
                    if app.window_config_generation(context).await.map_err(|error| format!("{error:?}"))?.is_none() { return Err("Layout config was lost during reload".into()); }
                }
                let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
                let mut reopened = Box::new(on_heap(|| artifact_app_laws::new_app_with_registry::<EditorApp<LayoutPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity)).await);
                reopened.bind_instance_id(82).await;
                let restored: Result<_, String> = async {
                    for pack in packs { semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.map_err(|error| format!("{error:?}"))?; }
                    let reopened_left = on_heap(|| scene(&mut reopened, &left, scope.cx())).await?;
                    let reopened_right = on_heap(|| scene(&mut reopened, &right, scope.cx())).await?;
                    Ok((reopened_left, reopened_right))
                }.await;
                artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).map_err(|error| format!("{error:?}"))?;
                let (reopened_left, reopened_right) = restored?;
                if reopened_left.camera_x != left_scene.camera_x || reopened_right.camera_x != right_scene.camera_x { return Err("Layout config changed during restore".into()); }
                let stale = ViewModel { window_id: Some("lost-layout".into()), window_instances: view.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                if addressed_set(&stale, LayoutWindowSet::default()).is_ok() { return Err("Layout accepted stale window identity".into()); }
                let wrong = view.for_window_instance("layout-preview").unwrap();
                let mutation = addressed_set(&wrong, LayoutWindowSet::page_camera("page-1", LayoutCamera::default())).map_err(|error| format!("{error:?}"))?;
                if mutation.window_id() != "layout-preview" { return Err("Layout preview config lost exact identity".into()); }
                if mutation.window_kind_id() != LayoutPreviewWindowConfigOwner::WINDOW_KIND_ID { return Err("Layout preview write left the preview owner".into()); }
                if addressed_set(&wrong, LayoutWindowSet { show_guides: Some(false), ..LayoutWindowSet::default() }).is_ok() { return Err("Layout preview accepted a Blueprint chrome option".into()); }
                Ok(())
            }.await;
            if let Err(error) = &outcome { eprintln!("[TRACE] Layout exact-window runtime failure before close: {error}"); }
            artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
            scope.retire();
            outcome.expect("Layout exact-window runtime law");
        })))
        .expect("spawn Layout window ownership law")
        .join()
        .expect("Layout window ownership law thread");
}

#[test]
fn layout_window_ownership_mutations_match_neutral_fixture_and_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🎭️modes/✏️edit/🪟️windows/📐️blueprint/🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json")).unwrap();
    let base_config: LayoutWindowConfig = semio_framework_pack_json::from_json_str(&fixture["baseConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let base_transient: LayoutWindowTransient = semio_framework_pack_json::from_json_str(&fixture["baseTransient"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let base_preview: LayoutPreviewWindowConfig = semio_framework_pack_json::from_json_str(&fixture["basePreviewConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut states = std::collections::BTreeMap::<String, serde_json::Value>::new();
    for row in fixture["configMutations"].as_array().unwrap() {
        let window = row["windowId"].as_str().unwrap().to_string();
        if row["windowKindId"] == LayoutPreviewWindowConfigOwner::WINDOW_KIND_ID {
            let mutation: LayoutPreviewWindowConfigMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let before: LayoutPreviewWindowConfig = states.get(&window).map_or(base_preview.clone(), |value| semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
            let after = protocol::apply_diff_cold(mutation.diff(&before).diff(), &before).unwrap();
            let restored = mutation.inverse(&before).expect("valid retained mutation inverse fixture").into_iter().fold(after.clone(), |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
            assert_eq!(restored, before);
            assert_eq!(LayoutPreviewWindowConfigMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
            assert_eq!(LayoutPreviewWindowConfigMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
            states.insert(window, serde_json::from_str(&semio_framework_pack_json::to_json_string(&after)).unwrap());
            continue;
        }
        let mutation: LayoutWindowConfigMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let before: LayoutWindowConfig = states.get(&window).map_or(base_config.clone(), |value| semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let after_state = protocol::apply_diff_cold(mutation.diff(&before).diff(), &before).unwrap();
        states.insert(window, serde_json::from_str(&semio_framework_pack_json::to_json_string(&after_state)).unwrap());
        let after = protocol::apply_diff_cold(mutation.diff(&base_config).diff(), &base_config).unwrap();
        let restored = mutation.inverse(&base_config).expect("valid retained mutation inverse fixture").into_iter().fold(after, |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
        assert_eq!(restored, base_config);
        assert_eq!(LayoutWindowConfigMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        use semio_os_kernel::original_receiving::{ReceivingStock, receive_to_completion};
        let binary = mutation.encode_op().unwrap();
        let stock = semio_framework_value::RetainedCloneGrant {
            maximum_items: 1024,
            maximum_copy_bytes: 65_536,
            maximum_capacity_bytes: 65_536,
            maximum_release_bytes: 65_536,
            maximum_depth: 64,
        };
        assert_eq!(LayoutWindowConfigMutation::decode_op(&binary).unwrap(), mutation);
        let received = receive_to_completion::<LayoutWindowConfigMutation>(
            &binary,
            (0, binary.len()),
            ReceivingStock { stock, quantum: semio_framework_value::RetainedCloneGrant { maximum_items: 1, ..stock }, fuel: 1 << 20 },
        );
        assert_eq!(received.unwrap_or_else(|error| panic!("original Layout window config Pack receiving {} ({} bytes): {error:?}", mutation.print_op(), binary.len())), mutation);
    }
    for (window, expected) in fixture["expectedConfigs"].as_object().unwrap() {
        assert_eq!(numeric_tree(&states[window]), numeric_tree(expected), "{window}");
    }
    for row in fixture["absorb"].as_array().unwrap() {
        let mut first: LayoutWindowConfigPatch = semio_framework_pack_json::from_json_str(&row["first"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let second: LayoutWindowConfigPatch = semio_framework_pack_json::from_json_str(&row["second"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let absorbed: LayoutWindowConfigPatch = semio_framework_pack_json::from_json_str(&row["absorbed"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        first.absorb(second);
        assert_eq!(first, absorbed);
    }
    for row in fixture["transientMutations"].as_array().unwrap() {
        let mutation: LayoutWindowTransientMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let after = protocol::apply_diff_cold(mutation.diff(&base_transient).diff(), &base_transient).unwrap();
        let restored = mutation.inverse(&base_transient).expect("valid retained mutation inverse fixture").into_iter().fold(after, |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
        assert_eq!(restored, base_transient);
        assert_eq!(LayoutWindowTransientMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(LayoutWindowTransientMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
    }
}
