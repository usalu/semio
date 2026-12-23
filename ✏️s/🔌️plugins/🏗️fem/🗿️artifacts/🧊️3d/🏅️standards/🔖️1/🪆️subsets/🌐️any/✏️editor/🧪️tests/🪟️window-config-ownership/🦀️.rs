use super::*;
use semio_framework_test_fixtures::fixture_text;

fn retire_original<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut fixture = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    fixture.retire_owned(value, semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
    fixture.finish();
}

fn renderer_camera_command() -> set_camera::SetCamera {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json")).unwrap();
    let gesture = fixture["gestures"].as_array().unwrap().iter().find(|row| row["id"] == "orbit-completes-into-one-setcamera").unwrap();
    let payload = serde_json::json!({ "windowId": fixture["scene"]["windowInstanceId"], "camera": gesture["expect"]["camera"] });
    semio_framework_pack_json::from_json_str(&payload.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native FEM command decodes the renderer gesture envelope")
}

#[test]
fn fem3d_window_config_camera_uses_the_shared_renderer_pose_contract() {
    let command = renderer_camera_command();
    assert_eq!(command.camera, semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom: 1.25, up: None });
    for invalid in [
        serde_json::json!({ "position": [8, -3, 5], "target": [0, 0, 0], "zoom": 1.25 }),
        serde_json::json!({ "camera": { "json": "{}" } }),
        serde_json::json!({ "camera": { "position": [8, -3], "target": [0, 0, 0], "zoom": 1.25 } }),
        serde_json::json!({ "camera": { "position": [8, -3, 5], "target": [0, 0, 0], "zoom": 1.25, "projection": "orthographic" } }),
    ] {
        assert!(semio_framework_pack_json::from_json_str::<set_camera::SetCamera>(&invalid.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).is_err());
    }
}


#[test]
fn fem3d_window_config_document_admission_rejects_window_and_os_fields() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../🧪️tests/🧫️fixtures/🧬️document-admission/🔣️.json")).expect("document admission fixture");
    let row = fixture["cases"].as_array().expect("document cases").iter().find(|row| row["dimension"] == "3d").expect("dimension");
    let base = row["document"].to_string();
    retire_original(semio_framework_pack_json::from_json_str::<semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::Fem3dArtifact>(&base, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("neutral FEM artifact admission"));
    retire_original(semio_framework_pack_json::from_json_str::<Fem3dSnapshot>(&base, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("neutral FEM snapshot admission"));
    for field in row["foreignFields"].as_array().expect("foreign fields") {
        let key = field["key"].as_str().expect("field key");
        let mut candidate = row["document"].clone();
        candidate[key] = field["value"].clone();
        let text = candidate.to_string();
        assert!(semio_framework_pack_json::from_json_str::<semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::Fem3dArtifact>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err(), "artifact admitted {key}");
        assert!(semio_framework_pack_json::from_json_str::<Fem3dSnapshot>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).is_err(), "snapshot admitted {key}");
    }
}

