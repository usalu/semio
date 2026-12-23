//! 🧪️ The recorded fixture (`🧫️fixtures/🔣️.json`), which the TypeScript test checks against `sharp`.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn number(value: &Value) -> u32 {
    value.as_u64().expect("integer") as u32
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("array")
}

fn pair(value: &Value) -> (u32, u32) {
    (number(&value[0]), number(&value[1]))
}

fn digest(bytes: &[u8]) -> String {
    semio_framework_hash::hash(bytes).as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn filter(value: &Value) -> Filter {
    match value.as_str().expect("filter") {
        "nearest" => Filter::Nearest,
        "bilinear" => Filter::Bilinear,
        "bicubic" => Filter::Bicubic,
        _ => Filter::Lanczos3,
    }
}

fn anchor(value: &Value) -> Anchor {
    use Anchor as A;
    let names = ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"];
    let all = [A::TopLeft, A::Top, A::TopRight, A::Left, A::Center, A::Right, A::BottomLeft, A::Bottom, A::BottomRight];
    all[names.iter().position(|name| Some(*name) == value.as_str()).expect("anchor")]
}

fn controls(value: &Value) -> TransformControls {
    let real = |name: &str| value[name].as_f64().expect("number");
    let flag = |name: &str| value[name].as_bool().expect("boolean");
    TransformControls { pivot_x: real("pivotX"), pivot_y: real("pivotY"), translate_x: real("translateX"), translate_y: real("translateY"), scale_x: real("scaleX"), scale_y: real("scaleY"), rotation_degrees: real("rotationDegrees"), skew_x_degrees: real("skewXDegrees"), skew_y_degrees: real("skewYDegrees"), flip_horizontal: flag("flipHorizontal"), flip_vertical: flag("flipVertical"), constrain_proportions: flag("constrainProportions") }
}

fn picture(source: &Value) -> (u32, u32, Vec<u8>) {
    let (width, height) = (number(&source["width"]), number(&source["height"]));
    let pattern = source["pattern"].as_str().expect("pattern");
    let mut state = source["seed"].as_u64().unwrap_or(0) as u32;
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            pixels.extend(match pattern {
                "noise" => {
                    let mut pixel = [0_u8; 4];
                    for channel in &mut pixel {
                        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        *channel = (state >> 24) as u8;
                    }
                    if (x + y) % 5 == 0 {
                        pixel[3] = 0;
                    }
                    pixel
                }
                "smooth" => [(x * 255 / (width - 1)) as u8, (y * 255 / (height - 1)) as u8, 96, 255],
                _ if 4 * x >= width && 4 * x < 3 * width && 4 * y >= height && 4 * y < 3 * height => [255, 0, 0, 255],
                _ => [0, 255, 0, 0],
            });
        }
    }
    (width, height, pixels)
}

fn cut(pixels: &[u8], width: u32, rect: Rect, channels: usize) -> Vec<u8> {
    (0..rect.height).flat_map(|row| {
        let start = ((rect.y as u32 + row) as usize * width as usize + rect.x as usize) * channels;
        pixels[start..start + rect.width as usize * channels].iter().copied()
    }).collect()
}

fn paste(into: &mut [u8], whole: Rect, part: Rect, bytes: &[u8], channels: usize) {
    let line = part.width as usize * channels;
    for row in 0..part.height as usize {
        let at = (((part.y - whole.y) as usize + row) * whole.width as usize + (part.x - whole.x) as usize) * channels;
        into[at..at + line].copy_from_slice(&bytes[row * line..(row + 1) * line]);
    }
}

fn tiles(rect: Rect, side: u32) -> Vec<Rect> {
    (0..rect.height).step_by(side as usize).flat_map(|y| {
        (0..rect.width).step_by(side as usize).map(move |x| Rect { x: rect.x + x as i32, y: rect.y + y as i32, width: side.min(rect.width - x), height: side.min(rect.height - y) })
    }).collect()
}

