use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, ByteBuffer, CameraCapture, CameraPosePreview, CameraTrajectory, DenseCloud, Float32Buffer, FrameRef, MediaKind, MediaStream, RemodelingSnapshot, SparseCloud};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingTransient;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::seed_remodeling_mesh;
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::RemodelingModelWindowConfig;

fn scene_with_a_box() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &semio_framework::mesh_from_kind("box")).expect("seed box");
    scene
}

fn view(document: &RemodelingSnapshot, config: &RemodelingModelWindowConfig) -> semio_plugin::World3dScene {
    let node = render(document, config, &Default::default(), semio_plugin::Locale::En).expect("model surface");
    semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("model scene")
}

#[semio_framework_async_macros::async_test]
async fn a_stored_mesh_is_shown_and_framed() {
    let scene = view(&scene_with_a_box(), &RemodelingModelWindowConfig::default());
    assert!(scene.meshes_json.contains("remodeling-result"));
    assert!(scene.instances_json.contains("remodeling-result"));
    assert!(scene.fit_json.expect("fit").contains("boundsMin"));
}

#[semio_framework_async_macros::async_test]
async fn hiding_the_mesh_layer_drops_the_instance() {
    let mut config = RemodelingModelWindowConfig::default();
    config.layers.mesh = false;
    assert_eq!(view(&scene_with_a_box(), &config).instances_json, "[]");
}

#[semio_framework_async_macros::async_test]
async fn without_a_mesh_the_window_states_why_and_shows_no_placeholder() {
    let node = render(&default_remodeling_scene(), &RemodelingModelWindowConfig::default(), &Default::default(), semio_plugin::Locale::De).expect("model view");
    assert!(semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::World3dScene>(&node).is_err(), "the reason stands beside the surface");
    let mut children = node.children.iter();
    let reason = semio_plugin::artifact_app_laws::built_carrier_text(children.next().expect("reason"));
    assert!(reason.contains("Noch nichts rekonstruiert"), "{reason}");
    let actions = children.next().expect("import action row");
    let semio_ui_contract::LayoutSpec::Stack(layout) = &actions.layout else { panic!("import action row layout") };
    assert_eq!(layout.axis, semio_ui_contract::Axis::Horizontal);
    assert!(layout.wrap);
    assert_eq!(actions.children.iter().count(), 3);
    for (command, button) in ["importFrames", "importVideo", "importModel"].into_iter().zip(actions.children.iter()) {
        let button = format!("{button:?}");
        assert!(button.contains(command), "{button}");
    }
    let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(children.next().expect("surface")).expect("model scene");
    assert!(!scene.meshes_json.contains("remodeling-result"));
    assert_eq!(scene.instances_json, "[]");
}

