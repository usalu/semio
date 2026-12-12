use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_ui_scene::SceneDoc;

/// 📥️ A persistent snapshot that retires through its controlled owner when the law is done.
struct Doc(Option<Fem2dSnapshot>);

impl Doc {
    fn new(snapshot: Fem2dSnapshot) -> Self {
        Self(Some(snapshot))
    }
}

impl std::ops::Deref for Doc {
    type Target = Fem2dSnapshot;
    fn deref(&self) -> &Fem2dSnapshot {
        self.0.as_ref().expect("snapshot present")
    }
}

impl Drop for Doc {
    fn drop(&mut self) {
        let Some(snapshot) = self.0.take() else { return };
        let mut owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(snapshot).ok().expect("controlled retirement admits the snapshot");
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 10_000_000, maximum_copy_bytes: 256 * 1048576, maximum_capacity_bytes: 256 * 1048576, maximum_release_bytes: 256 * 1048576, maximum_depth: 128 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), grant, || Some(1), u64::MAX, 1_000_000);
        caller.cancel().cancel_now();
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            caller.turn(grant, |cx| {
                let body = grant.maximum_copy_bytes;
                close_original_effect_step(cx, owner.selected_demand(body)?, |effect| owner.step(body, effect))
            }).expect("funded retirement step");
        }
        assert!(owner.terminal_is_empty(), "fixture snapshot retired");
        caller.retire(grant);
    }
}
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::FEM2D_UTILITY_SELECT_DIRECT;

/// 📊️ One results scene rendered straight off a document and a window configuration.
///
/// No live app: a `VcsArtifactApp` that has opened a document owes the store a terminal close, and
/// the framework's own fixture close walks a one-item budget the demo-sized store does not fit. A
/// render law needs neither — `render` is a pure function of the snapshot, the display, the window
/// configuration and the interaction snapshot.
fn results_node(doc: &Fem2dSnapshot, display: &ResultDisplay, window: &config::Fem2dResultsWindowConfig, labels: &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels) -> BuiltNode {
    render(doc, display, &Viewport2d::default(), window, &semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::Fem2dInteractionSnapshot::default(), None, None, None, FEM2D_UTILITY_SELECT_DIRECT, labels, semio_plugin::Locale::En).expect("fixture surface admission")
}

/// 🏷️ The DOM caption lines above the canvas, in reading order.
fn results_captions(doc: &Fem2dSnapshot, display: &ResultDisplay, window: &config::Fem2dResultsWindowConfig, labels: &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels) -> Vec<String> {
    let node = results_node(doc, display, window, labels);
    node.children.iter().filter_map(|child| match &child.component {
        semio_ui_contract::Component::Text(props) => Some(props.value.0.as_str().to_owned()),
        _ => None,
    }).collect()
}

fn results_scene(doc: &Fem2dSnapshot, display: &ResultDisplay, window: &config::Fem2dResultsWindowConfig) -> Canvas2dScene {
    let column = results_node(doc, display, window, &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN);
    let node = column.children.iter().last().and_then(|stack| stack.children.iter().next()).expect("caption column ends in the scene stack holding the canvas surface");
    let semio_ui_contract::Component::Surface(props) = &node.component else { panic!("expected canvas surface") };
    assert_eq!(props.kind, semio_ui_contract::SurfaceKind::Canvas2d);
    let mut scene: Canvas2dScene = semio_ui_scene::decode(props).expect("decode canvas scene spine");
    for carrier in node.children.iter() {
        let mut payload = String::new();
        append_lane_text(carrier, &mut payload);
        assert!(scene.merge_carrier(carrier.key.as_str(), payload.as_str()));
    }
    scene
}

fn append_lane_text(node: &BuiltNode, payload: &mut String) {
    if let semio_ui_contract::Component::Text(text) = &node.component {
        payload.push_str(&text.packed_payload());
    }
    for child in node.children.iter() {
        append_lane_text(child, payload);
    }
}

fn result_placeholder(node: &BuiltNode) -> &str {
    let semio_ui_contract::Component::Text(props) = &node.component else { panic!("expected analysis placeholder") };
    props.value.0.as_str()
}

fn demo() -> Doc {
    Doc::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"))
}

#[semio_framework_async_macros::async_test]
async fn renders_fem2d_results_scene() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: None, mode: DisplayMode::Static }, &config::Fem2dResultsWindowConfig::default());
    assert!(scene.layers_json.contains("deformed-"), "the Canvas2d surface draws the solved structure");
}