fn resize(pixels: &[u8], from: (u32, u32), to: (u32, u32), filter: Filter, window: Rect, units: usize) -> Vec<u8> {
    let mut job = ResizeJob::new(from, to, filter, window).expect("resize");
    let source = cut(pixels, from.0, job.source_rect(), 4);
    let mut out = vec![0; window.width as usize * window.height as usize * 4];
    let mut last = 0;
    loop {
        let progress = job.step(&source, &mut out, units).expect("step");
        assert!(progress.completed > last && progress.completed <= progress.total);
        last = progress.completed;
        if progress.done {
            return out;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn transform(pixels: &[u8], from: (u32, u32), matrix: Matrix, filter: Filter, window: Rect, kind: SampleKind, mask: Option<&[u8]>, units: usize) -> Vec<u8> {
    let channels = if kind == SampleKind::Pixels { 4 } else { 1 };
    let mut job = TransformJob::new(from, matrix, filter, kind, window).expect("transform");
    let source = job.source_rect().map_or_else(Vec::new, |rect| cut(pixels, from.0, rect, channels));
    let selection = job.source_rect().zip(mask).map_or_else(Vec::new, |(rect, mask)| cut(mask, from.0, rect, 1));
    let mut out = vec![0; window.width as usize * window.height as usize * channels];
    while !job.step(&source, &selection, &mut out, units).expect("step").done {}
    out
}

#[test]
fn matrices_and_offsets_match_the_fixture() {
    let fixture = fixture();
    for entry in list(&fixture["compose"]) {
        let expected: Vec<u64> = list(&entry["matrix"]).iter().map(|v| v.as_f64().expect("number").to_bits()).collect();
        assert_eq!(compose(&controls(&entry["controls"])).expect("matrix").map(f64::to_bits).to_vec(), expected);
    }
    for entry in list(&fixture["canvas"]) {
        let offset = canvas_offset(pair(&entry["from"]), pair(&entry["to"]), anchor(&entry["anchor"]));
        assert_eq!(Some(i64::from(offset.0)), entry["offset"][0].as_i64());
        assert_eq!(Some(i64::from(offset.1)), entry["offset"][1].as_i64());
    }
    assert_eq!((constrained_side(100, 400, 300), constrained_side(1, 4000, 3)), (75, 1));
}

#[test]
fn resizes_match_the_fixture_whole_tiled_and_stepped() {
    let fixture = fixture();
    for entry in list(&fixture["resize"]) {
        let (width, height, pixels) = picture(&fixture["sources"][entry["source"].as_str().expect("source")]);
        let (from, to) = ((width, height), (number(&entry["width"]), number(&entry["height"])));
        let (filter, full) = (filter(&entry["filter"]), Rect { x: 0, y: 0, width: to.0, height: to.1 });
        let expected = entry["digest"].as_str().expect("digest");
        assert_eq!(digest(&resize(&pixels, from, to, filter, full, usize::MAX)), expected);
        assert_eq!(digest(&resize(&pixels, from, to, filter, full, 1)), expected);
        let mut joined = vec![0; to.0 as usize * to.1 as usize * 4];
        for tile in tiles(full, 8) {
            paste(&mut joined, full, tile, &resize(&pixels, from, to, filter, tile, usize::MAX), 4);
        }
        assert_eq!(digest(&joined), expected);
    }
}

#[test]
fn transforms_match_the_fixture_whole_tiled_and_stepped() {
    let fixture = fixture();
    for entry in list(&fixture["transform"]) {
        let (width, height, image) = picture(&fixture["sources"][entry["source"].as_str().expect("source")]);
        let selection = entry["selection"].as_array().map(|b| (0..width * height).map(|at| {
            let (x, y) = (at % width, at / width);
            if x >= number(&b[0]) && x < number(&b[0]) + number(&b[2]) && y >= number(&b[1]) && y < number(&b[1]) + number(&b[3]) { 255 } else { 0 }
        }).collect::<Vec<u8>>());
        let (kind, pixels, mask) = if entry["kind"] == "mask" { (SampleKind::Mask, selection.expect("selection"), None) } else { (SampleKind::Pixels, image, selection) };
        let matrix = compose(&controls(&entry["controls"])).expect("matrix");
        let rect = bounds(matrix, width, height).expect("bounds");
        assert_eq!((Some(i64::from(rect.x)), Some(i64::from(rect.y)), rect.width, rect.height), (entry["rect"]["x"].as_i64(), entry["rect"]["y"].as_i64(), number(&entry["rect"]["width"]), number(&entry["rect"]["height"])));
        let (filter, expected, channels) = (filter(&entry["filter"]), entry["digest"].as_str().expect("digest"), if kind == SampleKind::Pixels { 4 } else { 1 });
        let run = |window, units| transform(&pixels, (width, height), matrix, filter, window, kind, mask.as_deref(), units);
        assert_eq!(digest(&run(rect, usize::MAX)), expected);
        assert_eq!(digest(&run(rect, 1)), expected);
        let mut joined = vec![0; rect.width as usize * rect.height as usize * channels];
        for tile in tiles(rect, 7) {
            paste(&mut joined, rect, tile, &run(tile, usize::MAX), channels);
        }
        assert_eq!(digest(&joined), expected);
    }
}

#[test]
fn cancelled_and_refused_jobs_report_why() {
    let window = Rect { x: 0, y: 0, width: 1, height: 1 };
    let mut resize = ResizeJob::new((4, 4), (8, 8), Filter::Bicubic, window).expect("resize");
    resize.cancel();
    assert_eq!(resize.step(&[], &mut [], 1), Err(ResampleError::Cancelled));
    let mut moving = TransformJob::new((4, 4), [1.0, 0.0, 0.0, 1.0, 0.5, 0.0], Filter::Bilinear, SampleKind::Pixels, window).expect("transform");
    assert_eq!(moving.step(&[], &[], &mut [0; 4], 1), Err(ResampleError::Samples));
    moving.cancel();
    assert_eq!(moving.step(&[], &[], &mut [0; 4], 1), Err(ResampleError::Cancelled));
    assert_eq!(ResizeJob::new((6500, 10), (100, 10), Filter::Bilinear, window).err(), Some(ResampleError::Extent));
    assert_eq!(invert([1.0, 0.0, 1.0, 0.0, 0.0, 0.0]), Err(ResampleError::Matrix));
}

#[test]
fn a_dropped_selection_leaves_its_hole() {
    let base = [10, 20, 30, 255, 40, 50, 60, 200];
    let mut floating = [0, 0, 0, 0, 1, 2, 3, 255];
    drop_floating(&base, &[255, 0], &mut floating).expect("drop");
    assert_eq!(floating, [0, 0, 0, 0, 1, 2, 3, 255]);
}

#[test]
#[ignore = "timing: run explicitly in release"]
fn four_thousand_square_runs_tile_by_tile() {
    let side = 4000_u32;
    let pixels: Vec<u8> = (0..side as usize * side as usize * 4).map(|at| (at % 251) as u8).collect();
    let started = std::time::Instant::now();
    for tile in tiles(Rect { x: 0, y: 0, width: 2000, height: 2000 }, 128) {
        resize(&pixels, (side, side), (2000, 2000), Filter::Bicubic, tile, usize::MAX);
    }
    println!("resize 4000 to 2000 bicubic: {:?}", started.elapsed());
    let matrix = compose(&TransformControls { pivot_x: 2000.0, pivot_y: 2000.0, translate_x: 0.0, translate_y: 0.0, scale_x: 1.0, scale_y: 1.0, rotation_degrees: 30.0, skew_x_degrees: 0.0, skew_y_degrees: 0.0, flip_horizontal: false, flip_vertical: false, constrain_proportions: false }).expect("matrix");
    let started = std::time::Instant::now();
    for tile in tiles(Rect { x: 0, y: 0, width: side, height: side }, 128) {
        transform(&pixels, (side, side), matrix, Filter::Bicubic, tile, SampleKind::Pixels, None, usize::MAX);
    }
    println!("rotate 30 bicubic: {:?}", started.elapsed());
}
