use semio_s_artifact_layout_layout_editor_commands::canvas::marquee::visible;
use semio_s_artifact_layout_layout_editor_commands::canvas::snap::{candidates, lines, SNAP_TOLERANCE_PX};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, LayoutRect};

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

fn rect(id: &str, layer: &str, [x, y, width, height]: [f64; 4], visible: Option<bool>) -> Frame {
    Frame::Rect { id: id.into(), layer_id: layer.into(), bounds: LayoutBounds { x, y, width, height, rotation: 0.0 }, locked: None, visible, fill: None, stroke: None }
}

/// 🧱️ A one-page document holding the fixture's page chrome and frames.
fn document(fixture: &serde_json::Value) -> LayoutSnapshot {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let chrome = &fixture["page"];
    let page = &mut document.pages[0];
    (page.width, page.height, page.parent_page_id) = (number(&chrome["width"]), number(&chrome["height"]), None);
    let margin = |side: &str| number(&chrome["margins"][side]);
    (page.margins.top, page.margins.right, page.margins.bottom, page.margins.left) = (margin("top"), margin("right"), margin("bottom"), margin("left"));
    (page.columns.count, page.columns.gutter) = (chrome["columns"]["count"].as_u64().unwrap() as u32, number(&chrome["columns"]["gutter"]));
    page.guides = chrome["guides"].as_array().unwrap().iter().map(|guide| LayoutRect { x: number(&guide["x"]), y: number(&guide["y"]), width: number(&guide["w"]), height: number(&guide["h"]) }).collect();
    page.layers.clear();
    page.frames = fixture["frames"].as_array().unwrap().iter().map(|frame| rect(frame["id"].as_str().unwrap(), "layer", [number(&frame["x"]), number(&frame["y"]), number(&frame["w"]), number(&frame["h"])], frame["visible"].as_bool())).collect();
    (document.grid.baseline_grid, document.grid.baseline_offset, document.grid.snap_to_baseline) = (number(&chrome["baseline"]["grid"]), number(&chrome["baseline"]["offset"]), chrome["baseline"]["snap"].as_bool().unwrap());
    document
}

/// 🐌️ The nearest correction of any anchor to any candidate line, looking at every line.
fn brute(lines: &[[f64; 3]], anchors: [f64; 3], tolerance: f64) -> Option<f64> {
    anchors.iter().flat_map(|anchor| lines.iter().map(move |line| (line[0] - anchor, line[0]))).filter(|(delta, _)| delta.abs() <= tolerance).min_by(|a, b| (a.0.abs(), a.1).partial_cmp(&(b.0.abs(), b.1)).unwrap()).map(|best| best.0)
}

/// 📏️ Every candidate line of the first page per axis.
fn all_lines(document: &LayoutSnapshot, excluded: &[String]) -> [Vec<[f64; 3]>; 2] {
    let page = &document.pages[0];
    let mut all = lines(document, page, None);
    for frame in page.frames.iter().filter(|frame| visible(document, page, frame) && !excluded.iter().any(|id| id == frame.id())) {
        let b = frame.bounds();
        all[0].extend([b.x, b.x + b.width / 2.0, b.x + b.width].map(|at| [at, b.y, b.y + b.height]));
        all[1].extend([b.y, b.y + b.height / 2.0, b.y + b.height].map(|at| [at, b.x, b.x + b.width]));
    }
    all
}

#[test]
fn snap_results_match_the_fixture_and_a_brute_force() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let document = document(&fixture);
    let excluded: Vec<String> = fixture["exclude"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
    let index = candidates(&document, &document.pages[0], &excluded, None);
    for case in fixture["cases"].as_array().unwrap() {
        let b: Vec<f64> = case["box"].as_array().unwrap().iter().map(number).collect();
        let zoom = number(&case["zoom"]);
        let anchors = [[b[0], b[0] + b[2] / 2.0, b[0] + b[2]], [b[1], b[1] + b[3] / 2.0, b[1] + b[3]]];
        let snapped = index.snap_moving([&anchors[0], &anchors[1]], Some([b[0], b[1], b[2], b[3]]), None, SNAP_TOLERANCE_PX, zoom);
        for axis in 0..2 {
            let expected = case["delta"][axis].as_f64().unwrap_or(0.0);
            assert!((snapped.delta[axis] - expected).abs() < 1e-9, "{} axis {axis}: {:?}", case["name"], snapped);
        }
        assert_eq!(snapped.guides.is_empty(), case["delta"][0].is_null() && case["delta"][1].is_null(), "{}: a snap shows its guide lines", case["name"]);
    }
    let all = all_lines(&document, &excluded);
    let mut state = 11u64;
    let mut next = |span: f64| { state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (state >> 33) as f64 / (1u64 << 31) as f64 * span };
    for _ in 0..2_000 {
        let anchors = [[next(600.0), next(600.0), next(600.0)], [next(800.0), next(800.0), next(800.0)]];
        let snapped = index.snap([&anchors[0], &anchors[1]], None, SNAP_TOLERANCE_PX, 1.0);
        for axis in 0..2 {
            assert!((snapped.delta[axis] - brute(&all[axis], anchors[axis], SNAP_TOLERANCE_PX).unwrap_or(0.0)).abs() < 1e-9, "{anchors:?}");
        }
    }
}
