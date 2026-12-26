/// 🕰️ A head written by an earlier fold version is no head, so its pair is replayed and never read as this version's.
#[test]
fn a_head_of_an_earlier_fold_version_is_no_head() {
    use semio_os_store_text_io::text_format::{HistoryHeadState, HISTORY_FOLD_VERSION};
    let head = HistoryHeadState { through: 2, revision: [7; 32], position: Default::default(), horizon: Default::default(), snapshot: vec![1] };
    let bytes = head.encode();
    assert_eq!(HistoryHeadState::decode(&bytes), Some(head));
    for version in 0_u32..HISTORY_FOLD_VERSION {
        let earlier = [version.to_le_bytes().as_slice(), &bytes[4..]].concat();
        assert_eq!(HistoryHeadState::decode(&earlier), None, "a head of fold version {version}");
    }
}

/// 🪟️ A window head starts the chain after its omitted edits and keeps what it omits: the log records it covers, the undone
/// and reordered ids and the omitted transitions, through its bytes and back. A head of an empty history, one that covers no
/// record, one whose position does not add up to its omitted edits, one with a pending redo and one that follows its whole
/// log, whatever the rest of it says, are no windows. A window head names no edit of the log it comes with.
#[test]
fn a_window_head_names_where_its_chain_starts() {
    use semio_os_store_text_io::text_format::{HistoryHeadHorizon, HistoryHeadPosition, HistoryHeadState};
    let ids = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    for (through, except, then, redo, omitted, transitions, window) in [
        (0, vec![], vec![], vec![], 0, Some(0), None),
        (1, vec![], vec![], vec![], 1, Some(0), Some((1, vec![], vec![], 0))),
        (300, vec![], vec![], vec![], 300, Some(7), Some((300, vec![], vec![], 7))),
        (5, ids(&["b", "c"]), ids(&["c"]), vec![], 4, Some(3), Some((5, ids(&["b", "c"]), ids(&["c"]), 3))),
        (0, vec![], vec![], vec![], 1, Some(0), None),
        (5, ids(&["b"]), vec![], vec![], 5, Some(1), None),
        (5, ids(&["e"]), vec![], ids(&["e"]), 4, Some(1), None),
        (300, vec![], vec![], vec![], 300, None, None),
    ] {
        let position = HistoryHeadPosition { except, then, redo, ..Default::default() };
        let head = HistoryHeadState { through, revision: [7; 32], position, horizon: HistoryHeadHorizon { before: [9; 32], omitted, omitted_transitions: transitions, links: Vec::new() }, snapshot: vec![1] };
        let decoded = HistoryHeadState::decode(&head.encode()).expect("the head reads back");
        assert_eq!(decoded, head);
        assert_eq!(decoded.window(), window.map(|facts| ([9; 32], omitted, facts)));
        if transitions.is_some() {
            assert!(decoded.applied(["later"].into_iter()).is_empty(), "the log of a window holds none of the covered edits");
        }
    }
}
