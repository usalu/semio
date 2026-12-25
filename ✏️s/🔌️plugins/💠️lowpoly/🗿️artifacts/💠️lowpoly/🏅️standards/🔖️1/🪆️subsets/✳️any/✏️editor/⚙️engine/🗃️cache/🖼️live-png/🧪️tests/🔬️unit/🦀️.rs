use super::*;

/// 🔮️ Every patch leaves the bytes the Python oracle (`zlib.crc32`, `zlib.adler32`, `base64`) builds from scratch.
#[test]
fn a_patched_png_equals_the_oracle_and_decodes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    let (side, tile) = (number(&fixture["side"]), number(&fixture["tile"]));
    let mut pixels: Vec<u8> = (0..side * side * 4).map(|index| ((index * 37 + 11) % 256) as u8).collect();
    let mut live = LivePng::new(side, tile, &pixels);
    for step in fixture["steps"].as_array().unwrap() {
        if let Some(rect) = step.get("rect") {
            let rect = PaintRect { x: number(&rect["x"]) as _, y: number(&rect["y"]) as _, width: number(&rect["width"]) as _, height: number(&rect["height"]) as _ };
            for y in number(&step["rect"]["y"])..number(&step["rect"]["y"]) + number(&step["rect"]["height"]) {
                for x in number(&step["rect"]["x"])..number(&step["rect"]["x"]) + number(&step["rect"]["width"]) {
                    for channel in 0..4 {
                        pixels[(y * side + x) * 4 + channel] = ((number(&step["value"]) * 53 + x * 7 + y * 13 + channel) % 256) as u8;
                    }
                }
            }
            live.update(&pixels, rect);
        }
        assert_eq!(live.base64(), step["base64"].as_str().unwrap());
        assert!(semio_framework_pixels::decode_png(live.bytes()).unwrap().pixels == pixels);
    }
}

/// 📏️ A tick's encoded bytes follow the brush, not the texture.
#[test]
fn the_encoded_bytes_of_a_patch_do_not_grow_with_the_texture() {
    let work = |side: usize| {
        let pixels = vec![255_u8; side * side * 4];
        LivePng::new(side, LIVE_PNG_TILE, &pixels).update(&pixels, PaintRect { x: 70, y: 70, width: 16, height: 16 })
    };
    let (small, large) = (work(256), work(1024));
    assert!(large.abs_diff(small) <= 64 && large < 16 * 1024, "{small} {large}");
}
