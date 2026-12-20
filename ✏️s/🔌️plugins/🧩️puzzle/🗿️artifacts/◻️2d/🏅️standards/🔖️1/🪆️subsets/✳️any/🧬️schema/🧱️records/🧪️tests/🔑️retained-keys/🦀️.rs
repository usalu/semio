use super::*;

fn bytes(key: &impl RetainedKeyBytes) -> Vec<u8> {
    (0..key.key_len()).map(|index| key.key_byte(index)).collect()
}

fn stepped_bytes(key: &(impl RetainedKeyBytes + ?Sized)) -> (Vec<u8>, usize) {
    let mut cursor = RetainedKeyByteCursor::default();
    let mut result = Vec::new();
    let mut pending = 0;
    for index in 0..key.key_len() {
        loop {
            match key.key_byte_step(index, &mut cursor) {
                Poll::Ready(byte) => { result.push(byte); break; }
                Poll::Pending => { pending += 1; assert!(pending <= key.key_len()); }
            }
        }
    }
    (result, pending)
}

#[test]
fn rows_borrow_the_exact_utf8_id_across_pages() {
    let id = "🧩ä".repeat(1500);
    let handle = Puzzle2dHandle { id: id.clone().into(), ..Default::default() };
    let node = Puzzle2dNode { id: id.clone().into(), ..Default::default() };
    let edge = Puzzle2dEdge { id: id.clone().into(), ..Default::default() };
    let region = Puzzle2dTargetRegion { id: id.clone().into(), ..Default::default() };
    for key in [&handle as &dyn RetainedKeyBytes, &node, &edge, &region] {
        let (actual, pending) = stepped_bytes(key);
        assert_eq!(actual, id.as_bytes());
        assert!(pending > 0, "must cross a chunk boundary");
    }
}

#[test]
fn compatibility_keys_frame_the_first_utf8_key() {
    let row = |source: &str, target: &str| Puzzle2dKindCompatibility {
        source: source.into(), target: target.into(), bidirectional: false, important: false, specificity: Default::default(),
    };
    let first = row("ä", "bc");
    let second = row("äb", "c");
    let mut expected = ("ä".len() as u64).to_be_bytes().to_vec();
    expected.extend_from_slice("äbc".as_bytes());
    assert_eq!(bytes(&first), expected);
    assert_ne!(bytes(&first), bytes(&second));
    assert_eq!(first.key_len(), kind_pair_key_len(&first.source, &first.target));
    assert_eq!(bytes(&first), (0..first.key_len()).map(|i| kind_pair_key_byte(&first.source, &first.target, i)).collect::<Vec<_>>());
}

#[test]
fn compatibility_step_crosses_chunks_in_both_halves() {
    let source = "🧩ä".repeat(1500);
    let target = "β🌎".repeat(1500);
    let row = Puzzle2dKindCompatibility {
        source: source.into(), target: target.into(), bidirectional: false,
        important: false, specificity: Default::default(),
    };
    let (actual, pending) = stepped_bytes(&row);
    assert_eq!(actual, bytes(&row));
    assert!(pending >= 2, "must cross chunk boundaries in both halves");
}
