use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::*;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::config::Fem3dResultsWindowConfig;
use semio_s_fem_app_surface::normalize_mode_shape;
use semio_s_fem_app_surface::DisplayMode;
use semio_s_fem_app_surface::ResultDisplay;
use semio_s_fem_app_surface::MODE_SHAPE_AMPLITUDE_RATIO;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::fem3d_selection_json;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::Fem3dInteractionSnapshot;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_NODE;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_INTERACTION_DOMAIN;
use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_scene_parts;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_plugin::BuiltNode;
use semio_ui_contract::Buildable;
use semio_ui_contract::HasChildren;
use semio_ui_contract::HasStackLayout;
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::Fem3dLabels;
use std::collections::HashMap;
use crate::context::dispatch;
use crate::context::fem3d_app;
use crate::context::fem3d_empty_app;
use crate::context::render as render_body;
use crate::context::Fem3dApp;
use crate::context::Retiring;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;

#[test]
fn mounted_results_frames_never_invoke_synchronous_solvers() {
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 262144, maximum_release_bytes: 1048576, maximum_depth: 4096 };
    let operation = semio_plugin::AppRenderOperationContext { app_instance_id: 9001, base_revision: semio_framework_job::RevisionId(11), generation: semio_framework_job::Generation(19), canonical_base_revision: [23; 32], mounted_policy: semio_plugin::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant } };
    reset_results_cache();
    let mut doc = Retiring::new(Fem3dSnapshot::default());
    doc.analysis.modal_count = 1;
    for result_mode in [semio_s_fem_app_surface::ResultMode::Static, semio_s_fem_app_surface::ResultMode::Modal] {
        let cfg = Fem3dResultsWindowConfig { result_mode, ..Default::default() };
        for _ in 0..3 { render(&doc, &cfg, &semio_s_fem_app_surface::FemResultsAnimation::default(), &Fem3dInteractionSnapshot::default(), Some(operation), semio_plugin::WindowConfigAuthorityIdentity::issue(), &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("mounted frame"); }
    }
    assert_eq!(results_solve_count(), 0);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::close_step(operation.app_instance_id, scope.cx(), grant).expect("the mounted frames close without a fault");
    for _ in 0..64 { if semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::terminal_is_empty(operation.app_instance_id) { break; } semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::close_step(operation.app_instance_id, scope.cx(), grant).expect("close step"); }
    assert!(semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::terminal_is_empty(operation.app_instance_id));
}

