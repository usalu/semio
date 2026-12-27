use semio_framework_test_fixtures::fixture_path;

extern crate semio_os_kernel as protocol;
use semio_s_artifact_cad_cad_modes::windows::config::*;
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_s_artifact_cad_cad_config::{CadConfig, cad_sun_config_to_world};
use semio_s_artifact_cad_cad_kit::{CadPlayRuntime, cad_runtime_from};
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_plugin::{ConfigView, Fault, ViewModel};
use std::collections::HashMap;
use semio_s_artifact_cad_cad_config::{CadDislocateOptions, CadSunConfig};
use semio_s_artifact_cad_cad_modes::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_model::snapshot::CadCamera;
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{ColdMutation, Mutation, OpBinary, OpText};

fn block_on_cad_window_ownership<F: std::future::Future>(future: F) -> F::Output {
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
fn cad_document_contract_world_window_config_matches_neutral_fixture_and_codecs() {
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../🪟️windows/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json")).expect("../../🪟️windows/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json").leak()).expect("CAD world-window fixture");
    let base: CadWorldWindowConfig = semio_framework_pack_json::from_json_str(&fixture["valid"][0].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("neutral config");
    assert_eq!(base, CadWorldWindowConfig::default());
    let mut next = base.clone();
    next.camera.zoom = fixture["patchedZoom"].as_f64().expect("patched zoom");
    let mutation = CadWorldWindowConfigMutation::Set(CadWorldWindowConfigSet { config: Box::new(next.clone()) });
    let expected = serde_json::json!({ "Set": { "config": serde_json::Value::from(&semio_framework_value::ToValue::to_value(&next)) } });
    assert_eq!(serde_json::Value::from(&semio_framework_value::ToValue::to_value(&mutation)), expected, "set-mutation wire stays the externally tagged `{{Set:{{config}}}}` form");
    assert_eq!(<CadWorldWindowConfigMutation as semio_framework_value::FromValue>::from_value(expected.into()).expect("neutral wire decodes"), mutation);
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("window config diff");
    assert_eq!(after, next);
    let restored = mutation.inverse(&base).expect("valid retained mutation inverse fixture").into_iter().fold(after, |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).expect("window config inverse"));
    assert_eq!(restored, base);
    assert_eq!(CadWorldWindowConfigMutation::parse_op(&mutation.print_op()).expect("text mutation"), mutation);
    let persisted = mutation.encode_op().expect("binary mutation");
    let prefix: Vec<u8> = serde_json::from_value(fixture["nativeReopen"]["persistedOperationPrefix"].clone()).expect("persisted operation prefix");
    assert!(persisted.starts_with(&prefix));
    assert_eq!(CadWorldWindowConfigMutation::decode_op(&persisted).expect("decoded mutation"), mutation);
    use semio_plugin::WindowConfigOwner;
    use semio_os_kernel::os_store::ArtifactPreparedOperationSource;
    let wire = shape::config::CadShapeWindowConfigOwner::native_operation_wire();
    let Some(ArtifactPreparedOperationSource::Pack { tag, .. }) = wire.source(&mutation) else {
        panic!("the retained publisher must use the persisted ordinal Pack operation");
    };
    assert_eq!(tag, u64::from(prefix[1]));
    let text = pack::snapshot::ArtifactDsl::print_dsl(&next);
    assert_eq!(<CadWorldWindowConfig as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("window config text"), next);
    let bytes = pack::snapshot::ArtifactPack::encode_pack(&next);
    assert_eq!(<CadWorldWindowConfig as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("window config pack"), next);
}

#[test]
fn cad_world_window_native_reopen_fits_the_mounted_header_budget_for_every_kind() {
    use semio_plugin::WindowConfigOwner;

    fn native_owner<O: WindowConfigOwner<State = CadWorldWindowConfig, Mutation = CadWorldWindowConfigMutation>>(maximum_copy_bytes: usize) -> &'static str {
        let demand = O::native_pair_demands().expect("registered CAD window needs an original Pack receiver");
        assert!(demand.copy_bytes > 0 && demand.copy_bytes <= maximum_copy_bytes, "{}: {demand:?}", O::WINDOW_KIND_ID);
        assert!(O::native_operation_wire().original_receiving.is_some(), "{}: no saved operation receiver", O::WINDOW_KIND_ID);
        O::WINDOW_KIND_ID
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔬️contract/🪪️document/🔣️.json")).expect("CAD world-window fixture");
    let maximum_copy_bytes = fixture["nativeReopen"]["maximumHeaderCopyBytes"].as_u64().unwrap() as usize;
    let owners = [
        native_owner::<shape::config::CadShapeWindowConfigOwner>(maximum_copy_bytes),
        native_owner::<building::config::CadBuildingWindowConfigOwner>(maximum_copy_bytes),
        native_owner::<energy::config::CadEnergyWindowConfigOwner>(maximum_copy_bytes),
        native_owner::<structure_classic::config::CadStructureClassicWindowConfigOwner>(maximum_copy_bytes),
    ];
    assert_eq!(serde_json::json!(owners), fixture["nativeReopen"]["ownerKinds"]);
    let demand = <semio_s_artifact_cad_cad_model::snapshot::CadProjectionDsl as semio_framework_value::native_decoding::owned::NativeDefaultValue>::default_demand();
    let label_bytes = fixture["nativeReopen"]["defaultProjectionLabelBytes"].as_u64().unwrap() as usize;
    assert_eq!((demand.capacity_bytes, demand.release_bytes), (label_bytes, label_bytes));
    assert!(demand.copy_bytes <= maximum_copy_bytes);
    let mut camera = fixture["valid"][0]["camera"].clone();
    camera.as_object_mut().unwrap().remove("projection").unwrap();
    let defaulted: CadCamera = semio_framework_pack_json::from_json_str(&camera.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("camera projection defaults when omitted");
    assert_eq!(serde_json::Value::from(&semio_framework_value::ToValue::to_value(&defaulted.projection)), fixture["valid"][0]["camera"]["projection"]);

}

#[test]
fn cad_document_contract_world_window_runtime_isolates_commands_and_restores_exact_owner() {
    std::thread::Builder::new()
        .name("cad-world-window-ownership-law".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            block_on_cad_window_ownership(async {
                use semio_s_artifact_cad_cad_commands::{camera::set_camera, camera::set_projection, camera::set_projection_param};
                use semio_s_artifact_cad_cad_commands::{sun::set_sun_azimuth, sun::toggle_sun};
                use semio_s_artifact_cad_cad_commands::utility::set_dislocate_option;
                use semio_s_artifact_cad_cad_editor::{create_cad_app, CadCommand, CadPlayApp};
                use semio_s_artifact_cad_cad_model::snapshot::CadCamera;
                use semio_plugin::{artifact_app_laws, ActionMeta, App, EditorApp, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance, WindowConfigOwner, WindowMeasure};

                /// 🪪️ The live instance this law's app is mounted on — the receiver of every typed
                /// operation page it publishes.
                const INSTANCE: u32 = 91;
                /// 🪪️ A SECOND app, mounted on its own instance, that reopens the captured window packs.
                const REOPENED_INSTANCE: u32 = 92;

                fn manifest() -> App {
                    App { definition: create_cad_app(), examples: Vec::new() }
                }

                /// 🔁️ Settles through the framework's own host-shaped drain — the pages belong to the
                /// instance this app is MOUNTED on (`INSTANCE`), and a drain reading any other receiver
                /// leaves every page unacknowledged, so the operation never retires and the law times out.
                async fn drain(app: &mut VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>, cx: &mut semio_plugin::StepContext<'_>) -> Result<usize, String> {
                    let receipt = artifact_app_laws::settle_registered_typed_operation(app, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
                    Ok(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowConfig).count())
                }

                async fn dispatch(app: &mut VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>, view: &ViewModel, command: CadCommand, cx: &mut semio_plugin::StepContext<'_>) -> Result<(), String> {
                    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app, &command, &ActionMeta { instance_id: INSTANCE, view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
                    if drain(app, cx).await? != 1 {
                        return Err("CAD command did not publish exactly one exact-window config result".into());
                    }
                    Ok(())
                }

                async fn scene(app: &mut VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<semio_plugin::World3dScene, String> {
                    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app, shape::BODY_KEY, view, cx).await.map_err(|error| format!("{error:?}"))?;
                    artifact_app_laws::decode_fixture_scene(&json).map_err(str::to_string)
                }

                fn toggle(measures: &[WindowMeasure], id: &str) -> Option<bool> {
                    for measure in measures {
                        match measure {
                            WindowMeasure::Toggle { id: candidate, pressed, .. } if candidate == id => return Some(*pressed),
                            WindowMeasure::Group { children, .. } => {
                                if let Some(value) = toggle(children, id) { return Some(value) }
                            }
                            _ => {}
                        }
                    }
                    None
                }

                fn slider(measures: &[WindowMeasure], id: &str) -> Option<f64> {
                    for measure in measures {
                        match measure {
                            WindowMeasure::Slider { id: candidate, value, .. } if candidate == id => return Some(*value),
                            WindowMeasure::Group { children, .. } => {
                                if let Some(value) = slider(children, id) { return Some(value) }
                            }
                            _ => {}
                        }
                    }
                    None
                }

                async fn assert_exact_state(app: &mut VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>, left: &ViewModel, right: &ViewModel, expected: &serde_json::Value, cx: &mut semio_plugin::StepContext<'_>) -> Result<(), String> {
                    let left_scene = scene(app, left, cx).await?;
                    let right_scene = scene(app, right, cx).await?;
                    let left_camera: serde_json::Value = serde_json::from_str(&left_scene.camera_json).map_err(|error| error.to_string())?;
                    let right_camera: serde_json::Value = serde_json::from_str(&right_scene.camera_json).map_err(|error| error.to_string())?;
                    let left_target: [f64; 3] = serde_json::from_value(left_camera["target"].clone()).map_err(|error| error.to_string())?;
                    let expected_target: [f64; 3] = serde_json::from_value(expected["cameraTarget"].clone()).map_err(|error| error.to_string())?;
                    if left_target != expected_target
                        || left_camera["zoom"].as_f64() != expected["cameraZoom"].as_f64()
                        || left_camera["projection"]["mode"]["kind"].as_str() != expected["projectionKind"].as_str()
                        || left_camera["projection"]["mode"]["fov"].as_f64() != expected["projectionFov"].as_f64()
                    {
                        return Err(format!("CAD left camera/projection did not retain the exact command state: {left_camera}"));
                    }
                    if right_camera["zoom"].as_f64() != Some(1.0) || right_camera["projection"]["mode"]["kind"].as_str() != Some("threePoint") {
                        return Err(format!("CAD left camera crossed into its same-kind sibling: {right_camera}"));
                    }
                    let left_measures = app.window_measures(left).await;
                    let right_measures = app.window_measures(right).await;
                    let left_rows = left_measures.get(left.window_id.as_deref().expect("left id")).map_or(&[][..], Vec::as_slice);
                    let right_rows = right_measures.get(right.window_id.as_deref().expect("right id")).map_or(&[][..], Vec::as_slice);
                    if toggle(left_rows, "cad-measure-sun-enabled") != Some(true)
                        || slider(left_rows, "cad-measure-sun-azimuth") != expected["sunAzimuth"].as_f64()
                        || toggle(left_rows, "cad-dislocate-rotate") != expected["rotateEnabled"].as_bool()
                    {
                        return Err("CAD left sun or utility state was not supplied by its exact WindowConfigSnapshot".into());
                    }
                    if toggle(right_rows, "cad-measure-sun-enabled") != Some(false)
                        || slider(right_rows, "cad-measure-sun-azimuth") != Some(45.0)
                        || toggle(right_rows, "cad-dislocate-rotate") != Some(true)
                    {
                        return Err("CAD left sun or utility state crossed into its same-kind sibling".into());
                    }
                    Ok(())
                }

                let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../🪟️windows/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json")).expect("../../🪟️windows/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json").leak()).expect("CAD window fixture");
                let expected = &fixture["ownership"];
                let left_id = expected["leftId"].as_str().expect("left id");
                let right_id = expected["rightId"].as_str().expect("right id");
                let wrong_id = expected["wrongId"].as_str().expect("wrong id");
                let view = ViewModel {
                    window_instances: vec![
                        ViewWindowInstance { id: left_id.into(), window_kind_id: shape::config::CadShapeWindowConfigOwner::WINDOW_KIND_ID.into() },
                        ViewWindowInstance { id: right_id.into(), window_kind_id: shape::config::CadShapeWindowConfigOwner::WINDOW_KIND_ID.into() },
                        ViewWindowInstance { id: wrong_id.into(), window_kind_id: building::config::CadBuildingWindowConfigOwner::WINDOW_KIND_ID.into() },
                        ViewWindowInstance { id: "cad-panel".into(), window_kind_id: "cad-document-panel".into() },
                    ],
                    ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
                };
                let left = view.for_window_instance(left_id).expect("left window");
                let right = view.for_window_instance(right_id).expect("right window");
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut app = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                app.bind_instance_id(INSTANCE).await;
                let outcome: Result<(), String> = async {
                    let document_before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                    let app_config_before = app.config_pack().await.map_err(|error| format!("{error:?}"))?;
                    let position: [f64; 3] = serde_json::from_value(expected["cameraPosition"].clone()).map_err(|error| error.to_string())?;
                    let target: [f64; 3] = serde_json::from_value(expected["cameraTarget"].clone()).map_err(|error| error.to_string())?;
                    dispatch(&mut app, &left, CadCommand::SetCamera(set_camera::SetCamera {
                        pane: Some("cad.play.scene3d/building".into()),
                        camera: CadCamera { position, target, zoom: expected["cameraZoom"].as_f64().expect("zoom"), fov: 50.0, ..CadCamera::default() },
                    }), scope.cx()).await?;
                    dispatch(&mut app, &left, CadCommand::SetProjection(set_projection::SetProjection {
                        pane: Some("cad.play.scene3d/energy".into()),
                        field: Some("perspectiveKind".into()),
                        value_str: Some(expected["projectionKind"].as_str().expect("projection kind").into()),
                        value_num: None,
                        param: None,
                    }), scope.cx()).await?;
                    dispatch(&mut app, &left, CadCommand::SetProjectionParam(set_projection_param::SetProjectionParam {
                        pane: Some("cad.play.scene3d/structure-classic".into()),
                        field: None,
                        value_str: None,
                        value_num: expected["projectionFov"].as_f64(),
                        param: Some("fov".into()),
                    }), scope.cx()).await?;
                    dispatch(&mut app, &left, CadCommand::ToggleSun(toggle_sun::ToggleSun { pane: None }), scope.cx()).await?;
                    dispatch(&mut app, &left, CadCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { pane: None, value: expected["sunAzimuth"].as_f64().expect("sun azimuth") }), scope.cx()).await?;
                    dispatch(&mut app, &left, CadCommand::SetDislocateOption(set_dislocate_option::SetDislocateOption {
                        pane: Some("building".into()),
                        option: "rotate".into(),
                        pressed: expected["rotateEnabled"].as_bool(),
                    }), scope.cx()).await?;
                    assert_exact_state(&mut app, &left, &right, expected, scope.cx()).await?;
                    let document_after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
                    let app_config_after = app.config_pack().await.map_err(|error| format!("{error:?}"))?;
                    if document_before.pack != document_after.pack || document_before.spr != document_after.spr {
                        return Err("CAD window commands changed document bytes".into());
                    }
                    if app_config_before.pack != app_config_after.pack || app_config_before.spr != app_config_after.spr {
                        return Err("CAD window commands changed app configuration bytes".into());
                    }
                    let packs = app.window_config_packs().await.map_err(|error| format!("{error:?}"))?;
                    let left_pack = packs.iter().find(|pack| pack.window_id == left_id).ok_or("edited Shape window pack is absent")?;
                    let (_, spr) = left_pack.source.pair().map_err(|error| format!("{error:?}"))?;
                    let history = protocol::os_spr::decode_history(spr, &Default::default()).await.map_err(|error| format!("{error:?}"))?;
                    let prefix: Vec<u8> = serde_json::from_value(fixture["nativeReopen"]["persistedOperationPrefix"].clone()).map_err(|error| error.to_string())?;
                    let mut operations = 0;
                    for operation in history.edits.iter().flat_map(|edit| edit.ops.iter()) {
                        let bytes = operation.binary.as_deref().ok_or("persisted CAD window operation is not binary")?;
                        let decoded = CadWorldWindowConfigMutation::decode_op(bytes).map_err(|error| error.to_string())?;
                        if !bytes.starts_with(&prefix) || decoded.encode_op().map_err(|error| error.to_string())? != bytes {
                            return Err("persisted CAD window operation is not byte-exact ordinal Pack".into());
                        }
                        operations += 1;
                    }
                    if operations == 0 {
                        return Err("edited Shape window history has no saved operation to replay".into());
                    }
                    let mut owners: Vec<(String, String)> = packs.iter().map(|pack| (pack.window_id.clone(), pack.window_kind_id.clone())).collect();
                    owners.sort();
                    let mut expected_owners: Vec<(String, String)> = vec![
                        (left_id.to_string(), shape::WINDOW_KIND_ID.to_string()),
                        (right_id.to_string(), shape::WINDOW_KIND_ID.to_string()),
                        (wrong_id.to_string(), building::WINDOW_KIND_ID.to_string()),
                    ];
                    expected_owners.sort();
                    if owners != expected_owners {
                        return Err(format!("CAD exact-window pack ownership changed, expected one pack per declared world window {expected_owners:?}: {owners:?}"));
                    }
                    semio_plugin::artifact_app_laws::load_document(&mut app, &document_before, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
                    assert_exact_state(&mut app, &left, &right, expected, scope.cx()).await?;
                    let mut reopened = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                    reopened.bind_instance_id(REOPENED_INSTANCE).await;
                    let mut loaded: Result<(), String> = Ok(());
                    for pack in packs {
                        if let Err(error) = semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await {
                            loaded = Err(format!("CAD reopened window config pack load refused: {error:?}"));
                            break;
                        }
                    }
                    let restored = match loaded {
                        Ok(()) => assert_exact_state(&mut reopened, &left, &right, expected, scope.cx()).await,
                        Err(error) => Err(error),
                    };
                    artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                    restored?;
                    let stale = ViewModel { window_id: Some("cad-missing".into()), window_instances: view.window_instances.clone(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
                    if addressed(&stale, CadWorldWindowConfig::default()).is_ok() {
                        return Err("CAD accepted a stale window identity".into());
                    }
                    let panel = view.for_window_instance("cad-panel").expect("panel");
                    if addressed(&panel, CadWorldWindowConfig::default()).is_ok() {
                        return Err("CAD accepted a non-world window kind".into());
                    }
                    let building = view.for_window_instance(wrong_id).expect("building");
                    let building_mutation = addressed(&building, CadWorldWindowConfig::default()).map_err(|error| format!("{error:?}"))?;
                    if building_mutation.window_id() != wrong_id || building_mutation.window_kind_id() != building::WINDOW_KIND_ID {
                        return Err("CAD concrete owner dispatch lost its exact kind".into());
                    }
                    Ok(())
                }.await;
                if let Err(error) = &outcome {
                    eprintln!("CAD exact-window runtime failure before close: {error}");
                }
                artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                outcome.expect("CAD exact-window ownership runtime law");
            })
        })
        .expect("spawn CAD window ownership law")
        .join()
        .expect("CAD window ownership law thread");
}

/// 🪦️ A CAD app that has RENDERED a world window must still reach its exact terminal-empty close
/// witness. No other CAD law renders a mounted app and then closes it: `window_engagements` is
/// covered by `engagement_input_and_possible_engagements_present` and a dispatch by
/// `add_object_through_wrapper_grows_the_composed_pane`, but `PluginApp::render` — which mints a
/// render operation on the instance operation owner, fills the projection cache and stamps the
/// interaction UI — was only ever closed inside the ownership law above, where a failing assertion
/// masked the store witness behind `std::thread::panicking()`.
#[test]
fn cad_rendered_world_window_app_reaches_its_exact_terminal_close_witness() {
    std::thread::Builder::new()
        .name("cad-render-close-law".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            block_on_cad_window_ownership(async {
                use semio_s_artifact_cad_cad_editor::{create_cad_app, CadPlayApp};
                use semio_plugin::{artifact_app_laws, App, EditorApp, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

                fn manifest() -> App {
                    App { definition: create_cad_app(), examples: Vec::new() }
                }

                let view = ViewModel {
                    window_instances: vec![ViewWindowInstance { id: "cad-shape-left".into(), window_kind_id: shape::config::CadShapeWindowConfigOwner::WINDOW_KIND_ID.into() }],
                    ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
                };
                let left = view.for_window_instance("cad-shape-left").expect("left window");
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut app = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                app.bind_instance_id(93).await;
                let _json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app, shape::BODY_KEY, &left, scope.cx()).await.expect("retire the rendered CAD tree");
                artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
            })
        })
        .expect("spawn CAD render close law")
        .join()
        .expect("CAD render close law thread");
}

/// 🪦️ The same witness for the OTHER thing the ownership law does to a second app: reopening the
/// persisted exact-window packs. This one never renders, so a failure here is the retained window
/// config load and a failure in the render law above is the render.
#[test]
fn cad_reloaded_window_config_app_reaches_its_exact_terminal_close_witness() {
    std::thread::Builder::new()
        .name("cad-window-config-reload-close-law".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            block_on_cad_window_ownership(async {
                use semio_s_artifact_cad_cad_editor::{create_cad_app, CadPlayApp};
                use semio_plugin::{artifact_app_laws, App, EditorApp, PluginApp, ViewModel, ViewWindowInstance, VcsArtifactApp, WindowConfigOwner};

                fn manifest() -> App {
                    App { definition: create_cad_app(), examples: Vec::new() }
                }

                let view = ViewModel {
                    window_instances: vec![
                        ViewWindowInstance { id: "cad-shape-left".into(), window_kind_id: shape::config::CadShapeWindowConfigOwner::WINDOW_KIND_ID.into() },
                        ViewWindowInstance { id: "cad-building".into(), window_kind_id: building::config::CadBuildingWindowConfigOwner::WINDOW_KIND_ID.into() },
                    ],
                    ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
                };
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut source: Box<VcsArtifactApp<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>> =
                    Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                source.bind_instance_id(95).await;
                let _measures = source.window_measures(&view).await;
                let packs = source.window_config_packs().await.expect("CAD window config packs");
                assert_eq!(packs.len(), 2, "both declared world windows materialize a partition: {:?}", packs.iter().map(|pack| pack.window_id.clone()).collect::<Vec<_>>());
                artifact_app_laws::close_registered_fixture_app(&mut *source, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                drop(source);

                let expected: Vec<(String, String, Vec<u8>, Vec<u8>)> = packs.iter().map(|pack| (pack.window_id.clone(), pack.window_kind_id.clone(), pack.source.pair().expect("pair pack source").0.to_vec(), pack.source.pair().expect("pair pack source").1.to_vec())).collect();
                let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
                let mut reopened = Box::new(artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
                reopened.bind_instance_id(96).await;
                for pack in packs {
                    semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.expect("reload the exact CAD window config pack");
                }
                let reloaded: Vec<(String, String, Vec<u8>, Vec<u8>)> =
                    reopened.window_config_packs().await.expect("reopened CAD window config packs").into_iter().map(|pack| { let (pack_bytes, spr_bytes) = pack.source.pair().expect("pair pack source"); (pack.window_id.clone(), pack.window_kind_id.clone(), pack_bytes.to_vec(), spr_bytes.to_vec()) }).collect();
                artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
                assert_eq!(reloaded, expected, "a reopened CAD window config partition must be byte-exact with the one it was printed from");
            })
        })
        .expect("spawn CAD window config reload close law")
        .join()
        .expect("CAD window config reload close law thread");
}

#[semio_framework_async_macros::async_test]
async fn cad_world_window_config_inverse_sums_to_the_negative_diff() {
    let base = CadWorldWindowConfig::default();
    let mut next = base.clone();
    next.camera.zoom = 2.5;
    next.dislocate_options.move_enabled = false;
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&CadWorldWindowConfigMutation::Set(CadWorldWindowConfigSet { config: Box::new(next.clone()) }), &base).await;
}
