//! 🧪️ The text and shape tools against the fixture the React host reads.
use super::super::{PixelKeyInput, PixelKeyOutcome, RasterHost};
use super::ContentEdit;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🔤️content/🧪️tests/🧫️fixtures/🔣️.json");

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn pair(value: &Value) -> [f64; 2] {
    [number(&value[0]), number(&value[1])]
}

fn host(fixture: &Value, utility: &str) -> RasterHost {
    let mut document = fixture["document"].clone();
    document["schema"] = Value::from("raster.document");
    let mut host = RasterHost::new();
    host.set_size(number(&fixture["size"]["width"]) as u32, number(&fixture["size"]["height"]) as u32, 1.0);
    host.set_camera(number(&fixture["camera"]["x"]), number(&fixture["camera"]["y"]), number(&fixture["camera"]["zoom"]));
    host.sync_document_json(&document.to_string()).expect("fixture document");
    host.set_active_utility(utility);
    host
}

fn drag(host: &mut RasterHost, start: [f64; 2], end: [f64; 2]) -> Option<ContentEdit> {
    let (sx, sy) = host.world_to_screen_point(start[0], start[1]);
    let (ex, ey) = host.world_to_screen_point(end[0], end[1]);
    host.pointer_down_screen(sx, sy, 0);
    host.pointer_move_screen(ex, ey);
    host.pointer_up_screen(ex, ey);
    host.take_content_edit()
}

#[test]
fn text_clicks_open_the_layer_under_the_point_or_a_new_text() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let mut host = host(&fixture, "addText");
    for click in fixture["clicks"].as_array().expect("clicks") {
        let point = pair(&click["point"]);
        assert_eq!(drag(&mut host, point, point), Some(ContentEdit::BeginText { id: click["id"].as_str().expect("id").into() }));
    }
}

#[test]
fn shape_drags_add_the_snapped_shape() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let mut host = host(&fixture, "addShape");
    for case in fixture["shapes"].as_array().expect("shapes") {
        let args = &case["args"];
        host.set_shape_kind(case["kind"].as_str().expect("kind"));
        let Some(ContentEdit::AddShape { shape, start, end }) = drag(&mut host, pair(&case["start"]), pair(&case["end"])) else { panic!("shape edit") };
        assert_eq!(shape, args["shape"].as_str().expect("shape"));
        assert_eq!([start, end], [[number(&args["x1"]), number(&args["y1"])], [number(&args["x2"]), number(&args["y2"])]]);
    }
}

#[test]
fn keyboard_marks_a_corner_and_adds_the_shape() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let mut host = host(&fixture, "addShape");
    let [x, y] = [number(&fixture["camera"]["x"]), number(&fixture["camera"]["y"])];
    let press = |host: &mut RasterHost, key: &str, shift: bool| host.pixel_key_down(&PixelKeyInput { key, shift, ..Default::default() }, "en", true);
    assert_eq!(press(&mut host, "ArrowRight", true), PixelKeyOutcome::Consumed);
    assert_eq!(press(&mut host, "ArrowDown", true), PixelKeyOutcome::Consumed);
    assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Edit);
    assert_eq!(host.take_content_edit(), Some(ContentEdit::AddShape { shape: "rectangle", start: [x, y], end: [x + 10.0, y + 10.0] }));
    press(&mut host, "ArrowLeft", true);
    assert_eq!(press(&mut host, "Escape", false), PixelKeyOutcome::Consumed);
    assert!(!host.content_cancel());
}
