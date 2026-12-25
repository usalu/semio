use super::*;

/// 🧪️ Logical diff text and binary codecs retain every field.
#[semio_framework_async_macros::async_test]
async fn diff_codec_text_binary_roundtrip_law() {
    use protocol::{DiffBinary,DiffCodec,DiffText};
    for d in demo_diff_cases() {
        let printed = d.print_diff();
        assert!(!printed.contains('\n'), "print_diff must be one line, got {printed:?}");
        let parsed = DwgDiff::parse_diff(&printed).unwrap_or_else(|e| panic!("parse_diff({printed:?}) failed: {e}"));
        assert_eq!(parsed, d, "print_diff/parse_diff round-trip mismatch for {d:?} (printed {printed:?})");

        let encoded = d.encode_diff().unwrap_or_else(|e| panic!("encode_diff({d:?}) failed: {e}"));
        let decoded = DwgDiff::decode_diff(&encoded).unwrap_or_else(|e| panic!("decode_diff failed: {e}"));
        assert_eq!(decoded, d, "encode_diff/decode_diff round-trip mismatch for {d:?}");
    }
}

/// ↩️ An identical put next to an ownership splice leaves the splice's inverse in place.
#[test]
fn an_identical_put_keeps_the_inverse_of_an_ownership_splice() {
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockHeaderTableRecord;
    let record = DwgLogicalObject { handle: 31, body: Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(DwgBlockHeaderTableRecord { owned_entity_handles: vec![40, 41], ..Default::default() }))), ..Default::default() };
    let before = DwgLogicalDrawing { objects: vec![record.clone()], ..Default::default() };
    let header = DwgHeaderVariables::default();
    let change = DwgObjectsDiff { put: vec![DwgObjectPut { at: None, object: record }], owned: vec![DwgOwnedSplice { owner: 31, at: 0, remove: 1, insert: Vec::new() }], ..Default::default() };
    let inverse = change.inverse(&before, &header);
    let mut after = before.clone();
    change.apply_to_drawing(&mut after);
    assert_eq!(owned_handles(&after.objects[0]), Some(&vec![41]));
    inverse.apply_to_drawing(&mut after);
    assert_eq!(after, before);
}