async fn app_with_example() -> Fem3dApp {
    let mut app = fem3d_app();
    dispatch(&mut app, Fem3dCommand::SetActiveExample(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    app
}

#[semio_framework_async_macros::async_test]
async fn renders_fem3d_results_scene() {
    let mut app = app_with_example().await;
    let json = render_body(&mut app, FEM3D_BODY_RESULTS);
    assert!(json.contains("world-3d"));
    assert!(json.contains("\"key\":\"#0\"") && json.contains("\"key\":\"#1\""), "caption and scene stack are keyed positionally: {json}");
}

#[semio_framework_async_macros::async_test]
async fn results_window_surfaces_solver_error_without_panicking_3d() {
    let mut app = fem3d_empty_app().await;
    let mut drivers = HashMap::new();
    let json = pump_until_settled(&mut app, &mut drivers).await;
    drain_results(&mut drivers);
    assert!(json.contains("No load case defined"), "an empty document names its missing case: {json}");
    assert!(json.contains("world-3d"), "the structure stays visible under the fault caption: {json}");
}

/// 🧠️ LAW: one revision is solved ONCE however many frames playback draws over it, a new revision
/// drops the old entry, and a render outside any operation never caches. Asserted through the
/// cache API with an explicit key, the way the render reads it.
#[semio_framework_async_macros::async_test]
async fn results_cache_solves_one_revision_once_and_evicts_the_previous() {
    let doc = Retiring::new(<Fem3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::FEM3D_EXAMPLE_TEXT).expect("default example snapshot"));
    reset_results_cache();
    let key = Some((7_u32, [1_u8; 32]));
    for _ in 0..30 {
        let cases = with_static_results(&doc, key, |(results, stresses)| (results.len(), stresses.len())).expect("static results");
        assert!(cases.0 > 0 && cases.1 == cases.0, "every solved case carries its stress field");
    }
    assert_eq!(results_solve_count(), 1, "thirty playback frames over one revision cost one solve");
    with_mode_values(&doc, key, ModeKey::Modal(0), |(frequency, _)| assert!(*frequency > 0.0)).expect("modal values");
    with_mode_values(&doc, key, ModeKey::Modal(0), |(frequency, _)| assert!(*frequency > 0.0)).expect("modal values");
    assert_eq!(results_solve_count(), 2, "the mode shape is solved once too");
    let moved = Some((7_u32, [2_u8; 32]));
    with_static_results(&doc, moved, |(results, _)| results.len()).expect("static results");
    assert_eq!(results_solve_count(), 3, "a moved revision re-solves");
    let (resident_key, resident_modes) = results_cache_resident().expect("one resident entry");
    assert_eq!(resident_key, moved.expect("key"));
    assert_eq!(resident_modes, 0, "the previous revision's mode shapes are dropped, never kept alongside");
    reset_results_cache();
    with_static_results(&doc, None, |(results, _)| results.len()).expect("static results");
    with_static_results(&doc, None, |(results, _)| results.len()).expect("static results");
    assert_eq!(results_solve_count(), 2, "a render outside any operation never caches");
    reset_results_cache();
}

/// 🎞️ LAW: the playback phase scales the drawn deformation — phase 1 and phase 0 draw different
/// poses of the same solved revision, and a running window carries its transport read-out.
#[semio_framework_async_macros::async_test]
async fn playback_phase_moves_the_deformed_scene() {
    let snapshot = Retiring::new(<Fem3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::FEM3D_EXAMPLE_TEXT).expect("default example snapshot"));
    let interaction = Fem3dInteractionSnapshot::default();
    let instances = |node: &BuiltNode| {
        let surface = node.children[1].children.iter().find(|child| matches!(&child.component, semio_ui_contract::Component::Surface(_))).expect("world surface child");
        let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(surface).expect("scene");
        scene.instances_json
    };
    let config = Fem3dResultsWindowConfig::default();
    let mut animation = semio_s_fem_app_surface::FemResultsAnimation::default();
    let full = render(&snapshot, &config, &animation, &interaction, None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("full frame");
    animation.phase = 0.0;
    let rest = render(&snapshot, &config, &animation, &interaction, None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("rest frame");
    assert_ne!(instances(&full), instances(&rest), "phase 1 and phase 0 draw different poses");
    animation.playing = true;
    animation.phase = 0.42;
    let node = render(&snapshot, &config, &animation, &interaction, None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("running frame");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    assert!(json.contains("Phase 0.42") && json.contains("▶"),"a running window carries its transport read-out: {json}");
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_modal_mode_shape_3d() {
    let mut app = app_with_example().await;
    dispatch(&mut app, Fem3dCommand::SetResultDisplay(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display::SetResultDisplay { source_id: None, mode: "modal".into(), mode_index: 0, field: None, value: None, window_id: None })).await;
    let json = render_body(&mut app, FEM3D_BODY_RESULTS);
    assert!(json.contains("world-3d"), "expected a valid world-3d scene, got: {json}");
    assert!(!json.contains("Modal analysis error"), "unexpected modal error: {json}");
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_buckling_mode_shape_3d() {
    let mut app = app_with_example().await;
    dispatch(&mut app, Fem3dCommand::SetResultDisplay(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display::SetResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: "buckling".into(), mode_index: 0, field: None, value: None, window_id: None })).await;
    let json = render_body(&mut app, FEM3D_BODY_RESULTS);
    assert!(json.contains("world-3d"), "expected a valid world-3d scene, got: {json}");
    assert!(!json.contains("Buckling analysis error"), "unexpected buckling error: {json}");
}

#[semio_framework_async_macros::async_test]
async fn results_caption_column_grows_so_world_scene_fills_window_3d() {
    let snapshot = Retiring::new(<Fem3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::FEM3D_EXAMPLE_TEXT).expect("default example snapshot"));
    let config = Fem3dResultsWindowConfig::default();
    let node = render(&snapshot, &config, &semio_s_fem_app_surface::FemResultsAnimation::default(), &Fem3dInteractionSnapshot::default(), None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("fixture surface admission");
    let stack_grows = |layout: &semio_ui_contract::LayoutSpec| {
        matches!(layout, semio_ui_contract::LayoutSpec::Stack(stack) if stack.grow)
    };
    assert!(stack_grows(&node.layout), "outer caption column must grow to fill the window body");
    let scene_stack = node.children.get(1).expect("caption + growing scene stack");
    assert!(stack_grows(&scene_stack.layout), "scene stack must grow so the world-3d host fills space below the caption");
}

#[semio_framework_async_macros::async_test]
async fn results_scene_includes_solid_vertex_colors_3d() {
    let app = app_with_example().await;
    let snapshot = app.snapshot().expect("snapshot");
    let config = Fem3dResultsWindowConfig { result_source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), result_mode: semio_s_fem_app_surface::ResultMode::Static, ..Fem3dResultsWindowConfig::default() };
    let node = render(&snapshot, &config, &semio_s_fem_app_surface::FemResultsAnimation::default(), &Fem3dInteractionSnapshot::default(), None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("fixture surface admission");
    let scene_stack = node.children.get(1).expect("caption + growing scene stack");
    let surface = scene_stack.children.iter().find(|child| matches!(&child.component, semio_ui_contract::Component::Surface(_))).expect("world surface child");
    let scene: semio_ui_scene::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(surface).expect("assemble world scene");
    assert!(scene.meshes_json.contains("solid-sol1"), "expected the solid mesh in the results scene: {}", scene.meshes_json);
    assert!(scene.meshes_json.contains("\"colors\""), "expected a vertex colors array on the solid mesh data: {}", scene.meshes_json);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
    assert!(json.contains("Case: dead"), "expected a case-id caption: {json}");
}

/// 🪶️ A fixed three-span beam under an axial load: a model small enough that its modal and buckling solves settle in seconds of debug build, where the house example's eigen solves take longer than any law should wait.
async fn app_with_axially_loaded_beam() -> (Fem3dApp, String) {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
    use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::{add_frame, add_load_case, add_material, add_node, add_nodal_load, add_section, add_support, set_analysis_settings};
    let mut app = fem3d_empty_app().await;
    for x in [0.0, 4.0, 8.0, 12.0] {
        dispatch(&mut app, Fem3dCommand::AddNode(add_node::AddNode { x, y: 0.0, z: 0.0 })).await;
    }
    dispatch(&mut app, Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Steel".into(), e: 210e9, g: 81e9 })).await;
    dispatch(&mut app, Fem3dCommand::AddSection(add_section::AddSection { name: "HEA200".into(), area: 0.005, iy: 3.69e-5, iz: 1.34e-5, j: 2.1e-7 })).await;
    let (nodes, material, section) = {
        let snapshot = app.snapshot().expect("snapshot");
        (snapshot.nodes.iter().map(|node| node.id.get().clone()).collect::<Vec<_>>(), snapshot.materials[0].id.get().clone(), snapshot.sections[0].id.clone())
    };
    for span in nodes.windows(2) {
        dispatch(&mut app, Fem3dCommand::AddFrame(add_frame::AddFrame { start: span[0].clone(), end: span[1].clone(), material_id: material.clone(), section_id: section.clone(), roll: 0.0 })).await;
    }
    dispatch(&mut app, Fem3dCommand::AddSupport(add_support::AddSupport { node_id: nodes[0].clone(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz, FemDof::Rx, FemDof::Ry, FemDof::Rz] })).await;
    dispatch(&mut app, Fem3dCommand::AddLoadCase(add_load_case::AddLoadCase { name: "dead".into(), self_weight: false })).await;
    let case = app.snapshot().expect("snapshot").load_cases[0].id.clone();
    dispatch(&mut app, Fem3dCommand::AddNodalLoad(add_nodal_load::AddNodalLoad { node_id: nodes[3].clone(), dof: FemDof::Tx, value: -1000.0, case_id: Some(case.clone()) })).await;
    dispatch(&mut app, Fem3dCommand::SetAnalysisSettings(set_analysis_settings::SetAnalysisSettings { modal_count: Some(1), buckling_count: Some(1), deformation_scale: None, field: None, value: None, window_id: None })).await;
    (app, case)
}

#[semio_framework_async_macros::async_test]
async fn results_scene_captions_name_mode_and_factor_3d() {
    let (mut app, case) = app_with_axially_loaded_beam().await;
    dispatch(&mut app, Fem3dCommand::SetResultDisplay(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display::SetResultDisplay { source_id: None, mode: "modal".into(), mode_index: 0, field: None, value: None, window_id: None })).await;
    let mut drivers = HashMap::new();
    let json_modal = pump_until_settled(&mut app, &mut drivers).await;
    drain_results(&mut drivers);
    assert!(json_modal.contains("Hz"), "expected a frequency caption: {json_modal}");

    dispatch(&mut app, Fem3dCommand::SetResultDisplay(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display::SetResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", &case).unwrap()), mode: "buckling".into(), mode_index: 0, field: None, value: None, window_id: None })).await;
    let json_buckling = pump_until_settled(&mut app, &mut drivers).await;
    drain_results(&mut drivers);
    assert!(json_buckling.contains("Factor"), "expected a load-factor caption: {json_buckling}");
}

#[semio_framework_async_macros::async_test]
async fn fem3d_model_extent_degenerate_model_returns_one() {
    assert_eq!(fem3d_model_extent(&Retiring::new(Fem3dSnapshot::default())), 1.0);
}

/// 🧵️ Mounted rendering publishes pending scenes without executing a numerical solve.
#[semio_framework_async_macros::async_test]
async fn mounted_results_render_borrows_jobs_without_synchronous_solves() {
    let doc = Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo snapshot"));
    reset_results_cache();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32768, maximum_capacity_bytes: 262144, maximum_release_bytes: 1048576, maximum_depth: 4096 };
    let operation = semio_plugin::AppRenderOperationContext { app_instance_id: 107, base_revision: semio_framework_job::RevisionId(1), generation: semio_framework_job::Generation(1), canonical_base_revision: [1; 32], mounted_policy: semio_plugin::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant } };
    for revision in [operation, semio_plugin::AppRenderOperationContext { canonical_base_revision: [2; 32], ..operation }] {
        let node = render(&doc, &Fem3dResultsWindowConfig::default(), &semio_s_fem_app_surface::FemResultsAnimation::default(), &Fem3dInteractionSnapshot::default(), Some(revision), semio_plugin::WindowConfigAuthorityIdentity::issue(), &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, &Fem3dLabels::NATIVE_EN, semio_plugin::Locale::En).unwrap();
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        assert!(json.contains("Analysis queued") || json.contains("Preparing analysis"), "a pending frame names its stage: {json}");
    }
    assert_eq!(results_solve_count(), 0);
}

/// 🌐️ LAW: every caption the static results frame draws comes from the label set of the requested
/// locale — German never shows the English noun, English never shows the German one — while the
/// load-case id stays data in both.
#[semio_framework_async_macros::async_test]
async fn static_case_caption_follows_the_requested_locale_3d() {
    let snapshot = Retiring::new(<Fem3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::FEM3D_EXAMPLE_TEXT).expect("default example snapshot"));
    let config = Fem3dResultsWindowConfig { result_source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), result_mode: semio_s_fem_app_surface::ResultMode::Static, ..Fem3dResultsWindowConfig::default() };
    for labels in [&Fem3dLabels::NATIVE_EN, &Fem3dLabels::NATIVE_DE] {
        let node = render(&snapshot, &config, &semio_s_fem_app_surface::FemResultsAnimation::default(), &Fem3dInteractionSnapshot::default(), None, None, &semio_s_artifact_fem_3d_editor_session::editor::fem3d::session::Fem3dMountedLive, labels, semio_plugin::Locale::En).expect("fixture surface admission");
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
        assert!(json.contains(&format!("{}: dead", labels.case_caption.as_str())), "caption names the case in the requested locale: {json}");
    }
    assert_ne!(Fem3dLabels::NATIVE_EN.case_caption.as_str(), Fem3dLabels::NATIVE_DE.case_caption.as_str());
}

/// 🌐️ LAW: every progress stage and failure noun differs between the two locales and none is bilingual.
#[test]
fn progress_stage_labels_are_monolingual_per_locale() {
    for labels in [&Fem3dLabels::NATIVE_EN, &Fem3dLabels::NATIVE_DE] {
        for text in [&labels.stage_meshing, &labels.stage_assembly, &labels.stage_statics, &labels.stage_modes, &labels.stage_validation, &labels.stage_visual, &labels.stage_cancelled, &labels.stage_failed, &labels.stage_preparing, &labels.stage_queued] {
            assert!(!text.as_str().contains(" · "), "stage caption is single-language: {}", text.as_str());
        }
    }
}

/// 🔁️ Drives the mounted results jobs the way the host does: spawns, cancels and steps each registry job between renders.
async fn pump_results(app: &mut Fem3dApp, drivers: &mut HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>, rounds: usize) -> String {
    pump_results_host(app, drivers, rounds, &mut 0, &mut Vec::new()).await
}

/// 🚫️ The host that refuses or drops the next `refusals` effect batches that carry a spawn: the guest never sees an error, exactly like a batch lost with a cancelled turn.
async fn pump_results_host(app: &mut Fem3dApp, drivers: &mut HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>, rounds: usize, refusals: &mut u32, seen: &mut Vec<String>) -> String {
    use semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver;
    for _ in 0..rounds {
        let _ = render_body(app, FEM3D_BODY_RESULTS);
        let view = crate::context::view(FEM3D_WINDOW_RESULTS);
        let grant = app.1.cx().retained_grant();
        semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("renew turn");
        let effects = semio_plugin::PluginApp::pending_effects(&mut app.0, Some(&view), app.1.cx()).await.expect("pending effects");
        let effects = effects.unwrap_or_default();
        for effect in &effects {
            match effect {
                semio_plugin::Effect::SpawnJob { job, .. } => seen.push(format!("spawn:{job}")),
                semio_plugin::Effect::Notify { message } => seen.push(format!("notify:{message}")),
                _ => {}
            }
        }
        let effects = if *refusals > 0 && effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::SpawnJob { .. })) {
            *refusals -= 1;
            for effect in &effects { if let semio_plugin::Effect::SpawnJob { job, .. } = effect { semio_plugin::notify_spawn_refused(*job, b"refused"); } }
            Vec::new()
        } else { effects };
        for effect in effects {
            match effect {
                semio_plugin::Effect::SpawnJob { job, kind, input, .. } => { if drivers.contains_key(&job) { continue; } let mut driver = RegistryJobDriver::generous(job); driver.start(&kind, input, None).expect("job admission"); drivers.insert(job, driver); }
                semio_plugin::Effect::CancelJob { job } => { if let Some(driver) = drivers.get_mut(&job) { driver.cancel().expect("job cancel"); } }
                _ => {}
            }
        }
        let mut ended = Vec::new();
        for (job, driver) in drivers.iter_mut() { if !matches!(driver.step().expect("job step"), semio_plugin::reactor::jobs::JobStep::Running(_)) { ended.push(*job); } }
        for job in ended { drivers.remove(&job); }
        let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, crate::context::FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
    render_body(app, FEM3D_BODY_RESULTS)
}

/// 🧠️ LAW: an edit or undo that supersedes a solve in flight leaves the results settled on the latest revision, never on a pending stage.
#[semio_framework_async_macros::async_test]
async fn superseded_solve_settles_on_the_latest_revision_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let settled = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!settled.contains("Preparing"), "initial solve settles: {settled}");
    dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: 1.0, y: 2.0, z: 3.0 })).await;
    let _ = pump_results(&mut app, &mut drivers, 30).await;
    dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: 4.0, y: 5.0, z: 6.0 })).await;
    let _ = pump_results(&mut app, &mut drivers, 30).await;
    crate::context::history_verb(&mut app, "undo").await;
    let json = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling"), "results settle on the latest revision: {json}");
}

