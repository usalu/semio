use super::*;
use pack::snapshot::ArtifactPack;

#[test]
fn an_asymmetric_picture_becomes_fixed_cells_and_png_reads_them_back() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let rgba8: Vec<u8> = fixture["rgba8"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let source = SemioImageSnapshot { width: 3, height: 2, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: rgba8.clone() }], ..Default::default() };
    let imported = grid_of(&source).unwrap();
    let pins: Vec<(u32, u32, String)> = imported.value.pinned.iter().map(|pin| (pin.x, pin.y, pin.tile_id.clone())).collect();
    let expected: Vec<(u32, u32, String)> = fixture["pins"].as_array().unwrap().iter().map(|pin| (pin[0].as_u64().unwrap() as u32, pin[1].as_u64().unwrap() as u32, pin[2].as_str().unwrap().to_string())).collect();
    assert_eq!(pins, expected);
    assert_eq!(imported.value.tiles.len(), 4);
    assert!(imported.value.rules.is_empty() && !imported.diagnostics.is_empty());
    let exported = image_of(&imported.value).unwrap();
    assert_eq!(exported.value, source);
    let decoded = SemioImageSnapshot::decode_pack(&exported.value.encode_pack()).unwrap();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, decoded.width, decoded.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&decoded.frames[0].rgba8).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
    let mut read = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut read).unwrap();
    assert_eq!(&read[..info.buffer_size()], rgba8.as_slice());
}

#[test]
fn oversized_pictures_are_refused_and_both_rows_are_registered() {
    assert!(grid_of(&SemioImageSnapshot::default()).is_err());
    assert!(grid_of(&SemioImageSnapshot { width: 129, height: 1, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: vec![255; 129 * 4] }], ..Default::default() }).is_err());
    let declared = crate::standards::v1::subsets::any::io::io();
    for [from, into] in [["s.wfc.grid2d", "s.stdio.semio"], ["s.stdio.semio", "s.wfc.grid2d"]] {
        assert!(declared.entries.iter().any(|entry| entry.from.artifact_kind == from && entry.into.artifact_kind == into && entry.fidelity == IoFidelity::Lossy));
    }
}
