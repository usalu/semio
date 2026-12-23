//! ⏱️ Latency bench of the drawing editor's document-sized work on generated documents: canvas record serialisation,
//! interaction topologies, layer lookups, selection eligibility and snapping. The millisecond budgets in the fixture are
//! targets until a release run has measured them; they assert in release builds only, and the JSON report goes to
//! `SEMIO_LATENCY_REPORT_DIR` or the temporary directory. Run with `--release -- --ignored`.

use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::selection_actions::SelectionActionEligibility;
use semio_s_artifact_draw_drawing_editor_interaction::{drawing_interaction_topology, drawing_point_topology};
use semio_s_artifact_draw_drawing_geometry::snapping::{SnapIndex, SNAP_TOLERANCE_PX};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, DrawingTransform, FillStyle, PathSegment};
use std::hint::black_box;
use std::time::Instant;

const SAMPLES: usize = 20;
const SNAP_CHUNK: usize = 16_384;
const SELECTED: usize = 256;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../🧫️fixtures/🐘️large-document/🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

/// 🐘️ A document of `layers` filled squares in rows of the fixture's `columns`, one path layer each.
pub fn generated_document(spec: &serde_json::Value, layers: usize) -> DrawingSnapshot {
    let (columns, spacing, edge) = (spec["columns"].as_u64().unwrap() as usize, number(&spec["spacing"]), number(&spec["edge"]));
    let mut document = semio_s_artifact_draw_drawing_model::default_drawing_document("generated", None);
    document.layers = (0..layers)
        .map(|index| {
            let name = format!("layer-{index}");
            let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [edge, 0.0] }, PathSegment::Line { to: [edge, edge] }, PathSegment::Line { to: [0.0, edge] }, PathSegment::Close];
            let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(DrawingIdentity::admit(name.clone().into()).expect("generated identity"), &name, segments.into());
            let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
            base.transform = DrawingTransform { x: (index % columns) as f64 * spacing, y: (index / columns) as f64 * spacing, ..semio_s_artifact_draw_drawing_model::default_drawing_transform() };
            base.attributes.fill = Some(FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] });
            layer
        })
        .collect::<Vec<_>>()
        .into();
    document
}

/// 📦️ The world rectangle `[x0, y0, x1, y1]` of one generated layer.
fn bounds(layer: &DrawingLayerNode) -> [f64; 4] {
    let DrawingLayerNode::Path(path) = layer else { panic!("generated documents hold paths only") };
    let [a, b, c, d, e, f] = semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&path.base.transform);
    path.segments.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], segment| match segment {
        PathSegment::Move { to: [x, y] } | PathSegment::Line { to: [x, y] } => {
            let (x, y) = (a * x + c * y + e, b * x + d * y + f);
            [x0.min(x), y0.min(y), x1.max(x), y1.max(y)]
        }
        _ => [x0, y0, x1, y1],
    })
}

#[test]
fn generated_documents_match_the_fixture() {
    let spec = fixture();
    for case in spec["cases"].as_array().unwrap() {
        let layers = case["layers"].as_u64().unwrap() as usize;
        let document = generated_document(&spec, layers);
        let (mut anchors, mut segments) = (0, 0);
        for layer in &document.layers {
            let DrawingLayerNode::Path(path) = layer else { panic!("generated documents hold paths only") };
            segments += path.segments.len();
            anchors += path.segments.iter().filter(|segment| !matches!(segment, PathSegment::Close)).count();
        }
        assert_eq!((document.layers.len(), anchors as u64, segments as u64), (layers, case["anchors"].as_u64().unwrap(), case["segments"].as_u64().unwrap()));
        let last = bounds(document.layers.get(layers - 1).unwrap());
        assert_eq!(serde_json::to_value(last).unwrap(), serde_json::json!(case["lastBounds"].as_array().unwrap().iter().map(number).collect::<Vec<_>>()));
    }
}

fn p95<T>(mut work: impl FnMut() -> T) -> f64 {
    let mut samples = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            black_box(work());
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect::<Vec<_>>();
    samples.sort_by(f64::total_cmp);
    samples[(SAMPLES * 95 / 100).min(SAMPLES - 1)]
}