/// 📮️ LAW: a host that refuses the batch carrying the re-solve spawn answers with the typed refusal event; the guest repeats that spawn exactly once per refusal and the results settle with no job left. Red before the explicit acknowledgement.
#[semio_framework_async_macros::async_test]
async fn a_refused_spawn_is_repeated_exactly_once_per_refusal_event_3d() {
    for refused in [1u32, 2] {
        let mut app = fem3d_app();
        let mut drivers = HashMap::new();
        let _ = pump_results(&mut app, &mut drivers, 600).await;
        dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: 1.0, y: 2.0, z: 3.0 })).await;
        let _ = pump_results(&mut app, &mut drivers, 30).await;
        crate::context::history_verb(&mut app, "undo").await;
        let (mut refusals, mut seen) = (refused, Vec::new());
        let _ = pump_results_host(&mut app, &mut drivers, 80, &mut refusals, &mut seen).await;
        crate::context::history_verb(&mut app, "redo").await;
        let _ = pump_results_host(&mut app, &mut drivers, 80, &mut refusals, &mut seen).await;
        assert_eq!(refusals, 0, "every armed refusal was consumed by a spawn batch");
        let repeated = seen.iter().filter(|entry| entry.starts_with("spawn:")).map(|entry| seen.iter().filter(|other| *other == entry).count()).max().unwrap_or(0);
        assert_eq!(repeated, 1 + refused as usize, "one repeat per refusal event: {seen:?}");
        let json = pump_results(&mut app, &mut drivers, 900).await;
        let ok = !json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling") && drivers.is_empty();
        let left = drivers.len();
        drain_results(&mut drivers);
        assert!(ok, "after {refused} refused spawns the results settle (jobs left {left}): {json}");
    }
}