#[semio_framework_async_macros::async_test]
async fn results_window_surfaces_solver_error_without_panicking_2d() {
    let empty = Doc::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem2d_snapshot());
    let node = render(&empty, &ResultDisplay { source_id: None, mode: DisplayMode::Static }, &Viewport2d::default(), &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::Fem2dInteractionSnapshot::default(), None, None, None, FEM2D_UTILITY_SELECT_DIRECT, &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("a refused analysis still admits a surface");
    assert!(!result_placeholder(&node).is_empty(), "a document the solver refuses surfaces its message instead of panicking");
}

#[semio_framework_async_macros::async_test]
async fn results_window_buckling_with_no_load_case_shows_placeholder_2d() {
    let doc = Doc::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem2d_snapshot());
    let display = ResultDisplay { source_id: None, mode: DisplayMode::Buckling(0) };
    let camera = Viewport2d::default();
    let node = render(&doc, &display, &camera, &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::Fem2dInteractionSnapshot::default(), None, None, None, FEM2D_UTILITY_SELECT_DIRECT, &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN, semio_plugin::Locale::En).expect("fixture surface admission");
    assert_eq!(result_placeholder(&node), "No load case defined");
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_contour_for_region() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Static }, &config::Fem2dResultsWindowConfig::default());
    assert!(scene.layers_json.contains("fill"), "expected filled-path contour layers for the region's Tri3Cst elements: {}", scene.layers_json);
    assert!(scene.layers_json.contains("contour-"), "expected contour-prefixed layer ids: {}", scene.layers_json);
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_reaction_labels_2d() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Static }, &config::Fem2dResultsWindowConfig::default());
    let layers: Vec<serde_json::Value> = serde_json::from_str(&scene.layers_json).expect("layers json");
    assert!(layers.iter().any(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("reaction-"))));
    for layer in layers.iter().filter(|layer| layer["text"].is_object()) {
        assert_eq!(layer["text"]["fontFamily"], "Share Tech Mono", "{layer}");
        assert_eq!(layer["fill"]["color"].as_array().map(Vec::len), Some(4), "{layer}");
    }
}

#[test]
fn mounted_reaction_labels_use_the_supported_dofs() {
    let field = |node_id: &str, reaction| NodeLiveField { node_id: node_id.into(), displacement: [0.0; 2], residual: [0.0; 2], reaction, contour: 0.0, mode_shape: [0.0; 2] };
    let fields = [field("p8", [100.0, 12000.0]), field("p8_l1", [100.0, 900.0])];
    let layers = mounted_reaction_labels(&demo(), fields.iter(), 1.0);
    let json = semio_framework_pack_json::to_string(&Value::Array(layers));
    let layers: Vec<serde_json::Value> = serde_json::from_str(&json).expect("layers json");
    assert_eq!(layers.len(), 1, "{json}");
    assert_eq!(layers[0]["id"], "reaction-p8-Ty");
    assert_eq!(layers[0]["text"]["content"], "Ty: 12000 N");
}

#[test]
fn reaction_labels_distinguish_force_and_moment_units() {
    let reactions = [("n1", Dof::Ty, 12.0), ("n1", Dof::Rz, -40.0)];
    let layers = reaction_labels(&demo(), reactions.into_iter(), 1.0);
    let json = semio_framework_pack_json::to_string(&Value::Array(layers));
    let layers: Vec<serde_json::Value> = serde_json::from_str(&json).expect("layers json");
    assert_eq!(layers[0]["text"]["content"], "Ty: 12 N");
    assert_eq!(layers[1]["text"]["content"], "Rz: -40 N·m");
}