fn block_on_fem_window_ownership<F: std::future::Future>(mut future: std::pin::Pin<Box<F>>) -> F::Output {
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
fn fem3d_window_config_runtime_isolates_same_kind_instances_and_restores_packs() {
    std::thread::Builder::new()
        .name("fem3d-window-ownership-law".into())
        .stack_size(128 * 1024 * 1024)
        .spawn(|| {
            block_on_fem_window_ownership(Box::pin(async {
                use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example;
                use crate::editor::fem3d::commands::set_result_display;
                use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model;
                use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results;
                use semio_plugin::artifact_app_laws;
                use semio_plugin::ActionMeta;
                use semio_plugin::App;
                use semio_plugin::EditorApp;
                use semio_plugin::PluginApp;
                use semio_plugin::VcsArtifactApp;
                use semio_plugin::ViewModel;
                use semio_plugin::ViewWindowInstance;

                fn manifest() -> App {
                    semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::initialize();
                    App { definition: create_fem3d_app(), examples: Vec::new() }
                }

                type WindowPackBytes = std::collections::BTreeMap<(String, String), (Vec<u8>, Vec<u8>)>;

                fn window_pack_bytes(packs: &[semio_plugin::WindowConfigPack]) -> Result<WindowPackBytes, String> {
                    packs.iter().map(|entry| {
                        let (pack, spr) = entry.source.pair().map_err(|error| format!("{error:?}"))?;
                        Ok(((entry.window_id.clone(), entry.window_kind_id.clone()), (pack.to_vec(), spr.to_vec())))
                    }).collect()
                }

                async fn dispatch(app: &mut VcsArtifactApp<EditorApp<Fem3dPlayApp>>, view: &ViewModel, command: Fem3dCommand, expected_windows: usize, cx: &mut semio_plugin::StepContext<'_>) -> Result<artifact_app_laws::TypedOperationFixtureReceipt, String> {
                    let command_id = command.command_id();
                    let view_state = artifact_app_laws::receive_view_fixture(view.clone(), artifact_app_laws::OriginalWorkFixture::stock());
                    let meta = ActionMeta { instance_id: 71, view_state: Some(view_state), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
                    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
                    let dispatch = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, cx);
                    let invoked = Box::pin(dispatch).await.map_err(|error| format!("{error:?}"))?;
                    let mut receipt = Box::pin(artifact_app_laws::settle_registered_typed_operation(app, 71, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut identity, cx)).await.map_err(|error| format!("{command_id}: {error:?}"))?;
                    let actual = receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count();
                    if actual != expected_windows {
                        return Err(format!("expected {expected_windows} FEM window publications, got {actual}"));
                    }
                    let mut effects = invoked.requested_effects;
                    effects.append(&mut receipt.effects);
                    receipt.effects = effects;
                    Ok(receipt)
                }

                let all = ViewModel {
                    window_instances: vec![
                        ViewWindowInstance { id: "model-left".into(), window_kind_id: model::FEM3D_WINDOW_MODEL.into() },
                        ViewWindowInstance { id: "model-right".into(), window_kind_id: model::FEM3D_WINDOW_MODEL.into() },
                        ViewWindowInstance { id: "results-left".into(), window_kind_id: results::FEM3D_WINDOW_RESULTS.into() },
                        ViewWindowInstance { id: "results-right".into(), window_kind_id: results::FEM3D_WINDOW_RESULTS.into() },
                        ViewWindowInstance { id: "foreign".into(), window_kind_id: "fem-panel".into() },
                    ],
                    ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
                };
                let model_left = all.for_window_instance("model-left").expect("model-left");
                let results_left = all.for_window_instance("results-left").expect("results-left");
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut app = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<Fem3dPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                app.bind_instance_id(71).await;
                let outcome: Result<(), String> = Box::pin(async {
                    let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                    let app_before = app.config_pack().await.map_err(|error| format!("{error:?}"))?;
                    dispatch(&mut app, &model_left, Fem3dCommand::SetCamera(renderer_camera_command()), 1, scope.cx()).await?;
                    dispatch(&mut app, &results_left, Fem3dCommand::SetResultDisplay(set_result_display::SetResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: "modal".into(), mode_index: 2, contour_scalar: None, field: None, value: None, window_id: None }), 1, scope.cx()).await?;
                    let document_after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                    let app_after = app.config_pack().await.map_err(|error| format!("{error:?}"))?;
                    if document_before.pack != document_after.pack || document_before.spr != document_after.spr {
                        return Err("FEM window commands changed document bytes".into());
                    }
                    if app_before.pack != app_after.pack || app_before.spr != app_after.spr {
                        return Err("FEM window commands changed app-config bytes".into());
                    }
                    let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                    if packs.len() != 2 || packs.iter().any(|pack| pack.window_id.ends_with("right")) {
                        return Err("FEM window state crossed into a same-kind sibling".into());
                    }
                    let model_state = artifact_app_laws::capture_fixture_window_config::<model::config::Fem3dModelWindowConfigOwner, _, _>(&mut *app, &model_left).await.map_err(|error| format!("{error:?}"))?.ok_or_else(|| "missing exact FEM model state".to_string())?;
                    if model_state.camera != (semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom: 1.25, up: None }) {
                        return Err("FEM model camera did not persist on its exact owner".into());
                    }
                    let rendered = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app, model::FEM3D_BODY_MODEL, &model_left, scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                    let scene = artifact_app_laws::decode_fixture_scene::<semio_plugin::World3dScene>(&rendered).map_err(|error| format!("{error:?}"))?;
                    let echoed = semio_framework_pack_json::from_json_str::<semio_os_kernel::Viewport3dOrbit>(&scene.camera_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("{error:?}"))?;
                    if echoed != model_state.camera { return Err("FEM renderer echo lost the exact window pose".into()); }
                    let result_state = artifact_app_laws::capture_fixture_window_config::<results::config::Fem3dResultsWindowConfigOwner, _, _>(&mut *app, &results_left).await.map_err(|error| format!("{error:?}"))?.ok_or_else(|| "missing exact FEM results state".to_string())?;
                    if result_state.result_source_id.as_deref() != Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap().as_str()) || result_state.result_mode != semio_s_fem_app_surface::ResultMode::Modal || result_state.result_mode_index != 2 {
                        return Err("FEM result display did not persist on its exact owner".into());
                    }
                    let before_example = window_pack_bytes(&packs)?;
                    let reset = dispatch(&mut app, &model_left, Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() }), 0, scope.cx()).await?;
                    let [semio_framework::kernel::Effect::LoadDocument { pack, spr } | semio_framework::kernel::Effect::LoadOperationDocument { pack, spr, .. }] = reset.effects.as_slice() else {
                        return Err("FEM example command did not emit one host-owned document load".into());
                    };
                    semio_plugin::artifact_app_laws::load_document(&mut app, &store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() }, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                    let after_example = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                    let after_example = window_pack_bytes(&after_example)?;
                    if before_example.iter().map(|(window, (pack, _))| (window, pack)).ne(after_example.iter().map(|(window, (pack, _))| (window, pack))) {
                        return Err("FEM example replacement changed exact window preferences".into());
                    }
                    if artifact_app_laws::capture_fixture_window_config::<model::config::Fem3dModelWindowConfigOwner, _, _>(&mut *app, &model_left).await.map_err(|error| format!("{error:?}"))?.as_ref() != Some(&model_state)
                        || artifact_app_laws::capture_fixture_window_config::<results::config::Fem3dResultsWindowConfigOwner, _, _>(&mut *app, &results_left).await.map_err(|error| format!("{error:?}"))?.as_ref() != Some(&result_state) {
                        return Err("FEM window values changed during document reset".into());
                    }
                    let mut reopen_scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                    let mut reopened = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<Fem3dPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                    reopened.bind_instance_id(72).await;
                    let reopened_outcome: Result<(), String> = Box::pin(async {
                        for pack in packs {
                            semio_plugin::restore_fixture_window_config(&mut *reopened, pack, reopen_scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                        }
                        let restored = reopened.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                        if restored.len() != 2 || restored.iter().any(|pack| pack.window_id.ends_with("right")) {
                            return Err("FEM window packs did not restore on exact owners".into());
                        }
                        if window_pack_bytes(&restored)? != before_example {
                            return Err("FEM exact window Pack and SPR bytes changed during reload".into());
                        }
                        if artifact_app_laws::capture_fixture_window_config::<model::config::Fem3dModelWindowConfigOwner, _, _>(&mut *reopened, &model_left).await.map_err(|error| format!("{error:?}"))?.as_ref() != Some(&model_state)
                            || artifact_app_laws::capture_fixture_window_config::<results::config::Fem3dResultsWindowConfigOwner, _, _>(&mut *reopened, &results_left).await.map_err(|error| format!("{error:?}"))?.as_ref() != Some(&result_state) {
                            return Err("FEM window values changed during exact config reload".into());
                        }
                        Ok(())
                    }).await;
                    artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::artifact_app_laws::fixture_mounted_policy(), reopen_scope.cx()).expect("original caller paid app close");
                    reopened_outcome?;
                    let stale = ViewModel { window_id: Some("missing".into()), window_instances: all.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                    if model::config::addressed(&stale, Default::default()).is_ok() {
                        return Err("FEM accepted a stale model window id".into());
                    }
                    let foreign = all.for_window_instance("foreign").expect("foreign");
                    if results::config::addressed(&foreign, Default::default()).is_ok() {
                        return Err("FEM accepted a foreign results window kind".into());
                    }
                    Ok(())
                })
                .await;
                artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::artifact_app_laws::fixture_mounted_policy(), scope.cx()).expect("original caller paid app close");
                outcome.expect("FEM exact-window ownership runtime law");
            }))
        })
        .expect("spawn FEM window ownership law")
        .join()
        .expect("FEM window ownership law thread");
}
