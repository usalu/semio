use super::*;
use pack::snapshot::ArtifactPack;

#[test]
fn an_asymmetric_picture_round_trips_and_png_reads_the_exported_pixels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as u8;
    let rgba8: Vec<u8> = fixture["rgba8"].as_array().unwrap().iter().map(number).collect();
    let source = SemioImageSnapshot { width: 3, height: 2, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: rgba8.clone() }], ..Default::default() };
    let imported = bitmap_of(&source).unwrap();
    assert_eq!(imported.value.input.pixels, fixture["pixels"].as_array().unwrap().iter().map(number).collect::<Vec<_>>());
    assert_eq!(imported.value.input.palette.len(), 4);
    assert!(imported.diagnostics.iter().any(|diagnostic| diagnostic.message.contains("defaults")));
    let exported = image_of(&imported.value).unwrap();
    assert_eq!(exported.value, source);
    assert!(!exported.diagnostics.is_empty());
    let decoded = SemioImageSnapshot::decode_pack(&exported.value.encode_pack()).unwrap();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, decoded.width, decoded.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&decoded.frames[0].rgba8).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
    let mut read = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut read).unwrap();
    assert_eq!((info.width, info.height), (3, 2));
    assert_eq!(&read[..info.buffer_size()], rgba8.as_slice());
}

#[test]
fn hostile_pictures_are_refused_and_both_rows_are_registered() {
    assert!(bitmap_of(&SemioImageSnapshot::default()).is_err());
    let rgba8: Vec<u8> = (0..300u32).flat_map(|at| [(at % 256) as u8, (at / 256) as u8, 0, 255]).collect();
    assert!(bitmap_of(&SemioImageSnapshot { width: 300, height: 1, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], ..Default::default() }).is_err());
    let declared = crate::standards::v1::subsets::any::io::io();
    for [from, into] in [["s.wfc.bitmap", "s.stdio.semio"], ["s.stdio.semio", "s.wfc.bitmap"]] {
        assert!(declared.entries.iter().any(|entry| entry.from.artifact_kind == from && entry.into.artifact_kind == into && entry.fidelity == IoFidelity::Lossy));
    }
}
