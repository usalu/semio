/// 🪫️ A turn that only paid for the invocation is idle; every other row is not.
#[test]
fn only_a_turn_that_moved_nothing_of_its_own_is_idle() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪫️receiver-idle/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let flag = |name: &str| row[name].as_bool().unwrap();
        assert_eq!(super::idle_turn(flag("moved"), u128::from(row["receiverWork"].as_u64().unwrap()), flag("ready"), flag("interrupted")), flag("idle"), "{row}");
    }
}

/// 🪟️ A borrowed window preserves original custody and never reads outside its verified extent.
#[test]
fn verified_snapshot_window_follows_the_shared_ranges() {
    use protocol::RetainedWireByteSource;
    let source = b"0123456789".to_vec();
    let identity = source.original_source_identity();
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪟️snapshot-range/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let start = row["start"].as_u64().unwrap() as usize;
        let end = row["end"].as_u64().unwrap() as usize;
        let range = super::SnapshotSourceRange::new(&source, identity, (start, end));
        if row["valid"].as_bool().unwrap() {
            let range = range.unwrap();
            assert_eq!(range.original_source_identity().range_start, start);
            assert_eq!(range.original_source_identity().extent, end - start);
            let bytes: Vec<_> = (0..end - start).map(|i| range.byte_at(i).unwrap()).collect();
            assert_eq!(bytes, row["text"].as_str().unwrap().as_bytes());
            assert_eq!(range.byte_at(end - start), None);
            assert_eq!(range.contiguous(0, end - start).unwrap(), bytes);
            assert!(range.contiguous(0, end - start + 1).is_none());
        } else { assert!(range.is_err()); }
    }
    let mut changed = identity; changed.authority = Some((1, 2));
    assert!(super::SnapshotSourceRange::new(&source, changed, (0, 1)).is_err());
}

/// 🧱️ A page boundary never lets a source window borrow bytes from its neighbour.
#[test]
fn verified_snapshot_window_clips_fragmented_pages() {
    use protocol::{OriginalWireSourceIdentity, RetainedWireByteSource};
    struct Pages;
    impl RetainedWireByteSource for Pages {
        fn original_source_identity(&self) -> OriginalWireSourceIdentity { OriginalWireSourceIdentity { address: 17, extent: 8, range_start: 4, authority: Some((3, 5)) } }
        fn byte_at(&self, index: usize) -> Option<u8> { b"abcdefgh".get(index).copied() }
        fn contiguous_prefix(&self, start: usize, maximum: usize) -> Option<&[u8]> {
            let end = (start / 4 * 4 + 4).min(8).min(start.checked_add(maximum)?);
            if start >= end { None } else { b"abcdefgh".get(start..end) }
        }
    }
    let source = Pages;
    let view = super::SnapshotSourceRange::new(&source, source.original_source_identity(), (2, 6)).unwrap();
    assert_eq!(view.original_source_identity(), OriginalWireSourceIdentity { address: 17, extent: 4, range_start: 6, authority: Some((3, 5)) });
    assert_eq!(view.contiguous_prefix(0, 100), Some(&b"cd"[..]));
    assert_eq!(view.contiguous_prefix(2, 100), Some(&b"ef"[..]));
    assert_eq!(view.contiguous_prefix(4, 100), None);
}
