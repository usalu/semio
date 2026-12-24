use semio_s_artifact_layout_layout_editor_commands::canvas::marquee::{selectable, MarqueeIndex};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, Layer, LayoutBounds, Page};

/// 🧱️ A one-page document holding the fixture's layers and frames.
fn document(fixture: &serde_json::Value) -> LayoutSnapshot {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let page: &mut Page = &mut document.pages[0];
    (page.width, page.height, page.parent_page_id) = (number(&fixture["page"]["width"]), number(&fixture["page"]["height"]), None);
    page.layers = fixture["layers"].as_array().unwrap().iter().map(|layer| Layer { id: layer["id"].as_str().unwrap().into(), name: "Layer".into(), visible: layer["visible"].as_bool().unwrap(), locked: layer["locked"].as_bool().unwrap(), object_ids: Vec::new() }).collect();
    page.frames = fixture["frames"].as_array().unwrap().iter().map(|frame| Frame::Rect {
        id: frame["id"].as_str().unwrap().into(),
        layer_id: frame["layer"].as_str().unwrap().into(),
        bounds: LayoutBounds { x: number(&frame["x"]), y: number(&frame["y"]), width: number(&frame["w"]), height: number(&frame["h"]), rotation: number(&frame["rotation"]) },
        locked: frame["locked"].as_bool(),
        visible: frame["visible"].as_bool(),
        fill: None,
        stroke: None,
    }).collect();
    document
}

/// 🐌️ Every free frame whose outline and the rectangle share a point: a corner inside the other, or two crossing edges.
fn brute(document: &LayoutSnapshot, [ax, ay, bx, by]: [f64; 4]) -> Vec<String> {
    let page = &document.pages[0];
    let rect = [[ax.min(bx), ay.min(by)], [ax.max(bx), ay.min(by)], [ax.max(bx), ay.max(by)], [ax.min(bx), ay.max(by)]];
    let inside = |polygon: &[[f64; 2]; 4], point: [f64; 2]| {
        let sides: Vec<f64> = (0..4).map(|i| { let (a, b) = (polygon[i], polygon[(i + 1) % 4]); (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]) }).collect();
        sides.iter().all(|side| *side >= -1e-6) || sides.iter().all(|side| *side <= 1e-6)
    };
    let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let crosses = |a, b, c, d| side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0;
    page.frames.iter().filter(|frame| selectable(document, page, frame)).filter(|frame| {
        let bounds = frame.bounds();
        let (sin, cos) = bounds.rotation.sin_cos();
        let (cx, cy) = (bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0);
        let outline = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|[u, v]: [f64; 2]| { let (dx, dy) = (u * bounds.width, v * bounds.height); [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos] });
        outline.iter().any(|point| inside(&rect, *point)) || rect.iter().any(|point| inside(&outline, *point)) || (0..4).any(|i| (0..4).any(|j| crosses(outline[i], outline[(i + 1) % 4], rect[j], rect[(j + 1) % 4])))
    }).map(|frame| frame.id().to_owned()).collect()
}

fn hits(document: &LayoutSnapshot, rect: [f64; 4]) -> Vec<String> {
    let page = &document.pages[0];
    MarqueeIndex::new(document, page).query(rect).into_iter().map(|index| page.frames[index].id().to_owned()).collect()
}

#[test]
fn marquee_hits_match_the_fixture_and_a_brute_force() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let document = document(&fixture);
    for case in fixture["cases"].as_array().unwrap() {
        let rect: Vec<f64> = case["rect"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
        let rect = [rect[0], rect[1], rect[2], rect[3]];
        let expected: Vec<String> = case["hits"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        assert_eq!(hits(&document, rect), expected, "{}", case["name"]);
        assert_eq!(brute(&document, rect), expected, "brute force: {}", case["name"]);
    }
    let mut state = 7u64;
    let mut next = |span: f64| { state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (state >> 33) as f64 / (1u64 << 31) as f64 * span };
    for _ in 0..500 {
        let rect = [next(400.0), next(300.0), next(400.0), next(300.0)];
        assert_eq!(hits(&document, rect), brute(&document, rect), "{rect:?}");
    }
}
