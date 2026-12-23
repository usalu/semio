use super::{RasterContentImage, RasterContentRenderJob};
use semio_s_artifact_raster_raster_content::{RasterLayerContent, RasterShape, RasterStroke, RasterStrokePosition};

fn alpha(rendered: &RasterContentImage, x: i64, y: i64) -> u8 {
    let (column, row) = (x - i64::from(rendered.offset_x), y - i64::from(rendered.offset_y));
    if column < 0 || row < 0 || column >= i64::from(rendered.image.width) || row >= i64::from(rendered.image.height) {
        return 0;
    }
    rendered.image.pixels[(row as usize * rendered.image.width as usize + column as usize) * 4 + 3]
}

#[test]
fn shape_stroke_positions_match_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../✏️editor/🎮️commands/🖊️stroke/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["shapes"].as_array().unwrap() {
        let number = |key: &str| row["shape"][key].as_f64().unwrap();
        let shape = RasterShape::from_parts(row["shape"]["kind"].as_str().unwrap(), &[number("x"), number("y"), number("width"), number("height")]).unwrap();
        let position = match row["position"].as_str().unwrap() {
            "inside" => RasterStrokePosition::Inside,
            "center" => RasterStrokePosition::Center,
            _ => RasterStrokePosition::Outside,
        };
        let stroke = RasterStroke { color: "#000000ff".into(), width: row["strokeWidth"].as_f64().unwrap(), position };
        let mut job = RasterContentRenderJob::new(&RasterLayerContent::Shape { shape, fill: None, stroke: Some(stroke) }).unwrap();
        while !job.advance(64).unwrap().done {}
        let rendered = job.take_result().unwrap();
        let area = rendered.image.pixels.chunks_exact(4).map(|pixel| f64::from(pixel[3]) / 255.0).sum::<f64>();
        assert!((area - row["area"].as_f64().unwrap()).abs() <= row["areaTolerance"].as_f64().unwrap(), "{} covers {area}", row["id"]);
        let point = |value: &serde_json::Value| (value[0].as_i64().unwrap(), value[1].as_i64().unwrap());
        for (x, y) in row["painted"].as_array().unwrap().iter().map(point) {
            assert!(alpha(&rendered, x, y) > 200, "{} paints {x},{y}", row["id"]);
        }
        for (x, y) in row["clear"].as_array().unwrap().iter().map(point) {
            assert!(alpha(&rendered, x, y) < 55, "{} leaves {x},{y}", row["id"]);
        }
    }
}