/// 🛑️ LAW: a spawn refused past the bound ends in the coded refusal, stops repeating, and a later edit still solves and settles.
#[semio_framework_async_macros::async_test]
async fn a_spawn_refused_past_the_bound_ends_in_the_coded_refusal_and_the_next_edit_settles_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let _ = pump_results(&mut app, &mut drivers, 600).await;
    dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: 1.0, y: 2.0, z: 3.0 })).await;
    let (mut refusals, mut seen) = (semio_plugin::SPAWN_REFUSAL_LIMIT, Vec::new());
    let _ = pump_results_host(&mut app, &mut drivers, 120, &mut refusals, &mut seen).await;
    assert_eq!(refusals, 0);
    let spawns: Vec<&String> = seen.iter().filter(|entry| entry.starts_with("spawn:")).collect();
    assert_eq!(spawns.len(), semio_plugin::SPAWN_REFUSAL_LIMIT as usize, "bounded: {seen:?}");
    assert_eq!(seen.iter().filter(|entry| entry.as_str() == format!("notify:{}", semio_plugin::SPAWN_REFUSED_CODE)).count(), 1, "one coded notice: {seen:?}");
    drain_results(&mut drivers);
    dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: 4.0, y: 5.0, z: 6.0 })).await;
    let json = pump_results(&mut app, &mut drivers, 900).await;
    let ok = !json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling") && drivers.is_empty();
    drain_results(&mut drivers);
    assert!(ok, "the edit after the refused spawn settles: {json}");
}

