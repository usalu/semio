use super::{copies, Axis, SymmetricStroke, Symmetry};
use semio_framework_pixels::editing::{paint_stroke_in_place, PixelBrush, PixelOperation};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_tiles::Rect;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn point(value: &Value) -> [f64; 2] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

fn points(value: &Value) -> Vec<[f64; 2]> {
    value.as_array().unwrap().iter().map(point).collect()
}

fn symmetry(value: &Value) -> Symmetry {
    match value["kind"].as_str().unwrap() {
        "mirror" => Symmetry::Mirror {
            axis: match value["axis"].as_str().unwrap() {
                "vertical" => Axis::Vertical,
                "horizontal" => Axis::Horizontal,
                _ => Axis::Both,
            },
            center: point(&value["center"]),
        },
        "radial" => Symmetry::Radial { count: number(&value["count"]), mirrored: value["mirrored"].as_bool().unwrap(), center: point(&value["center"]) },
        _ => Symmetry::None,
    }
}

fn color(value: &Value) -> [u8; 4] {
    [0, 1, 2, 3].map(|at| number(&value[at]) as u8)
}

fn brush(value: &Value) -> PixelBrush {
    PixelBrush { pen:None, points: points(&value["points"]), size: value["size"].as_f64().unwrap(), opacity: value["opacity"].as_f64().unwrap(), hardness: value["hardness"].as_f64().unwrap(), color: color(&value["color"]), erase: value["erase"].as_bool().unwrap() }
}

#[test]
fn copies_match_the_fixture() {
    for case in fixture()["copies"].as_array().unwrap() {
        let expected: Vec<_> = case["copies"].as_array().unwrap().iter().map(points).collect();
        assert_eq!(copies(symmetry(&case["symmetry"]), &points(&case["points"])).unwrap(), expected);
    }
}

#[test]
fn paints_the_fixture_cases() {
    let fixture = fixture();
    let background = color(&fixture["background"]);
    for case in fixture["paint"].as_array().unwrap() {
        let (width, height) = (number(&case["width"]), number(&case["height"]));
        let mut pixels = background.repeat((width * height) as usize);
        SymmetricStroke::new(brush(case), symmetry(&case["symmetry"]), width, height).unwrap().paint(&mut pixels, Rect { x: 0, y: 0, width, height }, None).unwrap();
        let rows: Vec<String> = pixels.chunks_exact(width as usize * 4).map(|row| row.iter().map(|byte| format!("{byte:02x}")).collect()).collect();
        let expected: Vec<&str> = case["rows"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
        assert_eq!(rows, expected, "{}", case["name"]);
    }
}

#[test]
fn tile_wise_painting_equals_the_whole_image_and_no_symmetry_equals_the_brush() {
    let fixture = fixture();
    let case = &fixture["tiled"];
    let (width, height) = (number(&case["width"]), number(&case["height"]));
    let before = color(&fixture["background"]).repeat((width * height) as usize);
    let full = Rect { x: 0, y: 0, width, height };
    let stroke = SymmetricStroke::new(brush(case), symmetry(&case["symmetry"]), width, height).unwrap();
    let mut whole = before.clone();
    stroke.paint(&mut whole, full, None).unwrap();
    let mut tiled = before.clone();
    for tile in stroke.touched_tiles() {
        let rows = |row: u32| (((tile.y + row) * width + tile.x) * 4) as usize..(((tile.y + row) * width + tile.x + tile.width) * 4) as usize;
        let mut window: Vec<u8> = (0..tile.height).flat_map(|row| before[rows(row)].to_vec()).collect();
        stroke.paint(&mut window, tile, None).unwrap();
        for (row, line) in window.chunks_exact(tile.width as usize * 4).enumerate() {
            tiled[rows(row as u32)].copy_from_slice(line);
        }
    }
    assert_eq!(tiled, whole);
    let mut plain = before.clone();
    SymmetricStroke::new(brush(case), Symmetry::None, width, height).unwrap().paint(&mut plain, full, None).unwrap();
    let mut image = RasterImage { width, height, pixels: before };
    paint_stroke_in_place(&mut image, &PixelOperation::Stroke(brush(case)), None).unwrap();
    assert_eq!(plain, image.pixels);
}
