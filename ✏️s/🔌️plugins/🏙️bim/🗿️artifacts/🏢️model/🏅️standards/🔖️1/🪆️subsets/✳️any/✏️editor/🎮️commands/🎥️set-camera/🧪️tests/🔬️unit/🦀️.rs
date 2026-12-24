use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, sheet, world};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_plugin::{Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
#[allow(unused_imports)]
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::set_camera::{SetCamera, handle};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::view;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{demo, run};
use semio_ui_locale::Locale;

fn pose2d(x: f64) -> SetCamera {
    SetCamera { camera2d: Some(store::Viewport2d { x, y: 1.0, zoom: 20.0 }), camera3d: None }
}

fn pose3d() -> SetCamera {
    SetCamera { camera2d: None, camera3d: Some(store::Viewport3dOrbit { position: [5.0, -5.0, 4.0], target: [0.0, 0.0, 0.0], zoom: 1.0, up: None }) }
}

fn set(kind: &str, payload: &SetCamera) -> (Result<Emit<ModelMutation, BimConfigMutation>, Fault>, usize) {
    let snapshot = demo();
    let view = view(Locale::En, &[("window", kind)], Some("window"));
    let mut ctx = BimDispatchCtx::new(Vec::new(), Vec::new(), Some(&view), None, None);
    let result = run(&snapshot, |doc, cfg| handle(payload, doc, cfg, &mut ctx));
    (result, ctx.presence_out.len())
}

fn code(result: Result<Emit<ModelMutation, BimConfigMutation>, Fault>) -> Option<String> {
    result.err().map(|fault| fault.code.0)
}

#[semio_framework_async_macros::async_test]
async fn each_window_kind_takes_its_own_pose_and_writes_only_its_config() {
    for (kind, payload) in [(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, pose2d(2.0)), (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID, pose2d(3.0)), (sheet::WINDOW_KIND_ID, pose2d(4.0)), (semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, pose3d())] {
        let (result, _) = set(kind, &payload);
        let emit = result.unwrap_or_else(|fault| panic!("{kind}: {}", fault.message));
        assert_eq!(emit.window_config_mutations.len(), 1);
        assert!(emit.artifact_mutations.is_empty());
    }
}

#[semio_framework_async_macros::async_test]
async fn a_plan_camera_is_shared_as_presence_and_a_world_camera_is_not() {
    let (_, plan_presence) = set(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, &pose2d(2.0));
    assert_eq!(plan_presence, 2);
    let (_, world_presence) = set(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, &pose3d());
    assert_eq!(world_presence, 0);
}

#[semio_framework_async_macros::async_test]
async fn a_pose_for_the_wrong_window_kind_or_no_window_or_a_non_finite_pose_is_refused() {
    assert_eq!(code(set(plan::WINDOW_KIND_ID, &pose3d()).0), Some("bim.camera.pose-mismatch".to_string()));
    assert_eq!(code(set(world::WINDOW_KIND_ID, &pose2d(1.0)).0), Some("bim.camera.pose-mismatch".to_string()));
    assert_eq!(code(set(plan::WINDOW_KIND_ID, &pose2d(f64::NAN)).0), Some("bim.camera.invalid".to_string()));
    let snapshot = demo();
    let mut windowless = BimDispatchCtx::default();
    assert_eq!(code(run(&snapshot, |doc, cfg| handle(&pose2d(1.0), doc, cfg, &mut windowless))), Some("bim.camera.window-required".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn camera_commands_preserve_the_host_owned_window_utility_map() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️host-view.json")).unwrap();
    let id = fixture["windowId"].as_str().unwrap();
    let mut addressed = view(Locale::En, &[(id, plan::WINDOW_KIND_ID)], Some(id));
    for (window, utility) in fixture["activeUtilityByWindowId"].as_object().unwrap() {
        addressed.active_utility_by_window_id.insert(window.clone(), utility.as_str().map(str::to_owned));
    }
    let root = addressed.active_utility_by_window_id.original_root_identity();
    let snapshot = demo();
    {
        let mut ctx = BimDispatchCtx::new(Vec::new(), Vec::new(), Some(&addressed), None, None);
        let x = fixture["poseX"].as_f64().unwrap();
        let emit = run(&snapshot, |doc, cfg| handle(&pose2d(x), doc, cfg, &mut ctx)).unwrap();
        assert_eq!(emit.window_config_mutations.len() as u64, fixture["expectedWindowMutations"].as_u64().unwrap());
        assert_eq!(code(run(&snapshot, |doc, cfg| handle(&pose3d(), doc, cfg, &mut ctx))).as_deref(), fixture["wrongKindFault"].as_str());
        assert_eq!(ctx.view.as_ref().unwrap().active_utility_by_window_id.original_root_identity(), root);
    }
    assert_eq!(addressed.active_utility_by_window_id.original_root_identity(), root);
    std::mem::take(&mut addressed.active_utility_by_window_id).retire_cold();
}
