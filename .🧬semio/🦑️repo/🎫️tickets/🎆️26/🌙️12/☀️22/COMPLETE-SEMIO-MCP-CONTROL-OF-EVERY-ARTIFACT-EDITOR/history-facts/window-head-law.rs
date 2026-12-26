/// 🪟️ A window head starts the chain after its omitted edits and keeps what it omits: the log records it covers, the undone
/// and reordered ids and the omitted transitions, through its bytes and back. A head of an empty history, one that covers no
/// record, one whose position does not add up to its omitted edits and one with a pending redo are no windows.
#[test]
fn a_window_head_names_where_its_chain_starts() {
    use semio_os_store_text_io::text_format::{HistoryHeadHorizon, HistoryHeadPosition, HistoryHeadState};
    let ids = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    for (through, except, then, redo, omitted, transitions, window) in [
        (0, vec![], vec![], vec![], 0, 0, None),
        (1, vec![], vec![], vec![], 1, 0, Some((1, vec![], vec![], 0))),
        (300, vec![], vec![], vec![], 300, 7, Some((300, vec![], vec![], 7))),
        (5, ids(&["b", "c"]), ids(&["c"]), vec![], 4, 3, Some((5, ids(&["b", "c"]), ids(&["c"]), 3))),
        (0, vec![], vec![], vec![], 1, 0, None),
        (5, ids(&["b"]), vec![], vec![], 5, 1, None),
        (5, ids(&["e"]), vec![], ids(&["e"]), 4, 1, None),
    ] {
        let position = HistoryHeadPosition { except, then, redo, ..Default::default() };
        let head = HistoryHeadState { through, revision: [7; 32], position, horizon: HistoryHeadHorizon { before: [9; 32], omitted, omitted_transitions: transitions, links: Vec::new() }, snapshot: vec![1] };
        let decoded = HistoryHeadState::decode(&head.encode()).expect("the head reads back");
        assert_eq!(decoded.window(), window.map(|facts| ([9; 32], omitted, facts)));
    }
}
