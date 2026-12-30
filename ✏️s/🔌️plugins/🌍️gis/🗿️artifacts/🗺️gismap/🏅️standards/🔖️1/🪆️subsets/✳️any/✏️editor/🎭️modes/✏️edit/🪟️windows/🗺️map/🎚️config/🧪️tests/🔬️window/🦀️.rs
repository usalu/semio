use crate::editor::gis2d::modes::edit::windows::map::config::*;
use crate::editor::gis2d::modes::edit::windows::map::config::mutations as map_config_mutations;
use protocol::{ColdMutation, Mutation, OpBinary, OpText};
use semio_framework_test_fixtures::fixture_text;

fn block_on_gis_map_windows<F: std::future::Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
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
fn gis_map_window_ownership_mutations_match_neutral_fixture_and_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json")).unwrap();
    let base: MapWindowConfig = semio_framework_pack_json::from_json_str(&fixture["baseConfig"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut windows = std::collections::BTreeMap::<String, MapWindowConfig>::new();
    for row in fixture["windowInstances"].as_array().unwrap() {
        if row["windowKindId"] == "gis2d-main" {
            windows.insert(row["id"].as_str().unwrap().to_string(), base.clone());
        }
    }
    for row in fixture["mutations"].as_array().unwrap() {
        let id = row["windowId"].as_str().unwrap().to_string();
        let before = windows.get(&id).cloned().unwrap();
        let mutation: MapWindowConfigMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let after = protocol::apply_diff_cold(mutation.diff(&before).diff(), &before).unwrap();
        let restored = mutation.inverse(&before).expect("valid retained mutation inverse fixture").into_iter().fold(after.clone(), |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
        assert_eq!(restored, before);
        assert_eq!(MapWindowConfigMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(MapWindowConfigMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
        windows.insert(id, after);
    }
    for (id, expected) in fixture["expected"].as_object().unwrap() {
        let expected: MapWindowConfig = semio_framework_pack_json::from_json_str(&expected.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(windows.get(id), Some(&expected));
    }
    for row in fixture["undoMutations"].as_array().unwrap() {
        let id = row["windowId"].as_str().unwrap().to_string();
        let before = windows.get(&id).cloned().unwrap();
        let mutation: MapWindowConfigMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        windows.insert(id, protocol::apply_diff_cold(mutation.diff(&before).diff(), &before).unwrap());
    }
    assert!(windows.values().all(|config| config == &base));
    for row in fixture["redoMutations"].as_array().unwrap() {
        let id = row["windowId"].as_str().unwrap().to_string();
        let before = windows.get(&id).cloned().unwrap();
        let mutation: MapWindowConfigMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        windows.insert(id, protocol::apply_diff_cold(mutation.diff(&before).diff(), &before).unwrap());
    }
    for (id, expected) in fixture["expected"].as_object().unwrap() {
        let expected: MapWindowConfig = semio_framework_pack_json::from_json_str(&expected.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(windows.get(id), Some(&expected));
    }
}

#[test]
fn gis_map_window_ownership_runtime_isolates_renders_and_reopens_two_map_windows() {
    std::thread::Builder::new()
        .name("gis-map-window-ownership-law".into())
        .stack_size(256 * 1024 * 1024)
        .spawn(|| block_on_gis_map_windows(async {
            use crate::editor::gis2d::commands::example::set_active_example;
            use crate::editor::gis2d::commands::view::{fit_world, set_camera, set_layer_stroke_scale, set_lod_mode, set_render_mode, set_vector_style, toggle_layer_visibility};
            use crate::editor::gis2d::{create_gis2d_app, Gis2dCommand, Gis2dPlayApp};
            type Gis2dApp = semio_plugin::VcsArtifactApp<EditorApp<Gis2dPlayApp>, GisMapMembers>;
            use semio_plugin::{artifact_app_laws, ActionMeta, App, EditorApp, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner, WindowMeasure};
            use crate::GisMapMembers;

            async fn dispatch(
                app: &mut Gis2dApp,
                command: Gis2dCommand,
                view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<usize, String> {
                let command_id = command.command_id();
                let command_context = match &command { Gis2dCommand::SetActiveExample(payload) => format!("{command_id} exampleId={:?}", payload.example_id), _ => command_id.to_string() };
                let meta = ActionMeta { instance_id: 86, view_state: Some(semio_plugin::artifact_app_laws::receive_view_fixture(view.clone(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock())), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
                semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{command_context} dispatch: {error:?}"))?;
                let receipt = artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{command_context} settlement: {error:?}"))?;
                Box::pin(artifact_app_laws::load_published_documents(app, &receipt.effects, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx)).await.map_err(|error| format!("{command_context} document load: {error:?}; {}", artifact_app_laws::fixture_document_load_diagnostic(&*app, cx)))?;
                Ok(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count())
            }

            fn begin_close_event(cx: &mut semio_framework_job::StepContext<'_>) {
                artifact_app_laws::fixture_end_turn(cx).expect("settle prior fixture event");
                let stock = artifact_app_laws::OriginalFixtureCaller::event_stock();
                if semio_framework_job::testkit::return_budget_is_bound(cx) {
                    let before = semio_framework_job::testkit::return_budget_snapshot(cx);
                    let recipient = cx.original_recipient_identity();
                    artifact_app_laws::fixture_succeed_event_stock(cx, stock).expect("fund the native close event and its live claims");
                    let after = semio_framework_job::testkit::return_budget_snapshot(cx);
                    assert_eq!(cx.original_recipient_identity(), recipient);
                    assert_eq!(after.granted, stock);
                    assert_eq!(after.spent, Default::default());
                    assert_eq!((after.claims, after.held_items, after.held_copy_bytes, after.held_capacity_bytes, after.held_release_bytes, after.held_fuel), (before.claims, before.held_items, before.held_copy_bytes, before.held_capacity_bytes, before.held_release_bytes, before.held_fuel));
                } else {
                    semio_framework_job::testkit::issue_initiating_event(cx, stock).expect("fund the native close event");
                }
            }

            async fn render(app: &mut Gis2dApp, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::TiledMapScene, String> {
                let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app, crate::editor::gis2d::modes::edit::windows::map::GIS2D_PLAY_BODY_COMPOSITE, view, cx).await.map_err(|error| format!("{error:?}"))?;
                artifact_app_laws::decode_fixture_scene(&json).map_err(str::to_string)
            }

            async fn measures(app: &mut Gis2dApp, view: &ViewModel) -> Vec<WindowMeasure> {
                app.window_measures(view).await.remove(view.window_id.as_deref().unwrap_or_default()).unwrap_or_default()
            }

            fn same_window_config(left: &semio_plugin::TiledMapScene, right: &semio_plugin::TiledMapScene) -> bool {
                let same_json = |left: &str, right: &str| {
                    serde_json::from_str::<serde_json::Value>(left).ok() == serde_json::from_str::<serde_json::Value>(right).ok()
                };
                left.camera_json == right.camera_json
                    && left.render_mode == right.render_mode
                    && left.vector_style == right.vector_style
                    && left.lod_mode == right.lod_mode
                    && same_json(&left.layer_visibility_json, &right.layer_visibility_json)
                    && same_json(&left.layer_stroke_scale_json, &right.layer_stroke_scale_json)
            }

            fn select_value(rows: &[WindowMeasure], id: &str) -> Option<String> {
                rows.iter().find_map(|row| match row {
                    WindowMeasure::Select { id: row_id, value, .. } if row_id == id => Some(value.clone()),
                    _ => None,
                })
            }

            fn toggle_value(rows: &[WindowMeasure], id: &str) -> Option<bool> {
                rows.iter().find_map(|row| match row {
                    WindowMeasure::Toggle { id: row_id, pressed, .. } if row_id == id => Some(*pressed),
                    WindowMeasure::Group { children, .. } => toggle_value(children, id),
                    _ => None,
                })
            }

            fn slider_value(rows: &[WindowMeasure], id: &str) -> Option<f64> {
                rows.iter().find_map(|row| match row {
                    WindowMeasure::Slider { id: row_id, value, .. } if row_id == id => Some(*value),
                    WindowMeasure::Group { children, .. } => slider_value(children, id),
                    _ => None,
                })
            }

            let manifest = || App { definition: create_gis2d_app(), examples: Vec::new() };
            let roster = vec![
                ViewWindowInstance { id: "gis-map-left".into(), window_kind_id: MapWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "gis-map-right".into(), window_kind_id: MapWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "gis-map-other".into(), window_kind_id: "other-window".into() },
            ];
            let view = ViewModel { window_instances: roster, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
            let left = view.for_window_instance("gis-map-left").unwrap();
            let right = view.for_window_instance("gis-map-right").unwrap();
            let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
            let mut app = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<Gis2dPlayApp>, GisMapMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
            app.bind_instance_id(86).await;
            let outcome: Result<(), String> = async {
                let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                let publications =
                    dispatch(&mut app, Gis2dCommand::FitWorld(fit_world::FitWorld {}), &left, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::SetRenderMode(set_render_mode::SetRenderMode { value: "vector".into() }), &left, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::SetLodMode(set_lod_mode::SetLodMode { value: "city".into() }), &left, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::SetLayerStrokeScale(set_layer_stroke_scale::SetLayerStrokeScale { layer_id: "positions".into(), value: 2.5 }), &left, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::SetCamera(set_camera::SetCamera { camera_json: r#"{"x":-21,"y":5,"zoom":0.75}"#.into() }), &right, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::SetVectorStyle(set_vector_style::SetVectorStyle { value: "figureGround".into() }), &right, scope.cx()).await?
                    + dispatch(&mut app, Gis2dCommand::ToggleLayerVisibility(toggle_layer_visibility::ToggleLayerVisibility { layer_id: "water".into() }), &right, scope.cx()).await?;
                if publications != 7 { return Err(format!("GIS Map exact-window lane count changed: {publications}")); }
                let document_after_view = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                if document_before.pack != document_after_view.pack || document_before.spr != document_after_view.spr { return Err("GIS Map view commands changed document bytes".into()); }
                let left_render = render(&mut app, &left, scope.cx()).await?;
                let right_render = render(&mut app, &right, scope.cx()).await?;
                let left_strokes: serde_json::Value = serde_json::from_str(&left_render.layer_stroke_scale_json).map_err(|error| error.to_string())?;
                let right_visibility: serde_json::Value = serde_json::from_str(&right_render.layer_visibility_json).map_err(|error| error.to_string())?;
                if left_render.render_mode != "vector"
                    || left_render.lod_mode != "city"
                    || left_strokes["positions"] != 2.5
                    || right_render.vector_style != "figureGround"
                    || right_visibility["water"] != false
                    || left_render.camera_json == right_render.camera_json
                {
                    return Err("GIS Map render did not consume all isolated exact-window fields".into());
                }
                let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json")).map_err(|error| error.to_string())?;
                for case in fixture["utilityCases"].as_array().ok_or("missing utility cases")? {
                    let mut host = view.clone();
                    host.focused_window_id = case["focusedWindowId"].as_str().map(str::to_owned);
                    host.active_utility_id = case["activeUtilityId"].as_str().map(str::to_owned);
                    for (id, utility) in case["utilities"].as_object().ok_or("missing utilities")? {
                        host.active_utility_by_window_id.insert(id.clone(), utility.as_str().map(str::to_owned));
                    }
                    for expected in case["expected"].as_array().ok_or("missing expected windows")? {
                        let id = expected["windowId"].as_str().ok_or("missing window ID")?;
                        let addressed = host.for_window_instance(id).ok_or("missing window instance")?;
                        let scene = render(&mut app, &addressed, scope.cx()).await?;
                        let descriptor: serde_json::Value = serde_json::from_str(&scene.map_descriptor_json).map_err(|error| error.to_string())?;
                        if descriptor["editing"]["tool"] != expected["tool"] || scene.selection_method != expected["selectionMethod"].as_str().ok_or("missing selection method")? {
                            return Err(format!("GIS Map utility leaked across window {id}"));
                        }
                    }
                }
                let left_measures = measures(&mut app, &left).await;
                let right_measures = measures(&mut app, &right).await;
                if select_value(&left_measures, "gis2d-play-window.render-mode").as_deref() != Some("vector")
                    || select_value(&left_measures, "gis2d-play-window.lod-mode").as_deref() != Some("city")
                    || slider_value(&left_measures, "gis2d-play-window.weight.positions") != Some(2.5)
                    || select_value(&right_measures, "gis2d-play-window.vector-style").as_deref() != Some("figureGround")
                    || toggle_value(&right_measures, "gis2d-play-window.layer.water") != Some(false)
                {
                    return Err("GIS Map chrome did not consume isolated exact-window state".into());
                }
                let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                if packs.len() != 2 { return Err(format!("GIS Map persisted {} window packs instead of two", packs.len())); }
                let persisted_payloads = packs
                    .iter()
                    .map(|pack| pack.source.pair().map(|(pack_bytes, spr)| (pack.window_id.clone(), pack.window_kind_id.clone(), pack_bytes.to_vec(), spr.to_vec())).map_err(|error| format!("{error:?}")))
                    .collect::<Result<Vec<_>, _>>()?;
                let persisted_left = artifact_app_laws::capture_fixture_window_config::<MapWindowConfigOwner, _, _>(&mut *app, &left)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "GIS Map left config disappeared before persistence".to_string())?;
                let persisted_right = artifact_app_laws::capture_fixture_window_config::<MapWindowConfigOwner, _, _>(&mut *app, &right)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "GIS Map right config disappeared before persistence".to_string())?;
                dispatch(&mut app, Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: String::new() }), &left, scope.cx()).await?;
                if !app.snapshot().map_err(|error| format!("{error:?}"))?.positions.is_empty() { return Err("GIS Map empty example did not clear the document".into()); }
                dispatch(&mut app, Gis2dCommand::SetCamera(set_camera::SetCamera { camera_json: r#"{"x":999,"y":999,"zoom":9}"#.into() }), &left, scope.cx()).await?;
                let camera_before_example = render(&mut app, &left, scope.cx()).await?.camera_json;
                if dispatch(&mut app, Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: crate::editor::gis2d::commands::example::DEFAULT_EXAMPLE_ID.into() }), &left, scope.cx()).await? != 1 {
                    return Err("GIS Map example did not publish its fitted camera to the exact window".into());
                }
                if app.snapshot().map_err(|error| format!("{error:?}"))?.positions.is_empty() { return Err("GIS Map reuse example did not restore document positions".into()); }
                if render(&mut app, &left, scope.cx()).await?.camera_json == camera_before_example { return Err("GIS Map example camera was not captured by its caller window".into()); }
                let mut reopened = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<Gis2dPlayApp>, GisMapMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                reopened.bind_instance_id(87).await;
                let reopened_outcome: Result<(), String> = async {
                    for pack in packs { semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.map_err(|error| format!("{error:?}"))?; }
                    let reopened_payloads = reopened
                        .window_config_packs()
                        .await
                        .map_err(|error| format!("{error:?}"))?
                        .into_iter()
                        .map(|pack| pack.source.pair().map(|(pack_bytes, spr)| (pack.window_id.clone(), pack.window_kind_id.clone(), pack_bytes.to_vec(), spr.to_vec())).map_err(|error| format!("{error:?}")))
                        .collect::<Result<Vec<_>, _>>()?;
                    let reopened_left_config = artifact_app_laws::capture_fixture_window_config::<MapWindowConfigOwner, _, _>(&mut *reopened, &left)
                        .await
                        .map_err(|error| format!("{error:?}"))?
                        .ok_or_else(|| "GIS Map reopened left config is absent".to_string())?;
                    let reopened_right_config = artifact_app_laws::capture_fixture_window_config::<MapWindowConfigOwner, _, _>(&mut *reopened, &right)
                        .await
                        .map_err(|error| format!("{error:?}"))?
                        .ok_or_else(|| "GIS Map reopened right config is absent".to_string())?;
                    let reopened_left = render(&mut *reopened, &left, scope.cx()).await?;
                    let reopened_right = render(&mut *reopened, &right, scope.cx()).await?;
                    if reopened_payloads != persisted_payloads
                        || reopened_left_config != persisted_left
                        || reopened_right_config != persisted_right
                        || !same_window_config(&reopened_left, &left_render)
                        || !same_window_config(&reopened_right, &right_render)
                    {
                        return Err("GIS Map persisted exact-window config changed during reopen".into());
                    }
                    Ok(())
                }
                .await;
                begin_close_event(scope.cx());
                artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                reopened_outcome?;
                let stale = ViewModel { window_id: Some("gis-map-missing".into()), window_instances: view.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                if addressed(&stale, MapWindowConfigMutation::SetCamera(map_config_mutations::SetCamera { camera_json: "{}".into() })).is_ok() { return Err("GIS Map accepted stale window identity".into()); }
                let wrong = view.for_window_instance("gis-map-other").unwrap();
                if addressed(&wrong, MapWindowConfigMutation::SetCamera(map_config_mutations::SetCamera { camera_json: "{}".into() })).is_ok() { return Err("GIS Map accepted the wrong concrete window kind".into()); }
                Ok(())
            }.await;
            begin_close_event(scope.cx());
            artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
            outcome.expect("GIS Map exact-window runtime law");
        }))
        .expect("spawn GIS Map window ownership law")
        .join()
        .expect("GIS Map window ownership law thread");
}