#[semio_framework_async_macros::async_test]
async fn the_display_mode_selects_shading_and_vertex_colours() {
    let mut config = RemodelingModelWindowConfig::default();
    assert!(view(&scene_with_a_box(), &config).selection_json.contains(r#""shading":"solid""#));
    config.view.display = "wireframe".into();
    assert!(view(&scene_with_a_box(), &config).selection_json.contains(r#""shading":"wireframe""#));
    config.view.display = "normals".into();
    let meshes = view(&scene_with_a_box(), &config).meshes_json;
    let result = meshes.split("remodeling-result").nth(1).expect("result mesh");
    assert!(!result.contains(r#""colors":[]"#), "{result}");
}

#[semio_framework_async_macros::async_test]
async fn recovered_cameras_are_pickable_frustums_and_can_be_looked_through() {
    let mut scene = scene_with_a_box();
    let frames = (0..3).map(|index| FrameRef { index, asset_id: format!("left-{index}"), ..Default::default() }).collect();
    scene.streams.push(MediaStream { id: "left".into(), name: "Left".into(), kind: MediaKind::ImageSequence, frames, ..Default::default() });
    scene.results.trajectory = Some(CameraTrajectory { poses: (0..3).map(|at| CameraPosePreview {
        camera_id: format!("cam-{at}"),
        translation: [at as f32, 0.0, -4.0],
        capture: Some(CameraCapture { stream_id: "left".into(), frame_index: at, asset_id: format!("left-{at}") }),
        ..Default::default()
    }).collect() });
    let mut config = RemodelingModelWindowConfig::default();
    config.layers.cameras = Some(true);
    let shown = view(&scene, &config);
    assert!(shown.instances_json.contains(r#""id":"cam-2""#) && shown.meshes_json.contains("edgePositions"));
    let cursor = RemodelingTransient { stream_id: Some("left".into()), frame_index: 1, ..Default::default() };
    config.view.viewing = true;
    let node = render(&scene, &config, &cursor, semio_plugin::Locale::En).expect("model surface");
    let surface = node.children.iter().last().expect("surface beside the camera note");
    let through: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(surface).expect("model scene");
    assert!(through.camera_json.contains(r#""fov":"#), "{}", through.camera_json);
    assert!(through.fit_json.expect("fit").contains(r#""enabled":false"#));
    config.layers.cameras = Some(false);
    assert!(!view(&scene, &config).instances_json.contains(r#""id":"cam-"#));
}

#[semio_framework_async_macros::async_test]
async fn a_result_mesh_takes_the_clouds_and_cameras_off_until_the_user_turns_them_on() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👓️layer-defaults/🔣️.json")).expect("fixture");
    for case in table["cases"].as_array().expect("cases") {
        let mut scene = if case["mesh"] == true { scene_with_a_box() } else { default_remodeling_scene() };
        let points = Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        scene.results.sparse = Some(SparseCloud { points: points.clone(), colors: None });
        scene.results.dense = Some(DenseCloud { positions: points, ..Default::default() });
        scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: "cam-0".into(), ..Default::default() }] });
        let mut config = RemodelingModelWindowConfig::default();
        config.layers.dense = case["choices"]["dense"].as_bool();
        config.layers.sparse = case["choices"]["sparse"].as_bool();
        config.layers.cameras = case["choices"]["cameras"].as_bool();
        let node = render(&scene, &config, &Default::default(), semio_plugin::Locale::En).expect("model surface");
        let surface = if case["mesh"] == true { node } else { node.children.into_iter().last().expect("surface beside the reason") };
        let shown: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&surface).expect("model scene");
        let points = shown.points_json.unwrap_or_default();
        for (layer, id) in [("dense", "remodeling-dense"), ("sparse", "remodeling-sparse"), ("cameras", "remodeling-camera-poses")] {
            assert_eq!(points.contains(id), case["shown"][layer] == true, "{case}: {layer}");
        }
        assert_eq!(shown.instances_json.contains(r#""id":"cam-0""#), case["shown"]["cameras"] == true, "{case}");
        let measures = format!("{:?}", window_measures(&scene, &config, semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))));
        for layer in ["dense", "sparse", "cameras"] {
            let toggle = measures.split(&format!("remodeling-measure-layer-{layer}")).nth(1).expect("toggle");
            let pressed = toggle.split("pressed: ").nth(1).expect("pressed").starts_with("true");
            assert_eq!(pressed, case["shown"][layer] == true, "{case}: {layer}");
        }
    }
}

/// 🕸️ A flat grid of 2·`cells`² triangles, far beyond what one inline publication holds.
fn scene_with_a_grid(cells: u32) -> RemodelingSnapshot {
    let row = cells + 1;
    let positions = (0..row * row).flat_map(|at| [(at % row) as f32 * 0.01, (at / row) as f32 * 0.01, 0.0]).collect();
    let indices = (0..cells * cells).flat_map(|cell| { let a = cell / cells * row + cell % cells; [a, a + 1, a + row + 1, a, a + row + 1, a + row] }).collect();
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &semio_framework::MeshData { positions, indices, ..Default::default() }).expect("seed grid");
    scene
}

#[semio_framework_async_macros::async_test]
async fn a_large_mesh_is_published_through_window_resources() {
    let scene = scene_with_a_grid(100);
    for content in [0, semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET] {
        let support = [semio_framework::TreeWindowRequest { body_key: REMODELING_PLAY_BODY_MAIN.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: content, rows: 0 }];
        let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: REMODELING_PLAY_BODY_MAIN, requests: &support };
        let node = render_with_resources(&scene, &RemodelingModelWindowConfig::default(), &Default::default(), semio_plugin::Locale::En, Some(&requests)).expect("published");
        if content != 0 {
            let published: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("model scene");
            assert!(published.meshes_json.contains(r#""id":"remodeling-result","content":""#), "{}", published.meshes_json.len());
        }
    }
}

/// 🛂️ The views the React shell hands the guest for a refresh, as its own test decodes them: every window asks
/// for scene pages and content, no panel does.
#[test]
fn the_view_the_shell_sends_a_window_admits_scene_pages_and_content() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️scene-paging/🧪️tests/🔣️.json")).expect("fixture");
    let surfaces = fixture["refresh"]["surfaces"].as_array().expect("surfaces");
    assert!(!surfaces.is_empty());
    for surface in surfaces {
        let view: semio_plugin::ViewModel = serde_json::from_value(surface["guestViewState"].clone()).expect("guest view state");
        let requests = semio_plugin::WindowResourceRequests::scene(&view, surface["bodyKey"].as_str().expect("body key"));
        assert_eq!(requests.is_some_and(|requests| requests.receives_content()), surface["receives"] == true, "{}", surface["bodyKey"]);
    }
}

/// 🧶️ A textured result of 107 912 vertices with a 2048 px texture, the size of a finished run.
fn scene_with_a_finished_run() -> RemodelingSnapshot {
    let (columns, rows) = (327u32, 328u32);
    let row = columns + 1;
    let uvs: Vec<f32> = (0..row * (rows + 1)).flat_map(|at| [(at % row) as f32 / columns as f32, (at / row) as f32 / rows as f32]).collect();
    let positions = (0..row * (rows + 1)).flat_map(|at| [(at % row) as f32 * 0.01, (at / row) as f32 * 0.01, ((at % 7) as f32) * 0.001]).collect();
    let indices = (0..columns * rows).flat_map(|cell| { let a = cell / columns * row + cell % columns; [a, a + 1, a + row + 1, a, a + row + 1, a + row] }).collect();
    let pixels: Vec<u8> = (0..2048u32 * 2048).flat_map(|at| [(at % 251) as u8, (at / 2048 % 241) as u8, 128, 255]).collect();
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 2048, height: 2048, pixels }).expect("texture encodes");
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &semio_framework::MeshData { positions, uvs, indices, paint_texture_base64: Some(base64_codec::base64_standard_encode(png)), ..Default::default() }).expect("seed result");
    scene
}

/// 🛰️ What a running reconstruction has published: a sparse cloud of 4096 points and no mesh.
fn scene_during_a_run() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    let points: Vec<f32> = (0..4_096 * 3).map(|at| (at % 97) as f32 * 0.03).collect();
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&points), colors: None });
    scene
}

