use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::*;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config as report_config;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfig;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfigMutation;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze::windows::report::config::RemodelingReportWindowConfigOwner;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config as frames_config;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfigMutation;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfigOwner;
use protocol::{ColdMutation, Mutation, MutationDiff, OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

#[test]
fn remodel_window_owners_declare_disposer_birth() {
    fn check<O: semio_plugin::WindowConfigOwner>() {
        let declared = O::store_disposer_birth().expect("window disposer birth");
        let expected = semio_plugin::bounded_window_config_store_disposer_birth::<O>().unwrap();
        assert_eq!(declared.capacity_bytes, expected.capacity_bytes);
        assert_eq!(declared.depth, expected.depth);
        let declared_pair = O::native_pair_demands().expect("window native Pack receiver");
        assert!(declared_pair.capacity_bytes > 0);
        assert!(declared_pair.depth > 0);
    }
    check::<RemodelingModelWindowConfigOwner>();
    check::<RemodelingFramesWindowConfigOwner>();
    check::<RemodelingReportWindowConfigOwner>();
}

fn block_on_remodel_windows<F: std::future::Future>(future: F) -> F::Output {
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

fn assert_config_codecs<S, M>(base: &S, mutation: &M)
where
    S: ArtifactDsl + ArtifactPack + Clone + std::fmt::Debug + PartialEq,
    M: Mutation<S> + ColdMutation<S> + OpText + OpBinary + Clone + std::fmt::Debug + PartialEq,
    M::Diff: MutationDiff<S>,
    M::ReferenceDiff: protocol::ColdDiffAlgebra<S>,
{
    let after = protocol::apply_diff_cold(mutation.diff(base).diff(), base).unwrap();
    let restored = mutation.inverse(base).expect("valid retained mutation inverse fixture").into_iter().fold(after.clone(), |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).unwrap());
    assert_eq!(restored, *base);
    assert_eq!(M::parse_op(&mutation.print_op()).unwrap(), *mutation);
    assert_eq!(M::decode_op(&mutation.encode_op().unwrap()).unwrap(), *mutation);
    assert_eq!(S::parse_dsl(&after.print_dsl()).unwrap(), after);
    assert_eq!(S::decode_pack(&after.encode_pack()).unwrap(), after);
}

#[test]
fn remodel_window_ownership_mutations_match_neutral_fixture_and_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️window-ownership/🔣️.json")).unwrap();
    let model_base: RemodelingModelWindowConfig = semio_framework_pack_json::from_json_str(&fixture["base"]["model"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let frames_base: RemodelingFramesWindowConfig = semio_framework_pack_json::from_json_str(&fixture["base"]["frames"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let report_base: RemodelingReportWindowConfig = semio_framework_pack_json::from_json_str(&fixture["base"]["report"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture["mutations"].as_array().unwrap() {
        match row["owner"].as_str().unwrap() {
            "model" => assert_config_codecs(&model_base, &semio_framework_pack_json::from_json_str::<RemodelingModelWindowConfigMutation>(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),
            "frames" => assert_config_codecs(&frames_base, &semio_framework_pack_json::from_json_str::<RemodelingFramesWindowConfigMutation>(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),
            "report" => assert_config_codecs(&report_base, &semio_framework_pack_json::from_json_str::<RemodelingReportWindowConfigMutation>(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),
            owner => panic!("unknown fixture owner {owner}"),
        }
    }
}

#[test]
fn remodel_window_ownership_runtime_isolates_renders_and_reopens_six_windows() {
    std::thread::Builder::new()
        .name("remodel-window-ownership-law".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| block_on_remodel_windows(async {
            use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frame_payload;
            use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_camera;
            use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_frame_cursor;
            use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_layer_visibility;
            use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_report_table;
            use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze;
            use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture;
            use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model;
            use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::create_remodeling_app;
            use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
            use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingPlayApp;
            use semio_plugin::{artifact_app_laws, ActionMeta, App, EditorApp, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

            async fn dispatch(app: &mut VcsArtifactApp<EditorApp<RemodelingPlayApp>>, command: RemodelingCommand, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<usize, String> {
                let command_id = command.command_id();
                let meta = ActionMeta { instance_id: 88, view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
                semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{command_id}: {error:?}"))?;
                let receipt = artifact_app_laws::settle_registered_typed_operation(app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{command_id}: {error:?}"))?;
                Ok(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count())
            }

            async fn render(app: &mut VcsArtifactApp<EditorApp<RemodelingPlayApp>>, body: &str, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<String, String> {
                artifact_app_laws::render_registered_fixture_app(app, body, view, cx).await.map_err(|error| format!("{error:?}"))
            }

            async fn model_scene(app: &mut VcsArtifactApp<EditorApp<RemodelingPlayApp>>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_plugin::World3dScene, String> {
                artifact_app_laws::decode_fixture_scene_with_lanes(&render(app, model::windows::model::REMODELING_PLAY_BODY_MAIN, view, cx).await?).map_err(str::to_string)
            }

            async fn frames_scene(app: &mut VcsArtifactApp<EditorApp<RemodelingPlayApp>>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_plugin::Canvas2dScene, String> {
                artifact_app_laws::decode_fixture_scene_with_lanes(&render(app, capture::windows::frames::REMODELING_PLAY_BODY_FRAMES, view, cx).await?).map_err(str::to_string)
            }

            async fn report_scene(app: &mut VcsArtifactApp<EditorApp<RemodelingPlayApp>>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_plugin::TableScene, String> {
                artifact_app_laws::decode_fixture_scene_with_lanes(&render(app, analyze::windows::report::REMODELING_PLAY_BODY_REPORT, view, cx).await?).map_err(str::to_string)
            }

            let manifest = || App { definition: create_remodeling_app(), examples: Vec::new() };
            let roster = vec![
                ViewWindowInstance { id: "remodel-model-left".into(), window_kind_id: RemodelingModelWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-model-right".into(), window_kind_id: RemodelingModelWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-frames-left".into(), window_kind_id: RemodelingFramesWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-frames-right".into(), window_kind_id: RemodelingFramesWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-report-left".into(), window_kind_id: RemodelingReportWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-report-right".into(), window_kind_id: RemodelingReportWindowConfigOwner::WINDOW_KIND_ID.into() },
                ViewWindowInstance { id: "remodel-other".into(), window_kind_id: "other-window".into() },
            ];
            let view = ViewModel { window_instances: roster, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
            let model_left = view.for_window_instance("remodel-model-left").unwrap();
            let model_right = view.for_window_instance("remodel-model-right").unwrap();
            let frames_left = view.for_window_instance("remodel-frames-left").unwrap();
            let frames_right = view.for_window_instance("remodel-frames-right").unwrap();
            let report_left = view.for_window_instance("remodel-report-left").unwrap();
            let report_right = view.for_window_instance("remodel-report-right").unwrap();
            let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
            let mut app = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<RemodelingPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
            app.bind_instance_id(88).await;
            let outcome: Result<(), String> = async {
                let payload = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_data_url(8, 8, 2).await;
                dispatch(&mut app, RemodelingCommand::ImportFramePayload(import_frame_payload::ImportFramePayload { payload, name: "left.png".into(), index: 0, total: 1 }), &frames_left, scope.cx()).await?;
                let stream_id = app.snapshot().map_err(|error| format!("{error:?}"))?.streams.first().ok_or("Remodel fixture stream was not admitted")?.id.clone();
                let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                let publications =
                    dispatch(&mut app, RemodelingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport3dOrbit { position: [12.0, -8.0, 4.0], target: [1.0, 2.0, 3.0], zoom: 1.25, up: None } }), &model_left, scope.cx()).await?
                    + dispatch(&mut app, RemodelingCommand::SetLayerVisibility(set_layer_visibility::SetLayerVisibility { layer: "mesh".into(), visible: false }), &model_right, scope.cx()).await?
                    + dispatch(&mut app, RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some(stream_id), frame_index: 0 }), &frames_left, scope.cx()).await?
                    + dispatch(&mut app, RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some("missing-stream".into()), frame_index: 9 }), &frames_right, scope.cx()).await?
                    + dispatch(&mut app, RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: "cameras".into() }), &report_left, scope.cx()).await?
                    + dispatch(&mut app, RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: "gcps".into() }), &report_right, scope.cx()).await?;
                if publications != 6 { return Err(format!("Remodel exact-window lane count changed: {publications}")); }
                let measures = serde_json::to_value(app.window_measures(&view).await).map_err(|error| format!("{error:?}"))?;
                if measures["remodel-frames-left"][1]["value"] != 0.0 || measures["remodel-frames-right"][1]["value"] != 0.0 || measures["remodel-frames-right"][0]["value"] != measures["remodel-frames-left"][0]["value"] || measures["remodel-report-left"][0]["value"] != "cameras" || measures["remodel-report-right"][0]["value"] != "gcps" { return Err(format!("Remodel window measures did not retain distinct instance configs: {measures}")); }
                let document_after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                if document_before.pack != document_after.pack || document_before.spr != document_after.spr { return Err("Remodel window commands changed document bytes".into()); }
                let stored_model_left = artifact_app_laws::capture_fixture_window_config::<RemodelingModelWindowConfigOwner, _, _>(&mut *app, &model_left)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "Remodel left Model config disappeared before render".to_string())?;
                let stored_model_right = artifact_app_laws::capture_fixture_window_config::<RemodelingModelWindowConfigOwner, _, _>(&mut *app, &model_right)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "Remodel right Model config disappeared before render".to_string())?;
                let expected_left_camera = store::Viewport3dOrbit { position: [12.0, -8.0, 4.0], target: [1.0, 2.0, 3.0], zoom: 1.25, up: None };
                if stored_model_left.camera != expected_left_camera || !stored_model_left.layers.mesh {
                    return Err(format!("Remodel left Model store did not retain its isolated camera/layers: {stored_model_left:?}"));
                }
                if stored_model_right.camera != RemodelingModelWindowConfig::default().camera || stored_model_right.layers.mesh {
                    return Err(format!("Remodel right Model store did not retain its isolated camera/layers: {stored_model_right:?}"));
                }
                let stored_frames_left = artifact_app_laws::capture_fixture_window_config::<RemodelingFramesWindowConfigOwner, _, _>(&mut *app, &frames_left)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "Remodel left Frames config disappeared before render".to_string())?;
                let stored_frames_right = artifact_app_laws::capture_fixture_window_config::<RemodelingFramesWindowConfigOwner, _, _>(&mut *app, &frames_right)
                    .await
                    .map_err(|error| format!("{error:?}"))?
                    .ok_or_else(|| "Remodel right Frames config disappeared before render".to_string())?;
                if stored_frames_left.frame_cursor.frame_index != 0 || stored_frames_right.frame_cursor.frame_index != 9 || stored_frames_right.frame_cursor.stream_id.as_deref() != Some("missing-stream") {
                    return Err(format!("Remodel Frames stores did not retain their isolated cursors: {stored_frames_left:?} {stored_frames_right:?}"));
                }
                let left_model = model_scene(&mut app, &model_left, scope.cx()).await?;
                let right_model = model_scene(&mut app, &model_right, scope.cx()).await?;
                let left_frames = frames_scene(&mut app, &frames_left, scope.cx()).await?;
                let right_frames = frames_scene(&mut app, &frames_right, scope.cx()).await?;
                let left_report = report_scene(&mut app, &report_left, scope.cx()).await?;
                let right_report = report_scene(&mut app, &report_right, scope.cx()).await?;
                let left_camera: store::Viewport3dOrbit = semio_framework_pack_json::from_json_str(&left_model.camera_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("{error:?}"))?;
                if left_model == right_model { return Err("Remodel Model rendered identical scenes for two isolated window configs".into()); }
                if left_camera != expected_left_camera {
                    return Err(format!("Remodel Model rendered the wrong left camera: {left_camera:?}"));
                }
                if right_model.instances_json != "[]" { return Err(format!("Remodel Model rendered a mesh instance hidden by the right config: {}", right_model.instances_json)); }
                if !left_frames.layers_json.contains("data:image/png;base64") || right_frames != left_frames { return Err("Remodel Frames windows did not show the picture selected anywhere".into()); }
                if !left_report.columns_json.contains("RMS (px)") || !right_report.columns_json.contains("Observations") { return Err("Remodel Report render did not consume isolated table selection".into()); }
                let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                if packs.len() != 6 { return Err(format!("Remodel persisted {} exact window packs instead of six", packs.len())); }
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut reopened = Box::new(artifact_app_laws::new_app_with_registry::<EditorApp<RemodelingPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                reopened.bind_instance_id(89).await;
                let reopened_outcome: Result<_, String> = async {
                    semio_plugin::artifact_app_laws::load_document(&mut reopened, &document_before, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                    for pack in packs { semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.map_err(|error| format!("{error:?}"))?; }
                    let reopened_model_left = model_scene(&mut reopened, &model_left, scope.cx()).await?;
                    let reopened_model_right = model_scene(&mut reopened, &model_right, scope.cx()).await?;
                    let reopened_frames_left = frames_scene(&mut reopened, &frames_left, scope.cx()).await?;
                    let reopened_frames_right = frames_scene(&mut reopened, &frames_right, scope.cx()).await?;
                    let reopened_report_left = report_scene(&mut reopened, &report_left, scope.cx()).await?;
                    let reopened_report_right = report_scene(&mut reopened, &report_right, scope.cx()).await?;
                    Ok((reopened_model_left, reopened_model_right, reopened_frames_left, reopened_frames_right, reopened_report_left, reopened_report_right))
                }.await;
                artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).unwrap_or_else(|close_failure| match &reopened_outcome {
                    Err(primary) => panic!("Remodel reopen failure: {primary}; original caller paid close failed: {close_failure:?}"),
                    Ok(_) => panic!("Remodel reopened app original caller paid close failed: {close_failure:?}"),
                });
                let (reopened_model_left, reopened_model_right, reopened_frames_left, reopened_frames_right, reopened_report_left, reopened_report_right) = reopened_outcome?;
                if reopened_model_left != left_model || reopened_model_right != right_model || reopened_frames_left != left_frames || reopened_frames_right.layers_json != "[]" || reopened_report_left != left_report || reopened_report_right != right_report {
                    return Err("Remodel exact window configuration changed during reopen".into());
                }
                let stale = ViewModel { window_id: Some("remodel-missing".into()), window_instances: view.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                if addressed_camera(&stale, RemodelingModelWindowConfig::default().camera).is_ok() { return Err("Remodel Model owner accepted stale window identity".into()); }
                if frames_config::addressed(&report_left, RemodelingFramesWindowConfig::default()).is_ok() { return Err("Remodel Frames owner accepted Report window identity".into()); }
                if report_config::addressed(&model_left, RemodelingReportWindowConfig::default()).is_ok() { return Err("Remodel Report owner accepted Model window identity".into()); }
                Ok(())
            }.await;
            if let Err(error) = &outcome { eprintln!("[TRACE] Remodel exact-window runtime failure before close: {error}"); }
            artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
            outcome.expect("Remodel exact-window runtime law");
        }))
        .expect("spawn Remodel window ownership law")
        .join()
        .expect("Remodel window ownership law thread");
}