/// 🧠️ LAW: a burst of edits with undo and redo, each superseding the solve still in flight, leaves the results settled on the latest revision with no job left running.
#[semio_framework_async_macros::async_test]
async fn burst_of_edits_with_undo_redo_settles_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let _ = pump_results(&mut app, &mut drivers, 600).await;
    for step in 0..45u32 {
        let node = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: step as f64, y: 1.0, z: 2.0 };
        dispatch(&mut app, Fem3dCommand::AddNode(node)).await;
        let _ = pump_results(&mut app, &mut drivers, 2).await;
    }
    for verb in ["undo", "undo", "redo", "undo", "redo", "redo"] {
        crate::context::history_verb(&mut app, verb).await;
        let _ = pump_results(&mut app, &mut drivers, 1).await;
    }
    let json = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling"), "results settle after the burst: {json}");
    assert!(drivers.is_empty(), "no superseded job stays running: {}", drivers.len());
}

/// 🧠️ LAW (F3): a sequence of edits, undo, redo and an added solid, each superseding the solve in flight, leaves the results settled on the last revision within the round bound and no job running.
#[semio_framework_async_macros::async_test]
async fn edit_undo_redo_add_solid_sequence_settles_3d() {
    let mut app = app_with_example().await;
    let mut drivers = HashMap::new();
    let _ = pump_results(&mut app, &mut drivers, 40).await;
    for step in 0..8u32 {
        dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: step as f64, y: 1.0, z: 2.0 })).await;
        let _ = pump_results(&mut app, &mut drivers, 2).await;
    }
    for verb in ["undo", "undo", "redo", "undo", "redo", "redo"] {
        crate::context::history_verb(&mut app, verb).await;
        let _ = pump_results(&mut app, &mut drivers, 1).await;
    }
    let material = app.snapshot().expect("snapshot").materials[0].id.as_str().to_owned();
    let solid = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_solid::AddSolid { name: None, outline: None, holes: None, x: 10.0, y: 0.0, width: 2.0, depth: 2.0, height: 0.5, material_id: material, base_z: None, layers: None, mesh_size: Some(1.0), axis: None };
    dispatch(&mut app, Fem3dCommand::AddSolid(solid)).await;
    let _ = pump_results(&mut app, &mut drivers, 3).await;
    crate::context::history_verb(&mut app, "undo").await;
    crate::context::history_verb(&mut app, "redo").await;
    let json = pump_results(&mut app, &mut drivers, 3000).await;
    let ok = !json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling") && drivers.is_empty();
    let left = drivers.len();
    drain_results(&mut drivers);
    assert!(ok, "the edit, undo, redo and add solid sequence settles within 3000 rounds (jobs left {left}): {json}");
}

