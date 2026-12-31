use super::*;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{decode_png, encode_png};

fn shrink(texture: MeshTexture, edge: u32) -> MeshTexture {
    let mut scaler = MeshTextureScaler::new(texture, edge).expect("scaler");
    let mut before = 0;
    while !scaler.step().expect("step") {
        let (done, total) = scaler.progress();
        assert!(done >= before && done <= total);
        before = done;
    }
    let (done, total) = scaler.progress();
    assert_eq!(done, total);
    scaler.finish()
}

fn stripes() -> MeshTexture {
    let data = (0..4u32).flat_map(|y| (0..8u32).flat_map(move |x| [if x % 2 == 0 { 0 } else { 200 }, (y * 40) as u8, 7, 255])).collect();
    MeshTexture { bytes: encode_png(&ImageRgba8 { width: 8, height: 4, data }).expect("png"), mime: MeshTextureMime::Png }
}

#[test]
fn a_png_is_averaged_to_the_wanted_edge_with_its_aspect() {
    let smaller = shrink(stripes(), 4);
    let image = decode_png(&smaller.bytes).expect("decodes");
    assert_eq!((image.width, image.height), (4, 2));
    assert_eq!(&image.data[..4], &[100, 20, 7, 255]);
    assert_eq!(&image.data[16..20], &[100, 100, 7, 255]);
}

#[test]
fn a_texture_within_the_edge_keeps_its_bytes() {
    assert_eq!(shrink(stripes(), 8), stripes());
    assert_eq!(shrink(stripes(), 4096), stripes());
}

#[test]
fn the_fit_never_enlarges_and_keeps_a_side() {
    assert_eq!(mesh_texture_fit((100, 50), 200), (100, 50));
    assert_eq!(mesh_texture_fit((8192, 4096), 2048), (2048, 1024));
    assert_eq!(mesh_texture_fit((4096, 1), 1024), (1024, 1));
    assert_eq!(mesh_texture_edge("original"), Some(None));
    assert_eq!(mesh_texture_edge("2048"), Some(Some(2048)));
    assert_eq!(mesh_texture_edge("512"), None);
}

fn neutral_png() -> (MeshTexture, usize) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧩️corrupt.png.json")).unwrap();
    let bytes = fixture["pngBytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    (MeshTexture { bytes, mime: MeshTextureMime::Png }, fixture["corruptOffset"].as_u64().unwrap() as usize)
}

#[test]
fn invalid_png_failure_is_terminal_on_every_retry() {
    let (mut texture, offset) = neutral_png();
    texture.bytes[offset] ^= 1;
    let mut scaler = MeshTextureScaler::new(texture, 4).expect("header remains valid");
    let mut failed = false;
    for _ in 0..100 {
        if scaler.step().is_err() { failed = true; break; }
    }
    assert!(failed, "corrupt IDAT CRC must be refused");
    assert!(scaler.step().is_err());
    assert!(scaler.step().is_err());
    let (done, total) = scaler.progress();
    assert!(done < total);
}

#[test]
fn independently_encoded_png_still_resizes_after_success() {
    let (texture, _) = neutral_png();
    let smaller = shrink(texture, 4);
    assert_eq!(smaller.mime, MeshTextureMime::Png);
    let image = decode_png(&smaller.bytes).expect("decodes");
    assert_eq!((image.width, image.height), (4, 2));
    assert_eq!(&image.data[..4], &[100, 20, 7, 255]);
    assert_eq!(&image.data[16..20], &[100, 100, 7, 255]);
}

#[test]
fn area_averaging_is_bounded_and_matches_the_independent_row_reference() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧩️area-average.json")).unwrap();
    let maximum = fixture["maximumSourceSamplesPerStep"].as_u64().unwrap() as usize;
    assert_eq!(AVERAGE_SAMPLES, maximum);
    for case in fixture["cases"].as_array().unwrap() {
        let number = |name: &str| case[name].as_u64().unwrap() as u32;
        let (width, height, tw, th) = (number("width"), number("height"), number("targetWidth"), number("targetHeight"));
        let mut data = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height { for x in 0..width { data.extend_from_slice(&[(x % 251) as u8, (y % 241) as u8, ((x * 3 + y * 5) % 256) as u8, ((x + y) % 256) as u8]); } }
        let source = ImageRgba8 { width, height, data };
        let mut actual = ImageRgba8 { width: tw, height: th, data: vec![0; tw as usize * th as usize * 4] };
        let mut expected = ImageRgba8 { width: tw, height: th, data: vec![0; actual.data.len()] };
        let mut cursor = AverageCursor::default();
        let mut steps = 0;
        while cursor.y < th {
            let samples = average_step(&source, &mut actual, &mut cursor);
            assert!(samples > 0 && samples <= maximum);
            steps += 1;
            assert!(steps <= (width as usize * height as usize * 4).max(1));
        }
        for y in 0..th { average_row_reference(&source, &mut expected, y); }
        assert_eq!(actual.data, expected.data, "{}x{} -> {}x{}", width, height, tw, th);
    }
}

fn average_row_reference(source: &ImageRgba8, target: &mut ImageRgba8, y: u32) {
    let area = u64::from(source.width) * u64::from(source.height);
    for x in 0..target.width {
        let mut sum = [0u64; 4];
        for (row, height) in overlaps(source.height, target.height, y) {
            for (column, width) in overlaps(source.width, target.width, x) {
                let at = (row * source.width as usize + column) * 4;
                for (channel, total) in sum.iter_mut().enumerate() { *total += u64::from(source.data[at + channel]) * width * height; }
            }
        }
        let at = (y as usize * target.width as usize + x as usize) * 4;
        for (channel, total) in sum.iter().enumerate() { target.data[at + channel] = ((total + area / 2) / area) as u8; }
    }
}
