use super::*;
use semio_framework_pixels_resample::ResizeJob;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn pair(value: &serde_json::Value) -> (u32, u32) {
    (value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32)
}

#[test]
fn sizes_follow_the_fixture() {
    for case in fixture()["sizes"].as_array().unwrap() {
        let field = |name: &str| case["request"][name].as_u64().map(|value| value as u32);
        let request = ScaleRequest { percent: field("percent"), width: field("width"), height: field("height"), pixelated: false };
        let (width, height) = pair(&case["canvas"]);
        match case["error"].as_str() {
            Some(code) => assert_eq!(request.resolve(width, height).unwrap_err().code(), code, "{case}"),
            None => assert_eq!(request.resolve(width, height).unwrap(), (!case["size"].is_null()).then(|| pair(&case["size"])), "{case}"),
        }
    }
}

#[test]
fn banded_windows_equal_one_whole_image_resize() {
    for case in fixture()["resizes"].as_array().unwrap() {
        let (from, to) = (pair(&case["from"]), pair(&case["to"]));
        let filter = match case["filter"].as_str().unwrap() {
            "nearest" => Filter::Nearest,
            "bilinear" => Filter::Bilinear,
            _ => Filter::Lanczos3,
        };
        let source: Vec<u8> = (0..from.0 as usize * from.1 as usize * 4).map(|i| ((i * 37 + i / 5 * 11) % 256) as u8).collect();
        let mut whole = ResizeJob::new(from, to, filter, Rect { x: 0, y: 0, width: to.0, height: to.1 }).unwrap();
        let rect = whole.source_rect();
        let input: Vec<u8> = (rect.y as usize..rect.y as usize + rect.height as usize).flat_map(|row| source[(row * from.0 as usize + rect.x as usize) * 4..][..rect.width as usize * 4].to_vec()).collect();
        let mut expected = vec![0; to.0 as usize * to.1 as usize * 4];
        while !whole.step(&input, &mut expected, 1 << 20).unwrap().done {}

        let mut scaled = ScaledBands::new(from, to, filter).unwrap();
        let (mut held, mut output, mut actual) = (Vec::with_capacity(scaled.held_capacity()), Vec::with_capacity(scaled.output_capacity()), Vec::new());
        let stride = from.0 as usize * 4;
        let mut band = 0;
        while !scaled.done() {
            let end = (band + 256).min(from.1);
            match scaled.feed(band, &source[band as usize * stride..end as usize * stride], &mut held).unwrap() {
                Feed::NextSourceBand => band = end,
                Feed::Step => {
                    if scaled.step(&held, &mut output, 4096).unwrap() {
                        actual.extend_from_slice(&output);
                        scaled.next_band();
                    }
                }
            }
            assert!(held.len() <= scaled.held_capacity(), "{case}");
            assert!(output.len() <= scaled.output_capacity(), "{case}");
        }
        assert!(actual == expected, "{case}");
    }
}