/// 🎟️ LAW: a long session of edits, undos, redos and example switches, each superseding the solve in flight, never fills the document Store's snapshot read issuer — held reads stay bounded by the live jobs and a fresh read is still admitted at the end.
#[semio_framework_async_macros::async_test]
async fn a_long_supersede_session_never_exhausts_the_snapshot_read_issuer_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let held = |app: &Fem3dApp| [
        app.stores.store.returned_snapshot_read_count() + app.stores.store.outstanding_snapshot_read_count(),
        app.stores.config_store.returned_snapshot_read_count() + app.stores.config_store.outstanding_snapshot_read_count(),
        app.stores.draft_store.returned_snapshot_read_count() + app.stores.draft_store.outstanding_snapshot_read_count(),
        app.stores.interaction_store.returned_snapshot_read_count() + app.stores.interaction_store.outstanding_snapshot_read_count(),
    ];
    let _ = pump_results(&mut app, &mut drivers, 40).await;
    let mut peak = 0usize;
    for round in 0..10u32 {
        dispatch(&mut app, Fem3dCommand::AddNode(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode { x: round as f64, y: 1.0, z: 2.0 })).await;
        let _ = pump_results(&mut app, &mut drivers, 2).await;
        if round % 3 == 2 { crate::context::history_verb(&mut app, "undo").await; let _ = pump_results(&mut app, &mut drivers, 1).await; }
        peak = peak.max(held(&app).into_iter().max().unwrap_or(0));
    }
    let _ = pump_results(&mut app, &mut drivers, 150).await;
    let settled = held(&app).into_iter().max().unwrap_or(0);
    drain_results(&mut drivers);
    assert!(peak < store::os_store::snapshot_read::SNAPSHOT_READ_RETURN_PRESSURE, "held snapshot reads reached {peak} while solves were superseded");
    assert!(settled <= 2, "a settled session holds {settled} reads");
    assert!(app.stores.store.snapshot_read().is_ok(), "the issuer still admits a fresh read after the long session");
}