/// ⚖️ No publication of the window takes more than a quarter of what one surface may hold, with or without a
/// receiver of window resources.
#[semio_framework_async_macros::async_test]
async fn a_finished_and_a_running_reconstruction_stay_far_inside_the_surface_limits() {
    let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
    for (name, scene) in [("running", scene_during_a_run()), ("finished", scene_with_a_finished_run())] {
        for content in [None, Some(0), Some(semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET)] {
            let support = content.map(|offset| [semio_framework::TreeWindowRequest { body_key: REMODELING_PLAY_BODY_MAIN.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset, rows: 0 }]);
            let requests = support.as_ref().map(|support| semio_plugin::WindowResourceRequests { window_id: "window", body_key: REMODELING_PLAY_BODY_MAIN, requests: support });
            let node = render_with_resources(&scene, &RemodelingModelWindowConfig::default(), &Default::default(), semio_plugin::Locale::En, requests.as_ref()).expect("published");
            let text = semio_plugin::artifact_app_laws::built_carrier_text(&node).len();
            let (_, items) = semio_ui_runtime::surface_subtree_cost(&semio_plugin::built_to_component_tree(node).root).expect("the census prices the tree");
            assert!(items < limits.max_items / 4 && text < limits.max_bytes / 4, "{name}, content support {content:?}: {items} items, {text} bytes");
        }
    }
}

