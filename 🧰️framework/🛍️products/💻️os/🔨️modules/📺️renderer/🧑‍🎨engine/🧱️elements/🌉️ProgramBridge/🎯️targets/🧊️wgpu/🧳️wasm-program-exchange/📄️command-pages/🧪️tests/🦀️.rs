//! 🧪️ Paid borrowed command pages match the existing AppChannel encoder.
use super::*;

struct ShortSource { bytes: Vec<u8>, maximum: usize, stops: Option<usize> }
impl ByteReadSource for ShortSource {
    fn byte_len(&self) -> usize { self.bytes.len() }
    fn byte_at(&self, index: usize) -> Option<u8> { self.bytes.get(index).copied() }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
        if self.stops.is_some_and(|stop| offset >= stop) { return 0; }
        let count = self.maximum.min(output.len()).min(self.bytes.len().saturating_sub(offset));
        output[..count].copy_from_slice(&self.bytes[offset..offset + count]);
        count
    }
}
fn grant(width: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: width + std::mem::size_of::<usize>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }
}
fn reference(seq: u64, command: &[u8], view: &[u8]) -> Vec<u8> {
    let invocation = crate::protocol::AppCommand::Command { seq, command: command.to_vec(), view_state: view.to_vec() };
    let mut pages = semio_framework_async::poll::resolve_ready(crate::protocol::encode_app_command(&invocation)).unwrap();
    let mut result = Vec::new();
    while let Some(page) = pages.front_page() {
        result.extend_from_slice(page.as_slice());
        pages.release_front_page(usize::MAX).unwrap();
    }
    result
}
#[test]
fn borrowed_sources_match_native_wire_for_boundaries_and_short_reads() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let seq: u64 = row["seq"].as_str().unwrap().parse().unwrap();
        let size = row["commandLength"].as_u64().unwrap() as usize;
        let width = row["width"].as_u64().unwrap() as usize;
        let bytes: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
        let view: Vec<u8> = row["view"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let expected = reference(seq, &bytes, &view);
        let source = ShortSource { bytes, maximum: 31, stops: None };
        let mut cursor = CommandWireSource::new(seq, &source, &view).unwrap();
        assert_eq!(cursor.byte_len(), expected.len());
        let mut actual = Vec::new();
        let mut page = vec![0; width];
        let denied = cursor.advance(&mut page, grant(0), 1);
        assert_eq!(denied.work, 0);
        assert_eq!(denied.result.unwrap().written, 0);
        assert_eq!(cursor.position(), 0);
        while !cursor.is_complete() {
            let turn = cursor.advance(&mut page, grant(width), width as u64 + 1);
            let step = turn.result.unwrap();
            assert!(step.written > 0 && step.written <= width);
            assert_eq!(turn.work, 1 + step.written as u128);
            assert_eq!(step.progress.copied_bytes, step.written + std::mem::size_of::<usize>());
            assert_eq!(step.progress.retained_capacity_bytes, 0);
            assert_eq!(step.progress.released_bytes, 0);
            actual.extend_from_slice(&page[..step.written]);
        }
        assert_eq!(actual, expected, "{}", row["name"]);
    }
}
#[test]
fn cancellation_and_truncated_sources_stop_without_losing_the_borrowed_input() {
    let command = ShortSource { bytes: vec![3; 64], maximum: 7, stops: Some(14) };
    let view = vec![8, 9];
    let mut cursor = CommandWireSource::new(1, &command, &view).unwrap();
    let mut page = [0; 32];
    loop {
        let before = cursor.position();
        let result = cursor.advance(&mut page, grant(32), 33);
        if result.result.is_err() { assert_eq!(cursor.position(), before); break; }
    }
    assert_eq!(command.bytes.len(), 64);
    let mut cursor = CommandWireSource::new(2, &command, &view).unwrap();
    cursor.cancel();
    let result = cursor.advance(&mut page, grant(32), 33);
    assert_eq!(result.work, 0);
    assert!(result.result.is_err());
    assert_eq!(cursor.position(), 0);
}

struct ChangingExtent { length: std::sync::atomic::AtomicUsize }
impl ByteReadSource for ChangingExtent {
    fn byte_len(&self) -> usize { self.length.load(std::sync::atomic::Ordering::SeqCst) }
    fn byte_at(&self, index: usize) -> Option<u8> { (index < self.byte_len()).then_some(7) }
}
#[test]
fn changed_original_extent_refuses_before_writing_and_keeps_cursor() {
    use std::sync::atomic::Ordering;
    let command = ChangingExtent { length: 8.into() };
    let view = ChangingExtent { length: 3.into() };
    let mut source = CommandWireSource::new(1, &command, &view).unwrap();
    let mut output = [0xa5; 16];
    let first = source.advance(&mut output, grant(16), 17);
    assert!(first.result.unwrap().written > 0);
    let position = source.position();
    for changed in [&command, &view] {
        let before = changed.byte_len();
        changed.length.store(before + 1, Ordering::SeqCst);
        output.fill(0xa5);
        let turn = source.advance(&mut output, grant(16), 17);
        assert!(turn.result.is_err());
        assert_eq!(source.position(), position);
        assert_eq!(output, [0xa5; 16]);
        changed.length.store(before, Ordering::SeqCst);
    }
    source.cancel();
    let turn = source.advance(&mut output, grant(16), 17);
    assert!(turn.result.is_err());
    assert_eq!(turn.work, 0);
    assert_eq!(source.position(), position);
    assert_eq!(output, [0xa5; 16]);
}