/// 🧠️ LAW: switching the active example while a solve is in flight cancels it and settles the results on the new example.
#[semio_framework_async_macros::async_test]
async fn example_switch_during_a_running_solve_settles_on_the_new_example_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let _ = pump_results(&mut app, &mut drivers, 3).await;
    dispatch(&mut app, Fem3dCommand::SetActiveExample(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::house::ID.into() })).await;
    let _ = pump_results(&mut app, &mut drivers, 20).await;
    dispatch(&mut app, Fem3dCommand::SetActiveExample(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    let json = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling"), "results settle on the new example: {json}");
    assert!(drivers.is_empty(), "the superseded solve is cancelled: {}", drivers.len());
}

/// 🧠️ LAW: adding a solid to a settled model re-solves and settles on the new revision, never sticking in a preparation stage.
#[semio_framework_async_macros::async_test]
async fn add_solid_settles_the_results_3d() {
    let mut app = app_with_example().await;
    let mut drivers = HashMap::new();
    let first = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!first.contains("Preparing") && !first.contains("queued"), "the example settles: {first}");
    let material = app.snapshot().expect("snapshot").materials[0].id.as_str().to_owned();
    let solid = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_solid::AddSolid { name: None, outline: None, holes: None, x: 10.0, y: 0.0, width: 2.0, depth: 2.0, height: 0.5, material_id: material, base_z: None, layers: None, mesh_size: Some(1.0), axis: None };
    dispatch(&mut app, Fem3dCommand::AddSolid(solid)).await;
    let json = pump_results(&mut app, &mut drivers, 3000).await;
    assert!(!json.contains("Preparing") && !json.contains("queued") && !json.contains("Solving") && !json.contains("Generating") && !json.contains("Assembling"), "results settle after the solid: {json}");
}

/// 🔏️ LAW: through the host that spawns and steps the mounted visual job, a display-only edit (the deformation scale) of a settled model spawns no job and leaves the caption settled on the new revision, never on "Analysis queued"; a physics edit (the modal count) still spawns the re-solve and settles.
#[semio_framework_async_macros::async_test]
async fn a_display_only_edit_settles_the_results_without_a_new_job_3d() {
    use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings::SetAnalysisSettings;
    let pending = |json: &str| ["Preparing", "queued", "Solving", "Generating", "Assembling", "Computing", "Updating"].iter().any(|stage| json.contains(stage));
    let settings = |modal_count: Option<u32>, deformation_scale: Option<f64>| Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count, buckling_count: None, deformation_scale, field: None, value: None, window_id: None });
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let first = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!pending(&first) && drivers.is_empty(), "the model settles: {first}");
    let scale = app.snapshot().expect("snapshot").analysis.deformation_scale;
    dispatch(&mut app, settings(None, Some(scale * 8.0))).await;
    let mut seen = Vec::new();
    let json = pump_results_host(&mut app, &mut drivers, 60, &mut 0, &mut seen).await;
    drain_results(&mut drivers);
    assert!(!seen.iter().any(|entry| entry.starts_with("spawn:")), "a display-only edit spawns no job: {seen:?}");
    assert!(!pending(&json), "the caption settles on the new revision: {json}");
    let modal = app.snapshot().expect("snapshot").analysis.modal_count;
    dispatch(&mut app, settings(Some(u32::try_from(modal).expect("count") + 1), None)).await;
    let mut seen = Vec::new();
    let json = pump_results_host(&mut app, &mut drivers, 600, &mut 0, &mut seen).await;
    drain_results(&mut drivers);
    assert!(seen.iter().any(|entry| entry.starts_with("spawn:")), "a physics edit spawns the re-solve: {seen:?}");
    assert!(!pending(&json), "the re-solve settles: {json}");
}