/// 🧱️ A result mesh of about `triangles` triangles, optionally textured, with the dense and sparse clouds and the cameras of a finished run when `clouds` is set.
fn scene_of_a_run(triangles: u32, clouds: bool, textured: bool) -> RemodelingSnapshot {
    let cells = (f64::from(triangles) / 2.0).sqrt().round() as u32;
    let row = cells + 1;
    let positions: Vec<f32> = (0..row * row).flat_map(|at| [(at % row) as f32 * 0.01, (at / row) as f32 * 0.01, ((at % 7) as f32) * 0.001]).collect();
    let indices = (0..cells * cells).flat_map(|cell| { let a = cell / cells * row + cell % cells; [a, a + 1, a + row + 1, a, a + row + 1, a + row] }).collect();
    let mut mesh = semio_framework::MeshData { positions, indices, ..Default::default() };
    if textured {
        mesh.uvs = (0..row * row).flat_map(|at| [(at % row) as f32 / cells as f32, (at / row) as f32 / cells as f32]).collect();
        let pixels: Vec<u8> = (0..1024u32 * 1024).flat_map(|at| [(at % 251) as u8, (at / 1024 % 241) as u8, (at.wrapping_mul(2_654_435_761) >> 24) as u8, 255]).collect();
        let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 1024, height: 1024, pixels }).expect("texture encodes");
        mesh.paint_texture_base64 = Some(base64_codec::base64_standard_encode(png));
    }
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &mesh).expect("seed result");
    if clouds {
        let points = |count: usize| Float32Buffer::from_f32_slice(&(0..count * 3).map(|at| (at % 97) as f32 * 0.03).collect::<Vec<_>>());
        scene.results.sparse = Some(SparseCloud { points: points(20_000), colors: Some(ByteBuffer(vec![128; 60_000])) });
        scene.results.dense = Some(DenseCloud { positions: points(100_000), colors: Some(ByteBuffer(vec![128; 300_000])), ..Default::default() });
        scene.results.trajectory = Some(CameraTrajectory { poses: (0..200).map(|at| CameraPosePreview { camera_id: format!("camera-{at}"), translation: [at as f32 * 0.01, 1.0, 1.0], ..Default::default() }).collect() });
    }
    scene
}

/// 📬️ The content pages a receiver asks for after a publication, one request per content the meshes lane names.
fn content_requests(published: &semio_plugin::World3dScene) -> Vec<semio_framework::TreeWindowRequest> {
    let owner = semio_ui_contract::window_resource::WindowResource::owner_digest("window", &format!("remodeling.play/{}", semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY));
    published.meshes_json.split(r#""content":""#).skip(1).filter_map(|rest| rest.split('"').next()).flat_map(|reference| reference.split('+'))
        .map(|key| semio_framework::TreeWindowRequest { body_key: REMODELING_PLAY_BODY_MAIN.into(), node_key: format!("framework.resource.v1.{owner:016x}.{key}"), open: None, offset: 1, rows: 1 })
        .collect()
}

fn reconciles(name: &str, node: semio_plugin::BuiltNode) {
    let tree = semio_plugin::built_to_component_tree(node);
    if let Err(fault) = semio_ui_runtime_reconcile::fresh_surface_reconcile_usage("1:remodeling-main", tree) {
        panic!("{name}: {fault:?}");
    }
}

/// ⚖️ The real reconciler admits the window for results of a thousand to a million triangles, with and without clouds, cameras and texture, for every kind of receiver and on the publication that carries the content pages.
#[semio_framework_async_macros::async_test]
async fn the_window_reconciles_whatever_the_size_of_the_result() {
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let support = |offset| semio_framework::TreeWindowRequest { body_key: REMODELING_PLAY_BODY_MAIN.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset, rows: 0 };
    let config = RemodelingModelWindowConfig::default();
    for (triangles, clouds, textured) in [(1_000, false, false), (1_000, true, true), (100_000, false, true), (100_000, true, true), (1_000_000, false, false), (1_000_000, true, true)] {
        let scene = scene_of_a_run(triangles, clouds, textured);
        let name = format!("{triangles} triangles, clouds {clouds}, texture {textured}");
        reconciles(&format!("{name}, inline receiver"), render(&scene, &config, &Default::default(), semio_plugin::Locale::En).expect("inline"));
        for offset in [0, semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET] {
            let mut asked = vec![support(offset)];
            let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: REMODELING_PLAY_BODY_MAIN, requests: &asked };
            let node = render_with_resources(&scene, &config, &Default::default(), semio_plugin::Locale::De, Some(&requests)).expect("published");
            if offset == 0 {
                reconciles(&format!("{name}, paged receiver"), node);
                continue;
            }
            let published: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("model scene");
            let before = semio_plugin::artifact_app_laws::built_carrier_text(&node).len();
            reconciles(&format!("{name}, first publication"), node);
            asked.extend(content_requests(&published));
            assert!(asked.len() > 1, "{name}: the meshes lane names its content");
            let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: REMODELING_PLAY_BODY_MAIN, requests: &asked };
            let node = render_with_resources(&scene, &config, &Default::default(), semio_plugin::Locale::En, Some(&requests)).expect("content publication");
            assert!(semio_plugin::artifact_app_laws::built_carrier_text(&node).len() > before, "{name}: the publication carries content pages");
            reconciles(&format!("{name}, content publication"), node);
        }
    }
}

