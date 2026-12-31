//! 🧪️ Borrowed PSD layer record preimage cases.
use super::*;

#[test]
fn neutral_layer_records_preserve_boundaries_and_errors() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/layer-record-preimage.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let version = if f[1] == "1" { PsdVersion::Psd } else { PsdVersion::Psb };
        let mut cursor = PsdLayerRecordCursor::new(&bytes, version);
        match cursor.next_record() {
            Ok(record) => {
                assert_eq!(f[3], "ok", "{}", f[0]);
                let channels: Vec<_> = record.channels().map(|(id, size)| format!("{id}:{size}")).collect();
                assert_eq!(if channels.is_empty() { "-".to_owned() } else { channels.join(",") }, f[4], "{}", f[0]);
                assert_eq!(record.extra, b"abc");
                let base = bytes.as_ptr() as usize; let at = record.extra.as_ptr() as usize;
                assert!(at >= base && at + record.extra.len() <= base + bytes.len());
            },
            Err(error) => {
                let result = match error {
                    PsdError::Malformed("a duplicated layer channel") => "duplicate",
                    PsdError::Malformed("a layer channel count") => "count",
                    PsdError::Malformed("a layer record") => "signature",
                    PsdError::Truncated(_) => "truncated",
                    other => panic!("{}: {other:?}", f[0]),
                };
                assert_eq!(result, f[3], "{}", f[0]);
            }
        }
    }
}

#[test]
fn owned_source_uses_decoder_record_parser_across_turns() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/layer-record-preimage.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let record: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let version: u16 = f[1].parse().unwrap();
        let mut bytes = b"8BPS".to_vec(); bytes.extend_from_slice(&version.to_be_bytes()); bytes.extend_from_slice(&[0; 6]);
        bytes.extend_from_slice(&3_u16.to_be_bytes()); bytes.extend_from_slice(&1_u32.to_be_bytes()); bytes.extend_from_slice(&1_u32.to_be_bytes()); bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&3_u16.to_be_bytes());
        bytes.extend_from_slice(&0_u32.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes());
        let info_len = 2 + record.len(); let layer_len = info_len + if version == 2 { 8 } else { 4 };
        if version == 2 { bytes.extend_from_slice(&(layer_len as u64).to_be_bytes()); bytes.extend_from_slice(&(info_len as u64).to_be_bytes()); } else { bytes.extend_from_slice(&(layer_len as u32).to_be_bytes()); bytes.extend_from_slice(&(info_len as u32).to_be_bytes()); }
        bytes.extend_from_slice(&1_i16.to_be_bytes()); bytes.extend_from_slice(&record); bytes.extend_from_slice(&0_u16.to_be_bytes());
        let mut source = super::super::PsdOwnedAdmission::new(bytes, super::super::PsdLimits::default()).unwrap();
        for _ in 0..3 { source.advance(1).unwrap(); }
        assert_eq!(source.begin_layer_records(0).unwrap().work, 0);
        assert_eq!(source.begin_layer_records(1).unwrap().count, 1);
        assert_eq!(source.advance_layer_record(0).unwrap().work, 0);
        let status = match source.advance_layer_record(1) {
            Ok(turn) => { let record = turn.record.unwrap(); assert_eq!(&source.bytes()[record.extra.start..record.extra.end], b"abc"); "ok" },
            Err(failure) => { assert_eq!(failure.work, 1); match failure.error {
                PsdError::Malformed("a duplicated layer channel") => "duplicate", PsdError::Malformed("a layer channel count") => "count", PsdError::Malformed("a layer record") => "signature", PsdError::Truncated(_) => "truncated", other => panic!("{other:?}"),
            }}
        };
        assert_eq!(status, f[3], "{}", f[0]);
        source.cancel(); assert!(matches!(source.advance_layer_record(1), Err(super::super::PsdSourceFailure { work: 0, error: PsdError::Cancelled })));
    }
}

#[test]
fn shared_layer_info_header_preserves_limits_and_alpha() {
    for (bytes, limit, expected) in [(vec![0xff, 0xff], 1, Some((1, true))), (vec![0, 1], 1, Some((1, false))), (vec![0, 1], 0, None), (vec![0], 1, None)] {
        let mut reader = Reader::new(&bytes, "the layer info");
        match (read_info_header(&mut reader, limit), expected) {
            (Ok(actual), Some(expected)) => { assert_eq!(actual, expected); assert_eq!(reader.at, 2); },
            (Err(_), None) => assert_eq!(reader.at, 0),
            _ => panic!("layer header mismatch"),
        }
    }
}