/// 📍️ LAW: multiple DOFs at one support node stack vertically instead of sharing one transform.
#[semio_framework_async_macros::async_test]
async fn reaction_labels_at_one_node_use_distinct_positions() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Static }, &config::Fem2dResultsWindowConfig::default());
    let layers: Vec<serde_json::Value> = serde_json::from_str(&scene.layers_json).expect("layers json");
    let mut by_node: std::collections::HashMap<String, Vec<f64>> = std::collections::HashMap::new();
    for layer in layers {
        let id = layer.get("id").and_then(|value| value.as_str()).unwrap_or("");
        if !id.starts_with("reaction-") {
            continue;
        }
        let transform = layer.get("transform").and_then(|value| value.as_array()).expect("text transform");
        let y = transform[5].as_f64().expect("transform ty");
        let node_id = id.strip_prefix("reaction-").and_then(|rest| rest.rsplit_once('-')).map(|(node, _)| node).expect("reaction id");
        by_node.entry(node_id.to_string()).or_default().push(y);
    }
    for (node, ys) in by_node {
        if ys.len() < 2 {
            continue;
        }
        let distinct = ys.iter().fold(std::collections::HashSet::new(), |mut set, y| {
            set.insert(y.to_bits());
            set
        })
        .len();
        assert_eq!(distinct, ys.len(), "node {node} reaction labels must not overlap vertically: {ys:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn place_reaction_label_stacks_then_avoids_overlap() {
    let mut placed = Vec::new();
    let (x0, y0) = place_reaction_label(40.0, 50.0, 0, "Tx: 100 N", &mut placed);
    let (x1, y1) = place_reaction_label(40.0, 50.0, 1, "Ty: 200 N", &mut placed);
    assert_eq!(x0, x1);
    assert!(y1 > y0, "second dof at the same node sits below the first");
    let (x2, y2) = place_reaction_label(42.0, 51.0, 0, "Tx: 300 N", &mut placed);
    assert!(y2 > y0 || x2 != x0 || (y2 - y0).abs() > 1e-6, "nearby nodes nudge apart when stacked positions would collide");
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_modal_mode_shape_2d() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: None, mode: DisplayMode::Modal(0) }, &config::Fem2dResultsWindowConfig::default());
    let captions = results_captions(&demo(), &ResultDisplay { source_id: None, mode: DisplayMode::Modal(0) }, &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN);
    assert!(captions.iter().any(|caption| caption.starts_with("Mode 1:") && caption.ends_with(" Hz")), "expected the mode's frequency caption: {captions:?}");
    assert!(!scene.layers_json.contains("Modal analysis error"), "unexpected modal error: {}", scene.layers_json);
}

#[semio_framework_async_macros::async_test]
async fn results_window_renders_buckling_mode_shape_2d() {
    let scene = results_scene(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Buckling(0) }, &config::Fem2dResultsWindowConfig::default());
    let captions = results_captions(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Buckling(0) }, &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN);
    assert!(captions.iter().any(|caption| caption.starts_with("Buckling mode 1: Factor ")), "expected the mode's load-factor caption: {captions:?}");
    assert!(!scene.layers_json.contains("Buckling analysis error"), "unexpected buckling error: {}", scene.layers_json);
}

/// 🏷️ LAW: the solve caption is DOM text a screen reader and the matrix can read, never a canvas
/// layer, and the stress legend still sits to the right of the model.
#[semio_framework_async_macros::async_test]
async fn results_captions_are_dom_text_and_legend_sits_beside_the_model() {
    let doc = demo();
    let (_, _, right) = model_scene_bounds(&doc);
    let dead = Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap());
    let labels = &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN;
    for display in [ResultDisplay { source_id: None, mode: DisplayMode::Modal(0) }, ResultDisplay { source_id: dead.clone(), mode: DisplayMode::Buckling(0) }, ResultDisplay { source_id: dead, mode: DisplayMode::Static }] {
        let window = config::Fem2dResultsWindowConfig::default();
        let scene = results_scene(&doc, &display, &window);
        let layers: Vec<serde_json::Value> = serde_json::from_str(&scene.layers_json).expect("layers json");
        for layer in &layers {
            let id = layer["id"].as_str().unwrap_or("");
            assert!(!["analysis-progress", "modal-caption", "buckling-caption", "eigen-result", "playback-caption"].contains(&id), "{id} is DOM text, not a canvas layer");
            if id.starts_with("legend-label") {
                let x = layer["transform"][4].as_f64().unwrap_or(f64::NAN);
                assert!(x > right, "{id} at x {x} must sit right of the model {right}");
            }
        }
    }
    assert!(!results_captions(&doc, &ResultDisplay { source_id: None, mode: DisplayMode::Modal(0) }, &config::Fem2dResultsWindowConfig::default(), labels).is_empty(), "the modal caption is DOM text");
}