/// ⚖️ With 200 photos and a finished model every panel takes at most three quarters of the nodes and items one surface admits.
#[semio_framework_async_macros::async_test]
async fn every_panel_stays_far_inside_the_surface_limits() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
    use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels;
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let mut scene = scene_of_a_run(100_000, true, true);
    let frames = (0..200).map(|index| semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef { index, timestamp_ms: f64::from(index), asset_id: format!("photo-{index}") }).collect();
    scene.streams = vec![MediaStream { id: "desk".into(), name: "Desk".into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 0.0, frames, source: None }];
    let view = semio_plugin::ViewModel::new(Locale::De, Terminology::Native);
    let labels = RemodelingLabels::labels(Locale::De, Terminology::Native);
    let windows = |body| semio_plugin::TreeWindows::for_body(&view, body);
    let cursor = RemodelingTransient::default();
    let config = RemodelingModelWindowConfig::default();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let built = [
        ("media", panels::media::render(&scene, labels, &windows(panels::media::REMODELING_PLAY_BODY_MEDIA))),
        ("artifact", panels::document::render(&scene, labels, &windows(panels::document::REMODELING_PLAY_BODY_ARTIFACT))),
        ("results", panels::results::render(&scene, labels, &windows(panels::results::REMODELING_PLAY_BODY_RESULTS))),
        ("align", panels::align::render(&scene, &cursor, Locale::De)),
        ("mesh", panels::mesh::render(&scene, &config.mesh_edit, Locale::De)),
        ("export", panels::export::render(&scene, &cursor, &[], Locale::De)),
        ("parameters", panels::parameters::render(&scene, Locale::De, &windows(panels::parameters::REMODELING_PLAY_BODY_PARAMETERS))),
        ("calibration", panels::calibration::render(&scene, labels, &windows(panels::calibration::REMODELING_PLAY_BODY_CALIBRATION))),
        ("tracks", panels::tracks::render(&scene, labels, &windows(panels::tracks::REMODELING_PLAY_BODY_TRACKS))),
        ("quality", panels::quality::render(&scene, labels, Locale::De, &windows(panels::quality::REMODELING_PLAY_BODY_QC))),
    ];
    for (name, node) in built {
        let tree = semio_plugin::built_to_component_tree(node.unwrap_or_else(|error| panic!("{name}: {error:?}")));
        let usage = semio_ui_runtime_reconcile::fresh_surface_reconcile_usage("1:remodeling-panel", tree).unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
        assert!(usage.nodes <= 96 && usage.items <= 3_072, "{name}: {usage:?}");
    }
}

/// 📼️ The window as the host publishes it while a run's trace is retained: the longest trace lane appended to its surface.
fn traced(mut node: semio_plugin::BuiltNode) -> semio_plugin::BuiltNode {
    let surface = semio_plugin::tool_run_scene_surface(&mut node).expect("a scene surface");
    semio_plugin::inject_tool_run_trace_lane_into(surface, &"A".repeat(semio_plugin::TOOL_RUN_TRACE_LANE_TEXT_BYTES)).expect("trace lane");
    node
}

