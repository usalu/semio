use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::{
    DRAWING_PLAY_BODY_COMPOSITE,
    config::{DrawingCanvasWindowConfig, DrawingCanvasWindowConfigMutation, DrawingCanvasWindowConfigOwner, DrawingCanvasWindowConfigSet, addressed},
    transient::{DrawingCanvasWindowTransient, DrawingCanvasWindowTransientMutation, DrawingCanvasWindowTransientOwner},
};
use protocol::{ColdMutation, Mutation, OpBinary, OpText};

fn block_on_drawing_windows<F: std::future::Future>(future: F) -> F::Output {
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

#[test]
fn drawing_canvas_window_ownership_runtime_isolates_reloads_and_restores_exact_instances() {
    std::thread::Builder::new()
        .name("drawing-canvas-window-ownership-law".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| block_on_drawing_windows(async {
            use semio_s_artifact_draw_drawing_editor_commands::{add_layer, canvas_viewport, engagement_input, set_camera};
            use semio_s_artifact_draw_drawing::editor_manifest::create_drawing_app;
            use semio_s_artifact_draw_drawing_editor::{DrawingCommand, DrawingPlayApp};
            use semio_plugin::{artifact_app_laws, ActionMeta, App, EditorApp, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

            async fn dispatch(app: &mut VcsArtifactApp<EditorApp<DrawingPlayApp>>, command: DrawingCommand, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<(usize, usize), String> {
                let meta = ActionMeta { instance_id: 91, view_state: Some(view.clone().into()), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
                semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
                let receipt = artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
                Ok((
                    receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count(),
                    receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowTransient).count(),
                ))
            }

            async fn scene(app: &mut VcsArtifactApp<EditorApp<DrawingPlayApp>>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_plugin::Canvas2dScene, String> {
                let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app, DRAWING_PLAY_BODY_COMPOSITE, view, cx).await.map_err(|error| format!("{error:?}"))?;
                artifact_app_laws::decode_fixture_scene(&json).map_err(str::to_string)
            }

            let manifest = || App { definition: create_drawing_app(), examples: Vec::new() };
            let view = ViewModel {
                window_instances: vec![
                    ViewWindowInstance { id: "drawing-left".into(), window_kind_id: DrawingCanvasWindowConfigOwner::WINDOW_KIND_ID.into() },
                    ViewWindowInstance { id: "drawing-right".into(), window_kind_id: DrawingCanvasWindowConfigOwner::WINDOW_KIND_ID.into() },
                    ViewWindowInstance { id: "drawing-properties".into(), window_kind_id: "drawing-properties".into() },
                ],
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            };
            let left = view.for_window_instance("drawing-left").unwrap();
            let right = view.for_window_instance("drawing-right").unwrap();
            let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
            let mut app = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<DrawingPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
            app.bind_instance_id(91).await;
            let outcome: Result<(), String> = async {
                let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                let mut lanes = (0, 0);
                for (context, camera) in [
                    (&left, store::Viewport2d { x: 18.0, y: -9.0, zoom: 2.5 }),
                    (&right, store::Viewport2d { x: -7.0, y: 31.0, zoom: 0.5 }),
                ] {
                    let next = dispatch(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera }), context, scope.cx()).await?;
                    lanes.0 += next.0;
                    lanes.1 += next.1;
                }
                let next = dispatch(&mut app, DrawingCommand::EngagementInput(engagement_input::EngagementInput { value: "Layer A".into() }), &left, scope.cx()).await?;
                lanes.0 += next.0;
                lanes.1 += next.1;
                let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window/🔣️.json")).map_err(|error| error.to_string())?;
                let measurement: semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::transient::DrawingCanvasViewportMeasurement =
                    semio_framework_pack_json::from_json_str(&fixture["nextTransient"]["viewportMeasurement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject)
                        .map_err(|error| error.to_string())?;
                let measure = |sequence, dpr| DrawingCommand::CanvasViewport(canvas_viewport::CanvasViewport {
                    sequence, viewport: Some(canvas_viewport::DrawingCanvasViewportMeasurement { css_width: measurement.css_width, css_height: measurement.css_height, dpr }),
                });
                let withdraw = |sequence| DrawingCommand::CanvasViewport(canvas_viewport::CanvasViewport { sequence, viewport: None });
                for (context, dpr) in [(&left, measurement.dpr), (&right, 1.0)] {
                    let next = dispatch(&mut app, measure(1, dpr), context, scope.cx()).await?;
                    if next != (0, 1) { return Err(format!("Viewport measurement changed unexpected lanes: {next:?}")); }
                    lanes.1 += next.1;
                }
                let duplicate = dispatch(&mut app, measure(1, measurement.dpr), &left, scope.cx()).await?;
                if duplicate != (0, 0) { return Err("Duplicate viewport measurement wrote a new lane".into()); }
                if lanes != (2, 3) { return Err(format!("Drawing exact-window lane count changed: {lanes:?}")); }
                let left_scene = scene(&mut app, &left, scope.cx()).await?;
                let right_scene = scene(&mut app, &right, scope.cx()).await?;
                if left_scene.framing.is_some() || right_scene.framing.is_some() { return Err("Stored navigation requested another initial fit".into()); }
                if (left_scene.camera_x, left_scene.camera_y, left_scene.zoom) != (18.0, -9.0, 2.5)
                    || (right_scene.camera_x, right_scene.camera_y, right_scene.zoom) != (-7.0, 31.0, 0.5)
                {
                    return Err("Drawing camera crossed exact Canvas window partitions".into());
                }
                let transient = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Drawing Canvas transient owner missing")?;
                if transient.get::<DrawingCanvasWindowTransientOwner>().map(|value| value.engagement_input.as_str()) != Some("Layer A") {
                    return Err("Drawing engagement input did not reach the exact Canvas transient".into());
                }
                let attachment_generation = transient.document_generation();
                let left_measurement = transient.get::<DrawingCanvasWindowTransientOwner>().and_then(|state| state.viewport_measurement);
                let right_measurement = app.window_transient_snapshot(&right).map_err(|error| format!("{error:?}"))?
                    .and_then(|owner| owner.get::<DrawingCanvasWindowTransientOwner>().and_then(|state| state.viewport_measurement));
                if left_measurement != Some(measurement) || right_measurement.map(|value| value.dpr) != Some(1.0) {
                    return Err("Draw viewport measurement crossed exact Canvas window partitions".into());
                }
                let document_after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                if document_before.pack != document_after.pack || document_before.spr != document_after.spr { return Err("Drawing window publication changed document bytes".into()); }
                dispatch(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &left, scope.cx()).await?;
                let edited = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                if edited.pack == document_after.pack && edited.spr == document_after.spr {
                    return Err("The viewport attachment fixture did not create an artifact revision".into());
                }
                let after_edit = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Drawing Canvas transient missing after edit")?;
                if after_edit.document_generation() != attachment_generation
                    || after_edit.get::<DrawingCanvasWindowTransientOwner>().and_then(|state| state.viewport_measurement) != Some(measurement) {
                    return Err("An ordinary artifact edit lost the current pane viewport measurement".into());
                }
                if dispatch(&mut app, withdraw(3), &left, scope.cx()).await? != (0, 1) { return Err("Viewport withdrawal did not write the transient lane".into()); }
                if dispatch(&mut app, measure(2, measurement.dpr), &left, scope.cx()).await? != (0, 0) { return Err("An older report restored a withdrawn viewport".into()); }
                let withdrawn = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Missing withdrawn viewport owner")?;
                if withdrawn.document_generation() != attachment_generation || withdrawn.get::<DrawingCanvasWindowTransientOwner>().and_then(|state| state.viewport_measurement).is_some() { return Err("Withdrawal changed its attachment or kept a viewport".into()); }
                if dispatch(&mut app, measure(4, measurement.dpr), &left, scope.cx()).await? != (0, 1) { return Err("New viewport was not restored".into()); }
                if dispatch(&mut app, withdraw(3), &left, scope.cx()).await? != (0, 0) { return Err("An older withdrawal removed a newer viewport".into()); }
                if dispatch(&mut app, measure(5, measurement.dpr), &left, scope.cx()).await? != (0, 1) { return Err("An equal newer measurement did not advance its fence".into()); }
                if dispatch(&mut app, withdraw(5), &left, scope.cx()).await? != (0, 0) { return Err("A duplicate sequence changed the viewport".into()); }
                if dispatch(&mut app, withdraw(6), &left, scope.cx()).await? != (0, 1) { return Err("A newer withdrawal did not clear the viewport".into()); }
                if dispatch(&mut app, withdraw(7), &left, scope.cx()).await? != (0, 1) { return Err("An equal newer withdrawal did not advance its fence".into()); }
                if dispatch(&mut app, withdraw(7), &left, scope.cx()).await? != (0, 0) { return Err("A duplicate withdrawal wrote a new lane".into()); }
                let right_after = app.window_transient_snapshot(&right).map_err(|error| format!("{error:?}"))?.and_then(|owner| owner.get::<DrawingCanvasWindowTransientOwner>().and_then(|state| state.viewport_measurement));
                if right_after.map(|value| value.dpr) != Some(1.0) { return Err("Withdrawal touched a different Canvas pane".into()); }
                let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                semio_plugin::artifact_app_laws::load_document(&mut app, &document_before, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                let cleared = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("Drawing Canvas transient owner missing after reload")?;
                if cleared.get::<DrawingCanvasWindowTransientOwner>() != Some(&DrawingCanvasWindowTransient::default()) { return Err("Drawing Canvas transient survived same-byte reload".into()); }
                for context in [&left, &right] {
                    if app.window_config_generation(context).await.map_err(|error| format!("{error:?}"))?.is_none() { return Err("Drawing Canvas config was lost during reload".into()); }
                }
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut reopened = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<DrawingPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                reopened.bind_instance_id(92).await;
                for pack in packs { semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.map_err(|error| format!("{error:?}"))?; }
                let reopened_left = scene(&mut reopened, &left, scope.cx()).await?;
                let reopened_right = scene(&mut reopened, &right, scope.cx()).await?;
                artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                if reopened_left.framing.is_some() || reopened_right.framing.is_some() { return Err("Restored navigation requested another fit".into()); }
                if reopened_left.camera_x != left_scene.camera_x || reopened_right.camera_x != right_scene.camera_x { return Err("Drawing Canvas config changed during restore".into()); }
                let stale = ViewModel { window_id: Some("lost-drawing".into()), window_instances: view.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                if addressed(&stale, DrawingCanvasWindowConfig::default()).is_ok() { return Err("Drawing accepted stale window identity".into()); }
                let wrong = view.for_window_instance("drawing-properties").unwrap();
                if addressed(&wrong, DrawingCanvasWindowConfig::default()).is_ok() { return Err("Drawing accepted a non-Canvas window identity".into()); }
                for view in [&stale, &wrong] {
                    if semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::transient::addressed(view, DrawingCanvasWindowTransient::default()).is_ok() {
                        return Err("Drawing viewport lane accepted an absent or wrong-kind pane".into());
                    }
                }
                Ok(())
            }
            .await;
            if let Err(error) = &outcome { eprintln!("[TRACE] Drawing exact-window runtime failure before close: {error}"); }
            artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
            outcome.expect("Drawing exact-window runtime law");
        }))
        .expect("spawn Drawing window ownership law")
        .join()
        .expect("Drawing window ownership law thread");
}

#[test]
fn drawing_canvas_window_ownership_matches_neutral_fixture_and_codecs() {
    use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window/🔣️.json")).unwrap();
    let base_config: DrawingCanvasWindowConfig = semio_framework_pack_json::from_json_str(&fixture["baseConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let next_config: DrawingCanvasWindowConfig = semio_framework_pack_json::from_json_str(&fixture["nextConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let config_mutation: DrawingCanvasWindowConfigMutation = semio_framework_pack_json::from_json_str(&fixture["configMutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let after = protocol::apply_diff_cold(config_mutation.diff(&base_config).diff(), &base_config).unwrap();
    assert_eq!(after, next_config);
    let restored = config_mutation.inverse(&base_config).expect("valid retained mutation inverse fixture").into_iter().fold(after, |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
    assert_eq!(restored, base_config);
    assert_eq!(DrawingCanvasWindowConfig::parse_dsl(&base_config.print_dsl()).unwrap(), base_config);
    assert_eq!(DrawingCanvasWindowConfig::decode_pack(&base_config.encode_pack()).unwrap(), base_config);
    assert_eq!(DrawingCanvasWindowConfigMutation::parse_op(&config_mutation.print_op()).unwrap(), config_mutation);
    let binary = config_mutation.encode_op().unwrap();
    let decoded = store::pack_rt::renormalize_whole_number_floats(store::pack_rt::decode_pack_value(&binary).unwrap());
    assert_eq!(<DrawingCanvasWindowConfigMutation as semio_framework_value::FromValue>::from_value(decoded).unwrap(), config_mutation);
    assert_eq!(DrawingCanvasWindowConfigMutation::decode_op(&binary).unwrap(), config_mutation);
    assert!(<DrawingCanvasWindowConfigOwner as semio_plugin::WindowConfigOwner>::native_pair_demands().is_ok());

    let base_transient: DrawingCanvasWindowTransient = semio_framework_pack_json::from_json_str(&fixture["baseTransient"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let next_transient: DrawingCanvasWindowTransient = semio_framework_pack_json::from_json_str(&fixture["nextTransient"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let transient_mutation: DrawingCanvasWindowTransientMutation = semio_framework_pack_json::from_json_str(&fixture["transientMutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let after = protocol::apply_diff_cold(transient_mutation.diff(&base_transient).diff(), &base_transient).unwrap();
    assert_eq!(after, next_transient);
    let restored = transient_mutation.inverse(&base_transient).expect("valid retained mutation inverse fixture").into_iter().fold(after, |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
    assert_eq!(restored, base_transient);
    assert_eq!(DrawingCanvasWindowTransient::parse_dsl(&base_transient.print_dsl()).unwrap(), base_transient);
    assert_eq!(DrawingCanvasWindowTransient::decode_pack(&base_transient.encode_pack()).unwrap(), base_transient);
    assert_eq!(DrawingCanvasWindowTransientMutation::parse_op(&transient_mutation.print_op()).unwrap(), transient_mutation);
    assert_eq!(DrawingCanvasWindowTransientMutation::decode_op(&transient_mutation.encode_op().unwrap()).unwrap(), transient_mutation);
}

/// ⚖️ The canvas configuration's concrete inverse sums to exactly the negative of its sparse diff, and `between` is its state delta.
#[semio_framework_async_macros::async_test]
async fn config_inverse_sums_to_the_negative_diff() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window/🔣️.json")).unwrap();
    let base_config: DrawingCanvasWindowConfig = semio_framework_pack_json::from_json_str(&fixture["baseConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let next_config: DrawingCanvasWindowConfig = semio_framework_pack_json::from_json_str(&fixture["nextConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let config_mutation: DrawingCanvasWindowConfigMutation = semio_framework_pack_json::from_json_str(&fixture["configMutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&config_mutation, &base_config).await;
}

/// 🧾️ The newtype payload keeps the externally visible `{"kind":"set","viewport":..,"framed":..,..}` flat.
#[test]
fn set_mutation_wire_is_the_flat_tagged_record() {
    use semio_framework_value::{FromValue, ToValue};
    let mutation = DrawingCanvasWindowConfigMutation::Set(DrawingCanvasWindowConfigSet { viewport: store::Viewport2d { x: 1.5, y: -2.0, zoom: 3.0 }, framed: true, snap_to_objects: false, snap_to_grid: true, corner_radius: 12.0, polygon_sides: 6.0, star_points: 5.0, star_inner_ratio: 0.5, arc_sweep: 270.0, spiral_turns: 3.0, brush_size: 12.0, brush_smoothing: 0.5, brush_thinning: 0.5, brush_thinning_restore: 0.5, eraser_size: 20.0, keep_tool_active: false, grid_visible: true, grid_spacing: 2.5, rulers_visible: false, fit_scope: "drawing".into(), fit_sequence: 4 });
    let expected: semio_framework_value::DslValue = semio_plugin::dsl_value!({ "kind": "set", "viewport": { "x": 1.5, "y": -2.0, "zoom": 3.0 }, "framed": true, "snapToObjects": false, "snapToGrid": true, "cornerRadius": 12.0, "polygonSides": 6.0, "starPoints": 5.0, "starInnerRatio": 0.5, "arcSweep": 270.0, "spiralTurns": 3.0, "brushSize": 12.0, "brushSmoothing": 0.5, "brushThinning": 0.5, "brushThinningRestore": 0.5, "eraserSize": 20.0, "keepToolActive": false, "gridVisible": true, "gridSpacing": 2.5, "rulersVisible": false, "fitScope": "drawing", "fitSequence": 4_u64 });
    assert_eq!(mutation.to_value(), expected);
    assert_eq!(DrawingCanvasWindowConfigMutation::from_value(expected).expect("flat tagged set decodes"), mutation);
}

#[test]
fn speed_thinning_switches_off_and_back_to_the_last_chosen_strength() {
    let off = DrawingCanvasWindowConfig::default().with_tool_switch("brushThinning", false).unwrap();
    assert_eq!(off.brush_options().thinning, 0.0);
    assert_eq!(off.with_tool_switch("brushThinning", true).unwrap().brush_options().thinning, DrawingCanvasWindowConfig::default().brush_thinning);
    assert!(DrawingCanvasWindowConfig::default().with_tool_switch("brushSize", false).is_none());
    let chosen = DrawingCanvasWindowConfig::default().with_tool_option("brushThinning", 0.8).unwrap();
    let restored = chosen.with_tool_switch("brushThinning", false).unwrap().with_tool_switch("brushThinning", false).unwrap().with_tool_switch("brushThinning", true).unwrap();
    assert_eq!(restored.brush_options().thinning, 0.8);
}