/// 🌐️ LAW: the solve caption reaches the accessible tree in both languages and from one source: a
/// frame without live fields reads the pending word of the requested label set.
#[semio_framework_async_macros::async_test]
async fn results_caption_is_localized_dom_text_2d() {
    use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;
    let doc = demo();
    let playing = config::Fem2dResultsWindowConfig { animation: FemResultsAnimation { phase: 0.42, playing: true, ..FemResultsAnimation::default() }, ..config::Fem2dResultsWindowConfig::default() };
    for labels in [&Fem2dLabels::NATIVE_EN, &Fem2dLabels::NATIVE_DE] {
        let display = ResultDisplay { source_id: None, mode: DisplayMode::Modal(0) };
        let captions = results_captions(&doc, &display, &playing, labels);
        assert!(captions.first().is_some_and(|caption| caption.starts_with(labels.mode_shape.as_str())), "{captions:?}");
        assert_eq!(captions.last().map(String::as_str), playback_caption(&playing.animation, labels).as_deref());
    }
    assert_ne!(Fem2dLabels::NATIVE_EN.pending.as_str(), Fem2dLabels::NATIVE_DE.pending.as_str());
}

#[semio_framework_async_macros::async_test]
async fn interpolate_at_value_falls_back_to_midpoint_when_values_equal() {
    let (point, value) = interpolate_at_value(((0.0, 0.0), 5.0), ((10.0, 20.0), 5.0), 5.0);
    assert_eq!(point, (5.0, 10.0));
    assert_eq!(value, 5.0);
}

#[semio_framework_async_macros::async_test]
async fn clip_by_value_empty_polygon_returns_empty() {
    assert!(clip_by_value(&[], 0.0, true).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn clip_by_value_keeps_only_the_requested_half_plane() {
    let poly: Vec<ValuedPoint> = vec![((0.0, 0.0), 0.0), ((10.0, 0.0), 10.0), ((0.0, 10.0), 0.0)];
    let above = clip_by_value(&poly, 5.0, true);
    assert!(above.len() >= 3 && above.iter().all(|(_, v)| *v >= 5.0 - 1e-9));
    let below = clip_by_value(&poly, 5.0, false);
    assert!(below.len() >= 3 && below.iter().all(|(_, v)| *v <= 5.0 + 1e-9));
}

//#region 🔖️Animation
use semio_s_fem_app_surface::FemResultsAnimation;
use semio_s_fem_app_surface::FemWaveform;

fn animated_scene(animation: FemResultsAnimation, mode: DisplayMode) -> Canvas2dScene {
    let doc = demo();
    let window = config::Fem2dResultsWindowConfig { animation, ..config::Fem2dResultsWindowConfig::default() };
    let display = ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode };
    results_scene(&doc, &display, &window)
}

/// 〰️ LAW: the phase actually moves the structure — a sine frame at quarter phase is a different
/// scene from the zero-crossing at phase 0, and the reaction read-outs ride the same factor.
#[semio_framework_async_macros::async_test]
async fn results_window_static_scene_follows_the_playback_phase() {
    let sine = FemResultsAnimation { waveform: FemWaveform::Sine, ..FemResultsAnimation::default() };
    let peak = animated_scene(FemResultsAnimation { phase: 0.25, ..sine }, DisplayMode::Static);
    let rest = animated_scene(FemResultsAnimation { phase: 0.0, ..sine }, DisplayMode::Static);
    assert_ne!(peak.layers_json, rest.layers_json, "phase 0.25 and phase 0 must not draw the same frame");
    let trough = animated_scene(FemResultsAnimation { phase: 0.75, ..sine }, DisplayMode::Static);
    assert_ne!(peak.layers_json, trough.layers_json, "a sine swings through both signs");
}

/// 🎞️ LAW: the default (still) window draws the FULL deformation — the pre-playback behaviour.
#[semio_framework_async_macros::async_test]
async fn results_window_default_animation_draws_the_full_deformation() {
    let still = animated_scene(FemResultsAnimation::default(), DisplayMode::Static);
    let full = animated_scene(FemResultsAnimation { phase: 1.0, ..FemResultsAnimation::default() }, DisplayMode::Static);
    assert_eq!(still.layers_json, full.layers_json);
    assert!(results_captions(&demo(), &ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Static }, &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN).is_empty(), "a still window shows no transport read-out");
}

/// 📐️ Two retained triangles paint their shared edge once and omit edges without solved endpoints.
#[test]
fn mounted_region_deformation_uses_shared_edges_and_published_points() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧭️mounted-region-deformation.json")).unwrap();
    let points: Vec<(String, (f64, f64), bool)> = serde_json::from_value(fixture["points"].clone()).unwrap();
    let points = points.iter().map(|(id, position, published)| (id.as_str(), (*position, *published))).collect();
    let triangles: Vec<[String; 3]> = serde_json::from_value(fixture["triangles"].clone()).unwrap();
    let triangles = triangles.iter().map(|ids| ids.each_ref().map(String::as_str));
    let layers = mounted_region_deformation_layers(triangles, &points);
    let encoded = semio_framework_pack_json::to_string(&Value::Array(layers));
    let decoded: Vec<serde_json::Value> = serde_json::from_str(&encoded).unwrap();
    let edges: Vec<[[f64; 2]; 2]> = decoded.iter().map(|layer| serde_json::from_value(layer["points"].clone()).unwrap()).collect();
    let expected: Vec<[[f64; 2]; 2]> = serde_json::from_value(fixture["edges"].clone()).unwrap();
    assert_eq!(edges, expected);
    assert!(decoded.iter().all(|layer| layer["color"] == "#f472b6"));
}

