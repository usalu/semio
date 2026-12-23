use super::{anchored, basis, content_affine, document_to_screen, fit, hits_point, hits_rect, pan, screen_to_document, visible_bounds, Rect, RotatedCamera};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn numbers<const COUNT: usize>(value: &Value) -> [f64; COUNT] {
    std::array::from_fn(|at| value[at].as_f64().unwrap())
}

fn camera(value: &Value) -> RotatedCamera {
    let number = |name: &str| value[name].as_f64().unwrap();
    RotatedCamera { x: number("x"), y: number("y"), zoom: number("zoom"), degrees: number("degrees") }
}

fn close(actual: &[f64], expected: &[f64]) {
    for (actual, expected) in actual.iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }
}

#[test]
fn fixture_points_bounds_and_fits() {
    let fixture = fixture();
    let viewport: [f64; 2] = numbers(&fixture["viewport"]);
    for case in fixture["points"].as_array().unwrap() {
        let (view, document, screen) = (camera(&case["camera"]), numbers::<2>(&case["document"]), numbers::<2>(&case["screen"]));
        close(&document_to_screen(view, viewport, document), &screen);
        close(&screen_to_document(view, viewport, screen), &document);
        let [a, b, c, d, e, f] = content_affine(view, viewport);
        close(&[a * document[0] + c * document[1] + e, b * document[0] + d * document[1] + f], &screen);
        close(&[a * d - b * c], &[view.zoom * view.zoom]);
    }
    for case in fixture["visible"].as_array().unwrap() {
        let bounds = visible_bounds(camera(&case["camera"]), viewport);
        close(&[bounds.x, bounds.y, bounds.width, bounds.height], &numbers::<4>(&case["bounds"]));
    }
    for case in fixture["fit"].as_array().unwrap() {
        let [x, y, width, height] = numbers::<4>(&case["content"]);
        let view = fit(Rect { x, y, width, height }, viewport, case["padding"].as_f64().unwrap(), case["degrees"].as_f64().unwrap(), numbers(&case["limits"]));
        let expected = camera(&case["camera"]);
        close(&[view.x, view.y, view.zoom, view.degrees], &[expected.x, expected.y, expected.zoom, expected.degrees]);
    }
}

#[test]
fn hits_pans_and_anchors() {
    let viewport = [800.0, 600.0];
    let view = RotatedCamera { x: 100.0, y: 50.0, zoom: 2.0, degrees: 90.0 };
    assert_eq!(basis(-270.0), (0.0, 1.0));
    assert!(hits_rect(view, viewport, [360.0, 320.0], Rect { x: 105.0, y: 65.0, width: 10.0, height: 10.0 }));
    assert!(hits_point(view, viewport, [363.0, 324.0], [110.0, 70.0], 5.0));
    let held = [123.0, 456.0];
    let document = screen_to_document(view, viewport, held);
    close(&document_to_screen(pan(view, viewport, [30.0, -12.0]), viewport, document), &[153.0, 444.0]);
    close(&document_to_screen(anchored(view, viewport, held, 3.0, 105.0), viewport, document), &held);
}
