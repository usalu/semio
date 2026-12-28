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
        source: source.into(), target: target.into(), bidirectional: false, important: false, specificity: Default::default(), id: None, catalog_id: None,
    };
    let first = row("ä", "bc");
    let second = row("äb", "c");
    let mut expected = vec![0];
    expected.extend(("ä".len() as u64).to_be_bytes());
    expected.extend_from_slice("äbc".as_bytes());
    assert_eq!(bytes(&first), expected);
    assert_eq!(bytes(&Puzzle2dKindCompatibility { id: Some("rule-α".into()), ..first.clone() }), expected);
    assert_ne!(bytes(&first), bytes(&second));
    assert_eq!(first.key_len(), 1 + kind_pair_key_len(&first.source, &first.target));
    assert_eq!(bytes(&first), [0].into_iter().chain((0..first.key_len() - 1).map(|i| kind_pair_key_byte(&first.source, &first.target, i))).collect::<Vec<_>>());
}

#[test]
fn compatibility_step_crosses_chunks_in_both_halves() {
    let source = "🧩ä".repeat(1500);
    let target = "β🌎".repeat(1500);
    let row = Puzzle2dKindCompatibility {
        source: source.into(), target: target.into(), bidirectional: false,
        important: false, specificity: Default::default(), id: None, catalog_id: None,
    };
    let (actual, pending) = stepped_bytes(&row);
    assert_eq!(actual, bytes(&row));
    assert!(pending >= 2, "must cross chunk boundaries in both halves");
}

#[test]
fn owned_rules_use_catalog_and_id_across_endpoint_revisions() {
    let identity = |catalog: &str, id: &str, target: &str| Puzzle2dKindCompatibility {
        source: "port".into(), target: target.into(), bidirectional: false, important: false,
        specificity: Default::default(), id: Some(id.into()), catalog_id: Some(catalog.into()),
    };
    let catalog = "🧱α".repeat(1500);
    let id = "turn🌎".repeat(1500);
    let authored = identity(&catalog, &id, "out");
    let other_catalog = identity("another", &id, "out");
    let different_rule = identity(&catalog, "another", "out");
    let revised_pair = identity(&catalog, &id, "new-out");
    let ambient = Puzzle2dKindCompatibility { catalog_id: None, ..authored.clone() };
    let (stepped, pending) = stepped_bytes(&authored);
    assert_eq!(stepped, bytes(&authored));
    assert!(pending >= 2);
    assert_eq!(bytes(&authored), bytes(&revised_pair));
    assert_ne!(bytes(&authored), bytes(&other_catalog));
    assert_ne!(bytes(&authored), bytes(&different_rule));
    assert_ne!(bytes(&authored), bytes(&ambient));
}
