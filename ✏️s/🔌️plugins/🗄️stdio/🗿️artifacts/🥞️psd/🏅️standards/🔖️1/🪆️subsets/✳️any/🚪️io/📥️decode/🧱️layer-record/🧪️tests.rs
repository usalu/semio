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