/// ⏯️ LAW: a running window carries its own phase/speed read-out.
#[semio_framework_async_macros::async_test]
async fn results_window_running_scene_carries_a_transport_caption() {
    let animation = FemResultsAnimation { phase: 0.42, playing: true, ..FemResultsAnimation::default() };
    let window = config::Fem2dResultsWindowConfig { animation, ..config::Fem2dResultsWindowConfig::default() };
    let display = ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Static };
    let captions = results_captions(&demo(), &display, &window, &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN);
    assert_eq!(captions, vec!["Phase 0.42 · ▶ 0.5 Hz".to_owned()]);
}

/// 🎵️ LAW: the mode-shape views read the SAME waveform amplitude the static view does — half the
/// phase is half the amplitude, and a sine trough swings the mode the other way.
///
/// Asserted on the scale the render feeds `fem2d_deformed_shape_layers`, not on the drawn bytes: the
/// demo's first eigenmode is a slab mode whose frame nodes barely move, so its polylines are
/// byte-identical at every amplitude and a pixel comparison would prove nothing either way.
#[semio_framework_async_macros::async_test]
async fn results_window_mode_shapes_follow_the_playback_phase() {
    let doc = demo();
    let full = mode_shape_scale(&doc, FemResultsAnimation::default().amplitude());
    assert!(full > 0.0, "the demo has a non-degenerate extent");
    assert!((mode_shape_scale(&doc, FemResultsAnimation { phase: 0.5, ..FemResultsAnimation::default() }.amplitude()) - full / 2.0).abs() < 1e-9);
    let trough = FemResultsAnimation { phase: 0.75, waveform: FemWaveform::Sine, ..FemResultsAnimation::default() };
    assert!(mode_shape_scale(&doc, trough.amplitude()) < 0.0, "a sine trough swings the mode the other way");
}

/// ⏯️ LAW: a running mode-shape window carries the same transport read-out the static view does.
#[semio_framework_async_macros::async_test]
async fn results_window_mode_shapes_carry_the_transport_caption_while_playing() {
    let window = config::Fem2dResultsWindowConfig { animation: FemResultsAnimation { phase: 0.42, playing: true, ..FemResultsAnimation::default() }, ..config::Fem2dResultsWindowConfig::default() };
    let display = ResultDisplay { source_id: Some(semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "dead").unwrap()), mode: DisplayMode::Modal(0) };
    let captions = results_captions(&demo(), &display, &window, &semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels::NATIVE_EN);
    assert!(captions.iter().any(|caption| caption.starts_with("Phase ")), "{captions:?}");
    assert!(captions.iter().any(|caption| caption.starts_with("Mode 1:")), "{captions:?}");
}

/// 🧠️ LAW: one revision is solved ONCE however many frames playback draws over it, and a new
/// revision drops the old entry instead of growing a second one.
#[semio_framework_async_macros::async_test]
async fn results_cache_solves_one_revision_once_and_evicts_the_previous() {
    let doc = demo();
    reset_results_cache();
    let key = Some((7_u32, [1_u8; 32]));
    for _ in 0..30 {
        let cases = with_static_results(&doc, key, |results| results.len()).expect("static results");
        assert!(cases > 0);
    }
    assert_eq!(results_solve_count(), 1, "thirty playback frames over one revision cost one solve");
    with_mode_values(&doc, key, ModeKey::Modal(0), |(frequency, _)| assert!(*frequency > 0.0)).expect("modal values");
    with_mode_values(&doc, key, ModeKey::Modal(0), |(frequency, _)| assert!(*frequency > 0.0)).expect("modal values");
    assert_eq!(results_solve_count(), 2, "the mode shape is solved once too");
    let moved = Some((7_u32, [2_u8; 32]));
    with_static_results(&doc, moved, |results| results.len()).expect("static results");
    assert_eq!(results_solve_count(), 3, "a moved revision re-solves");
    RESULTS_CACHE.with(|cache| {
        let cache = cache.borrow();
        let entry = cache.as_ref().expect("one resident entry");
        assert_eq!(entry.key, moved.expect("key"));
        assert!(entry.modes.is_empty(), "the previous revision's mode shapes are dropped, never kept alongside");
    });
    reset_results_cache();
    with_static_results(&doc, None, |results| results.len()).expect("static results");
    with_static_results(&doc, None, |results| results.len()).expect("static results");
    assert_eq!(results_solve_count(), 2, "a render outside any operation never caches");
    reset_results_cache();
}
//#endregion 🔖️Animation