/// 🎞️ The `(resource key, page, bytes)` of every whole page in the content carrier of a publication.
fn content_pages(node: &mut semio_plugin::BuiltNode) -> Vec<(String, u32, usize)> {
    let surface = semio_plugin::tool_run_scene_surface(node).expect("a scene surface");
    let Some(carrier) = surface.children.iter().find(|child| child.key.as_str() == semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY) else { return Vec::new() };
    let text = semio_plugin::artifact_app_laws::built_carrier_text(carrier);
    let (mut rest, mut pages) = (text.as_str(), Vec::new());
    while let Some((header, tail)) = rest.split_once('\n') {
        let (page, bytes) = header.split_once(' ').expect("frame header");
        let bytes: usize = bytes.parse().expect("frame bytes");
        let (key, index) = page.rsplit_once('.').expect("page key");
        pages.push((key.to_owned(), index.parse().expect("page index"), bytes));
        rest = &tail[bytes..];
    }
    pages
}

/// ⚖️ Beside the longest trace lane, every content page of a finished result arrives: each publication the receiver drives, from the first to the one with the last page, is admitted by the real reconciler.
#[semio_framework_async_macros::async_test]
async fn every_content_page_arrives_beside_the_trace_of_the_run() {
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let scene = scene_of_a_run(12_000, true, true);
    let config = RemodelingModelWindowConfig::default();
    let support = semio_framework::TreeWindowRequest { body_key: REMODELING_PLAY_BODY_MAIN.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: semio_ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, rows: 0 };
    let publish = |asked: &[semio_framework::TreeWindowRequest]| {
        let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: REMODELING_PLAY_BODY_MAIN, requests: asked };
        traced(render_with_resources(&scene, &config, &Default::default(), semio_plugin::Locale::En, Some(&requests)).expect("published"))
    };
    let mut first = publish(std::slice::from_ref(&support));
    let published: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(semio_plugin::tool_run_scene_surface(&mut first).expect("surface")).expect("model scene");
    reconciles("first publication", first);
    let mut wanted = content_requests(&published);
    let total: usize = wanted.iter().map(|request| request.node_key.rsplit('.').next().expect("size").parse::<usize>().expect("size")).sum();
    assert!(total > 478_780, "the result is as large as the one the live run stored: {total}");
    let mut received = 0;
    for publication in 1..=64 {
        let mut asked = vec![support.clone()];
        asked.extend(wanted.iter().cloned());
        let mut node = publish(&asked);
        let pages = content_pages(&mut node);
        assert!(!pages.is_empty(), "publication {publication} brings no page");
        for (key, page, bytes) in pages {
            let request = wanted.iter_mut().find(|request| request.node_key == key && request.offset == page).expect("a page in the order asked");
            request.offset += 1;
            received += bytes;
        }
        reconciles(&format!("publication {publication}"), node);
        wanted.retain(|request| {
            let size: usize = request.node_key.rsplit('.').next().expect("size").parse().expect("size");
            request.offset as usize <= size.div_ceil(semio_ui_contract::window_resource::WINDOW_RESOURCE_PAGE_BYTES)
        });
        if wanted.is_empty() {
            assert_eq!(received, total);
            return;
        }
    }
    panic!("{received} of {total} bytes after 64 publications");
}

#[semio_framework_async_macros::async_test]
async fn renders_a_world_3d_surface() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_MAIN).await.contains("world-3d"));
}

#[semio_framework_async_macros::async_test]
async fn two_picked_points_are_measured_and_drawn() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️distances.json")).expect("distance fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let expected = (case["en"].as_str().expect("en").to_string(), case["de"].as_str().expect("de").to_string());
        assert_eq!(distance_texts(case["metres"].as_f64().expect("metres"), case["unit"].as_str()), Some(expected));
    }
    let scene = scene_with_a_box();
    let drawn = |cursor: &RemodelingTransient| {
        let node = render(&scene, &RemodelingModelWindowConfig::default(), cursor, semio_plugin::Locale::En).expect("model surface");
        semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("model scene").annotations
    };
    assert!(drawn(&RemodelingTransient { align_points: vec![0.0, 0.0, 0.0], ..Default::default() }).is_none());
    assert!(drawn(&RemodelingTransient { align_points: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0], ..Default::default() }).is_some());
}
