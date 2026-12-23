use super::{PatternFill, Target};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_tiles::Rect;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn number(value: &Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn bytes(value: &Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| number(byte) as u8).collect()
}

fn fill(case: &Value, pattern: RasterImage) -> PatternFill {
    let offset = |at: usize| case["offset"][at].as_i64().unwrap() as i32;
    let target = if case["target"] == "mask" { Target::Mask } else { Target::Pixels };
    PatternFill::new(pattern, number(&case["scale"]), [offset(0), offset(1)], case["opacity"].as_f64().unwrap(), target).unwrap()
}

#[test]
fn fills_the_fixture_cases() {
    for case in fixture()["cases"].as_array().unwrap() {
        let (width, height) = (number(&case["width"]), number(&case["height"]));
        let pattern = RasterImage { width: number(&case["pattern"]["width"]), height: number(&case["pattern"]["height"]), pixels: bytes(&case["pattern"]["rgba"]) };
        let selection = case["selection"].as_array().map(|spans| {
            let mut coverage = vec![0; (width * height) as usize];
            for span in spans {
                let start = number(&span["start"]) as usize;
                coverage[start..start + number(&span["length"]) as usize].fill(number(&span["coverage"]) as u8);
            }
            coverage
        });
        let mut pixels = bytes(&case["background"]).repeat((width * height) as usize);
        fill(case, pattern).paint(&mut pixels, Rect { x: 0, y: 0, width, height }, selection.as_deref()).unwrap();
        let rows: Vec<String> = pixels.chunks_exact(width as usize * 4).map(|row| row.iter().map(|byte| format!("{byte:02x}")).collect()).collect();
        let expected: Vec<&str> = case["rows"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
        assert_eq!(rows, expected, "{}", case["name"]);
    }
}

#[test]
fn tile_wise_filling_equals_whole_image_filling() {
    let fixture = fixture();
    let case = &fixture["tiled"];
    let (width, height) = (number(&case["width"]), number(&case["height"]));
    let (columns, rows) = (number(&case["pattern"]["width"]), number(&case["pattern"]["height"]));
    let pattern = RasterImage { width: columns, height: rows, pixels: (0..columns * rows * 4).map(|at| (at * 31 % 256) as u8).collect() };
    let number_of = |name: &str| number(&case["selection"][name]);
    let area = Rect { x: number_of("x"), y: number_of("y"), width: number_of("width"), height: number_of("height") };
    let selected = |x: u32, y: u32| if x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height { number_of("coverage") as u8 } else { 0 };
    let fill = fill(case, pattern);
    let before = bytes(&case["background"]).repeat((width * height) as usize);
    let everything: Vec<u8> = (0..width * height).map(|at| selected(at % width, at / width)).collect();
    let mut whole = before.clone();
    fill.paint(&mut whole, Rect { x: 0, y: 0, width, height }, Some(&everything)).unwrap();
    let mut tiled = before.clone();
    for tile in PatternFill::touched_tiles(Some(area), width, height) {
        let line = |row: u32| (((tile.y + row) * width + tile.x) * 4) as usize..(((tile.y + row) * width + tile.x + tile.width) * 4) as usize;
        let mut window: Vec<u8> = (0..tile.height).flat_map(|row| before[line(row)].to_vec()).collect();
        let coverage: Vec<u8> = (0..tile.width * tile.height).map(|at| selected(tile.x + at % tile.width, tile.y + at / tile.width)).collect();
        fill.paint(&mut window, tile, Some(&coverage)).unwrap();
        for (row, bytes) in window.chunks_exact(tile.width as usize * 4).enumerate() {
            tiled[line(row as u32)].copy_from_slice(bytes);
        }
    }
    assert_eq!(tiled, whole);
}