/// 🌐️ LAW: the fault caption of an empty document is worded by the requested locale's label set, never a literal.
#[semio_framework_async_macros::async_test]
async fn no_load_case_fault_follows_the_requested_locale_2d() {
    use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;
    let empty = Doc::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem2d_snapshot());
    for labels in [&Fem2dLabels::NATIVE_EN, &Fem2dLabels::NATIVE_DE] {
        let node = render(&empty, &ResultDisplay { source_id: None, mode: DisplayMode::Static }, &Viewport2d::default(), &config::Fem2dResultsWindowConfig::default(), &semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::Fem2dInteractionSnapshot::default(), None, None, None, FEM2D_UTILITY_SELECT_DIRECT, labels, semio_plugin::Locale::En).expect("fixture surface admission");
        assert_eq!(result_placeholder(&node), labels.no_load_case.as_str());
    }
    assert_ne!(Fem2dLabels::NATIVE_EN.no_load_case.as_str(), Fem2dLabels::NATIVE_DE.no_load_case.as_str());
}

/// 🧪️ LAW: a frame drawn from a previous revision's generation names the pending update in both languages and a current frame stays unmarked.
#[test]
fn a_stale_generation_is_captioned_as_updating_in_both_languages() {
    use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;
    let en = stale_caption("Converged", true, &Fem2dLabels::NATIVE_EN);
    let de = stale_caption("Konvergiert", true, &Fem2dLabels::NATIVE_DE);
    assert_eq!(en, "Updating results… · Converged");
    assert_eq!(de, "Ergebnisse werden aktualisiert… · Konvergiert");
    assert_eq!(stale_caption("Converged", false, &Fem2dLabels::NATIVE_EN), "Converged");
}

/// 🌐️ LAW: the superseded status is spelled in both locales, differs between them and is never the failure noun.
#[test]
fn the_superseded_status_is_localized_and_is_not_the_failure_noun() {
    use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;
    assert_ne!(Fem2dLabels::NATIVE_EN.superseded.as_str(), Fem2dLabels::NATIVE_DE.superseded.as_str());
    for labels in [&Fem2dLabels::NATIVE_EN, &Fem2dLabels::NATIVE_DE] {
        assert!(!labels.superseded.as_str().is_empty());
        assert_ne!(labels.superseded.as_str(), labels.failed.as_str());
    }
}

/// 🧭️ LAW: every unsolved eigen outcome of the language-agnostic vector `🧭️eigen-outcome` (no load, tension dominated, not converged, index beyond the available modes) composes its own English and German 2D caption with the analysis name, the available count and the typed code, and no two outcomes share a caption.
#[test]
fn every_unsolved_eigen_outcome_has_its_own_localized_caption_and_code_2d() {
    use semio_s_artifact_fem_2d_editor_session::editor::fem2d::session::EigenOutcome;
    use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::Fem2dLabels;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🧪️tests/🧫️fixtures/🧭️eigen-outcome/🔣️.json")).unwrap();
    let mut seen = Vec::new();
    for case in corpus["carriers"].as_array().unwrap() {
        let outcome = EigenOutcome::from_carrier(case["carrier"].as_f64().unwrap());
        assert_eq!(outcome.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        for (language, labels) in [("en", &Fem2dLabels::NATIVE_EN), ("de", &Fem2dLabels::NATIVE_DE)] {
            let caption = outcome.caption(case["index"].as_u64().unwrap() as usize, &eigen_caption_terms(labels, case["analysis"] == "buckling"));
            for needle in case["captionContains"][language].as_array().unwrap() {
                assert!(caption.contains(needle.as_str().unwrap()), "{} ({language}) lacks {needle}: {caption}", case["name"]);
            }
            seen.push(caption);
        }
    }
    let mut unique = seen.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), seen.len(), "every outcome and language composes its own caption");
}