/// 🔁️ LAW: a second analysis edit (buckling count) landing while the first physics edit's (modal count) re-solve is still in flight leaves the results settled on the latest revision with no job left (the 2D browser wedge: the caption froze on a superseded generation and nothing was spawned again).
#[semio_framework_async_macros::async_test]
async fn a_second_analysis_edit_over_the_running_solve_settles_3d() {
    use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings::SetAnalysisSettings;
    let pending = |json: &str| ["Preparing", "queued", "Solving", "Generating", "Assembling", "Computing", "Updating"].iter().any(|stage| json.contains(stage));
    let settings = |modal_count: Option<u32>, buckling_count: Option<u32>| Fem3dCommand::SetAnalysisSettings(SetAnalysisSettings { modal_count, buckling_count, deformation_scale: None, field: None, value: None, window_id: None });
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let first = pump_results(&mut app, &mut drivers, 600).await;
    assert!(!pending(&first) && drivers.is_empty(), "the model settles: {first}");
    let (modal, buckling) = (app.snapshot().expect("snapshot").analysis.modal_count, app.snapshot().expect("snapshot").analysis.buckling_count);
    dispatch(&mut app, settings(Some(u32::try_from(modal).expect("count") + 1), None)).await;
    let _ = pump_results(&mut app, &mut drivers, 30).await;
    dispatch(&mut app, settings(None, Some(u32::try_from(buckling).expect("count") + 1))).await;
    let json = pump_results(&mut app, &mut drivers, 900).await;
    let ok = !pending(&json) && drivers.is_empty();
    drain_results(&mut drivers);
    assert!(ok, "the results settle on the latest revision: {json}");
}

#[path = "../🎵️mode-wiring/🦀️.rs"]
mod mode_wiring;

/// 🧹️ Cancels every still-running registry job and steps each to its bounded close, so an assertion that fails on a pending caption reports that caption instead of aborting the harness on a retained job.
fn drain_results(drivers: &mut HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>) {
    for driver in drivers.values_mut() {
        let _ = driver.cancel();
    }
    for _ in 0..4096 {
        let ended: Vec<u64> = drivers.iter_mut().filter_map(|(job, driver)| (!matches!(driver.step(), Ok(semio_plugin::reactor::jobs::JobStep::Running(_)))).then_some(*job)).collect();
        for job in ended {
            drivers.remove(&job);
        }
        if drivers.is_empty() {
            break;
        }
    }
}

/// 🔁️ Pumps the mounted results jobs in chunks of 200 rounds until the caption leaves every pending stage; bounded by 1 000 chunks (200 000 rounds) or a 20 minute wall clock, and a stall reports how many chunks each caption held instead of only the last one.
async fn pump_until_settled(app: &mut Fem3dApp, drivers: &mut HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>) -> String {
    let pending = ["Preparing", "queued", "Solving", "Generating", "Assembling", "Computing"];
    let caption = |json: &str| json.split("\"type\":\"text\",\"value\":\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default().to_owned();
    let started = std::time::Instant::now();
    let mut stages: Vec<(String, usize)> = Vec::new();
    let mut json = String::new();
    for _ in 0..1000 {
        json = pump_results(app, drivers, 200).await;
        let current = caption(&json);
        match stages.last_mut() {
            Some((stage, chunks)) if *stage == current => *chunks += 1,
            _ => stages.push((current.clone(), 1)),
        }
        if !pending.iter().any(|stage| current.contains(stage)) || started.elapsed() > std::time::Duration::from_secs(1200) {
            break;
        }
    }
    format!("{json}\nresults stages (caption, 200-round chunks): {stages:?} after {:?}", started.elapsed())
}
