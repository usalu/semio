use super::{overlay, paint, plane, selection, touched_tiles, Span};
use semio_framework_pixels::editing::{paint_stroke_in_place, PixelAlphaBrush, PixelOperation};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_tiles::Rect;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn brush(value: &Value) -> PixelAlphaBrush {
    PixelAlphaBrush {
        pen:None,
        points: value["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect(),
        size: value["size"].as_f64().unwrap(),
        opacity: value["opacity"].as_f64().unwrap(),
        hardness: value["hardness"].as_f64().unwrap(),
        alpha: number(&value["value"]) as u8,
    }
}

fn spans(value: &Value) -> Option<Vec<Span>> {
    value.as_array().map(|rows| rows.iter().map(|row| Span { start: number(&row["start"]), length: number(&row["length"]), coverage: number(&row["coverage"]) as u8 }).collect())
}

#[test]
fn paints_the_fixture_cases() {
    for case in fixture()["cases"].as_array().unwrap() {
        let stroke = &case["stroke"];
        let (width, height) = (number(&stroke["width"]), number(&stroke["height"]));
        let rect = Rect { x: 0, y: 0, width, height };
        let mut coverage = plane(spans(&case["before"]).as_deref(), width, rect);
        paint(&mut coverage, rect, (width, height), &brush(stroke)).unwrap();
        let rows: Vec<String> = coverage.chunks_exact(width as usize).map(|row| row.iter().map(|byte| format!("{byte:02x}")).collect()).collect();
        let expected: Vec<&str> = case["plane"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
        assert_eq!(rows, expected, "{}", case["name"]);
        assert_eq!(selection(&coverage), spans(&case["after"]), "{}", case["name"]);
    }
}

#[test]
fn overlay_fades_with_the_coverage() {
    let fixture = fixture();
    let case = &fixture["overlay"];
    let bytes = |value: &Value| value.as_array().unwrap().iter().map(|byte| number(byte) as u8).collect::<Vec<_>>();
    let tint = bytes(&case["tint"]);
    assert_eq!(overlay(&bytes(&case["coverage"]), [tint[0], tint[1], tint[2], tint[3]]), bytes(&case["rgba"]));
}

#[test]
fn tile_wise_painting_equals_whole_plane_and_alpha_brush() {
    let fixture = fixture();
    let case = &fixture["tiled"];
    let (width, height) = (number(&case["width"]), number(&case["height"]));
    let stroke = brush(case);
    let before: Vec<u8> = (0..width * height).map(|at| if at % width < 200 { 40 } else { 0 }).collect();
    let mut whole = before.clone();
    paint(&mut whole, Rect { x: 0, y: 0, width, height }, (width, height), &stroke).unwrap();
    let mut tiled = before.clone();
    for tile in touched_tiles(&stroke, width, height).unwrap() {
        let rows = |row: u32| ((tile.y + row) * width + tile.x) as usize..((tile.y + row) * width + tile.x + tile.width) as usize;
        let mut window: Vec<u8> = (0..tile.height).flat_map(|row| before[rows(row)].to_vec()).collect();
        paint(&mut window, tile, (width, height), &stroke).unwrap();
        for (row, line) in window.chunks_exact(tile.width as usize).enumerate() {
            tiled[rows(row as u32)].copy_from_slice(line);
        }
    }
    assert_eq!(tiled, whole);
    let mut image = RasterImage { width, height, pixels: before.iter().flat_map(|alpha| [0, 0, 0, *alpha]).collect() };
    paint_stroke_in_place(&mut image, &PixelOperation::AlphaStroke(stroke), None).unwrap();
    assert_eq!(image.pixels.chunks_exact(4).map(|pixel| pixel[3]).collect::<Vec<_>>(), whole);
}
