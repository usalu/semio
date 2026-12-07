//! 🧪️ Synthetic peers exercise the protocol without connecting to a display.
use super::*;

const ID: RequestId = RequestId { operation: 9, generation: 4 };
fn begin(limit: usize) -> X11Transfer {
    let (mut scan, start) = X11Transfer::new(ID, 100, limit);
    assert_eq!(start, Action::ConvertUtf8Selection);
    assert_eq!(scan.advance(ID, 1, Event::SelectionNotify { available: true }).unwrap().action, Action::ReadProperty { offset_32: 0, length_32: 1024 });
    scan
}
fn value<'a>(row: &'a str, key: &str) -> &'a str { row.split_once(key).unwrap().1 }
fn hex(s: &str) -> Vec<u8> { s.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect() }

#[test]
fn neutral_cases_drive_incremental_protocol() {
    let fixture = include_str!("🔣️.json");
    for row in fixture.split('{').skip(1) {
        let chunks = value(row, "\"chunks\":[").split_once(']').unwrap().0;
        let chunks: Vec<Vec<u8>> = chunks.split(',').map(|s| hex(s.trim().trim_matches('"'))).collect();
        let limit: usize = value(row, "\"limit\":").split(',').next().unwrap().trim().parse().unwrap();
        let valid = value(row, "\"valid\":").trim_start().starts_with("true");
        let mut transfer = begin(limit);
        assert_eq!(transfer.advance(ID, 2, Event::Incremental { minimum_bytes: 0 }).unwrap().action, Action::DeleteProperty);
        let mut accepted = Vec::new();
        let mut failed = false;
        for chunk in chunks.iter().filter(|c| !c.is_empty()) {
            assert_eq!(transfer.advance(ID, 3, Event::PropertyNotify).unwrap().action, Action::ReadProperty { offset_32: 0, length_32: 1024 });
            match transfer.advance(ID, 4, Event::Text { bytes: chunk, bytes_after: 0 }) {
                Ok(turn) => { accepted.extend_from_slice(turn.bytes); assert_eq!(turn.action, Action::DeleteProperty); },
                Err(_) => { failed = true; break; },
            }
        }
        if !failed {
            transfer.advance(ID, 5, Event::PropertyNotify).unwrap();
            match transfer.advance(ID, 6, Event::Text { bytes: &[], bytes_after: 0 }) {
                Ok(turn) => { assert_eq!(turn.action, Action::DeleteProperty); assert_eq!(transfer.advance(ID, 7, Event::PropertyDeleted).unwrap().action, Action::Complete); },
                Err(_) => failed = true,
            }
        }
        assert_eq!(!failed, valid, "{row}");
        if valid { assert!(std::str::from_utf8(&accepted).is_ok()); }
        assert_eq!(transfer.close(ID).unwrap(), Some(Action::Close));
        assert_eq!(transfer.close(ID).unwrap(), None);
    }
}

#[test]
fn normal_property_paginates_in_x11_units_and_handles_empty() {
    let mut t = begin(7);
    let a = t.advance(ID, 2, Event::Text { bytes: b"abcd", bytes_after: 3 }).unwrap();
    assert_eq!(a.bytes, b"abcd");
    assert_eq!(a.action, Action::ReadProperty { offset_32: 1, length_32: 1024 });
    assert_eq!(t.advance(ID, 3, Event::Text { bytes: b"efg", bytes_after: 0 }).unwrap().action, Action::DeleteProperty);
    assert_eq!(t.advance(ID, 4, Event::PropertyDeleted).unwrap().action, Action::Complete);
    let mut empty = begin(0);
    assert_eq!(empty.advance(ID, 2, Event::Text { bytes: b"", bytes_after: 0 }).unwrap().action, Action::DeleteProperty);
    assert_eq!(empty.advance(ID, 3, Event::PropertyDeleted).unwrap().action, Action::Complete);
}

#[test]
fn identity_cancellation_deadline_and_protocol_close() {
    let (mut absent, _) = X11Transfer::new(ID, 100, 8);
    assert!(matches!(absent.advance(ID, 1, Event::SelectionNotify { available: false }), Err(Failure::Unavailable)));
    let mut t = begin(8);
    assert!(matches!(t.advance(RequestId { generation: 5, ..ID }, 2, Event::Cancel), Err(Failure::Stale)));
    assert!(matches!(t.advance(ID, 2, Event::Cancel), Err(Failure::Cancelled)));
    assert_eq!(t.close(ID), Ok(Some(Action::Close)));
    let mut t = begin(8);
    assert!(matches!(t.advance(ID, 100, Event::PropertyNotify), Err(Failure::Deadline)));
    let mut t = begin(8);
    assert!(matches!(t.advance(ID, 2, Event::Text { bytes: b"abc", bytes_after: 1 }), Err(Failure::Protocol)));
    let mut t = begin(8);
    assert!(matches!(t.advance(ID, 2, Event::OwnerChanged), Err(Failure::OwnerChanged)));
    let mut t = begin(8);
    assert!(matches!(t.advance(ID, 2, Event::Incremental { minimum_bytes: 9 }), Err(Failure::Oversize)));
    let mut t = begin(4);
    assert!(matches!(t.advance(ID, 2, Event::Text { bytes: b"abcd", bytes_after: 1 }), Err(Failure::Oversize)));
}

#[test]
fn incremental_chunk_paginates_before_acknowledgement() {
    let mut t = begin(4100);
    assert_eq!(t.advance(ID, 2, Event::Incremental { minimum_bytes: 4100 }).unwrap().action, Action::DeleteProperty);
    assert_eq!(t.advance(ID, 3, Event::Tick).unwrap().action, Action::Wait);
    t.advance(ID, 4, Event::PropertyNotify).unwrap();
    assert_eq!(t.advance(ID, 5, Event::Text { bytes: &[b'x'; 4096], bytes_after: 4 }).unwrap().action, Action::ReadProperty { offset_32: 1024, length_32: 1024 });
    assert_eq!(t.advance(ID, 6, Event::Text { bytes: b"yyyy", bytes_after: 0 }).unwrap().action, Action::DeleteProperty);
    t.advance(ID, 7, Event::PropertyNotify).unwrap();
    assert_eq!(t.advance(ID, 8, Event::Text { bytes: b"", bytes_after: 0 }).unwrap().action, Action::DeleteProperty);
    assert_eq!(t.advance(ID, 9, Event::PropertyDeleted).unwrap().action, Action::Complete);
}