/// 🎨️ The canvas records the window serialises for every repaint, over the generated layers.
fn canvas_records(document: &DrawingSnapshot) -> impl FnMut() -> usize + '_ {
    let owned = document
        .layers
        .iter()
        .map(|layer| {
            let DrawingLayerNode::Path(path) = layer else { panic!("generated documents hold paths only") };
            (path.base.id.to_string_owner(), semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&path.base.transform), path.segments.iter().cloned().collect::<Vec<_>>(), path.base.attributes.fill.as_ref())
        })
        .collect::<Vec<_>>();
    move || {
        let records = owned
            .iter()
            .map(|(id, transform, segments, fill)| {
                semio_s_artifact_draw_drawing_scene::view::canvas_record(&semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode {
                    id,
                    groups: &[],
                    transform: *transform,
                    segments: std::borrow::Cow::Borrowed(segments),
                    fill: *fill,
                    stroke: None,
                    opacity: 1.0,
                    blend_mode: "normal",
                    visible: true,
                    fill_rule: Some("nonzero"),
                    image: None,
                    crop: None,
                })
            })
            .collect::<Vec<_>>();
        semio_framework_pack_json::to_json_string(&records).len()
    }
}

#[test]
#[ignore = "latency bench: run in release with --ignored"]
fn drawing_latency_bench() {
    let spec = fixture();
    let targets = &spec["targets"];
    let mut report = Vec::new();
    let mut failed = Vec::new();
    for case in spec["cases"].as_array().unwrap() {
        let layers = case["layers"].as_u64().unwrap() as usize;
        let document = generated_document(&spec, layers);
        let ids = (0..SELECTED).map(|index| format!("layer-{}", layers - 1 - index)).collect::<Vec<_>>();
        let last = &ids[0];
        let boxes = document.layers.iter().map(|layer| bounds(layer)).map(|[x0, y0, x1, y1]| [x0, y0, x1 - x0, y1 - y0]).collect::<Vec<_>>();
        let mut index = SnapIndex::default();
        let mut snap_chunk = 0.0_f64;
        for chunk in boxes.chunks(SNAP_CHUNK) {
            let start = Instant::now();
            index.extend(chunk, &[]);
            snap_chunk = snap_chunk.max(start.elapsed().as_secs_f64() * 1000.0);
        }
        let snap_query = p95(|| index.snap_moving([&[601.0, 605.0, 609.0], &[601.0, 605.0, 609.0]], Some([601.0, 601.0, 8.0, 8.0]), Some(10.0), SNAP_TOLERANCE_PX, 1.0));
        let frame = p95(canvas_records(&document));
        let selected = semio_s_artifact_draw_drawing_model::selected_drawing_layers(&document, &ids);
        let measures = serde_json::json!({
            "layers": layers,
            "canvasRecordsMs": frame,
            "snapQueryMs": snap_query,
            "snapChunkMs": snap_chunk,
            "interactionTopologyMs": p95(|| drawing_interaction_topology(&document)),
            "pointTopologyMs": p95(|| drawing_point_topology(&document)),
            "findLastLayerMs": p95(|| semio_s_artifact_draw_drawing_model::find_drawing_layer(&document, last).is_some()),
            "lockedLastLayerMs": p95(|| semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(&document, last)),
            "selectedLayersMs": p95(|| semio_s_artifact_draw_drawing_model::selected_drawing_layers(&document, &ids).len()),
            "eligibilityMs": p95(|| SelectionActionEligibility::from_selection(&document, &selected, &ids)),
        });
        if layers as u64 == targets["layers"].as_u64().unwrap() {
            if snap_query + snap_chunk > number(&targets["pointerMoveMs"]) {
                failed.push(format!("pointer move {:.2} ms", snap_query + snap_chunk));
            }
            if frame > number(&targets["frameMs"]) {
                failed.push(format!("frame {frame:.2} ms"));
            }
        }
        report.push(measures);
    }
    let directory = std::env::var_os("SEMIO_LATENCY_REPORT_DIR").map_or_else(|| std::env::temp_dir().join("semio-realtime-qa"), std::path::PathBuf::from);
    std::fs::create_dir_all(&directory).unwrap();
    let release = !cfg!(debug_assertions);
    std::fs::write(directory.join("drawing-latency.json"), serde_json::to_string_pretty(&serde_json::json!({ "release": release, "targets": targets, "measures": report, "failures": failed })).unwrap()).unwrap();
    assert!(!release || failed.is_empty(), "{failed:?}");
}
