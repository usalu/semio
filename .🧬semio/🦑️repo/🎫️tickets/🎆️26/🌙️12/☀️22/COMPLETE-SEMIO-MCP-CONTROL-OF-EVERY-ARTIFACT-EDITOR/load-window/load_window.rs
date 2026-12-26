//! 🪟️ The load window of a saved pair: what a guest is handed so that opening it hydrates none of the edits its head covers.
use super::*;

/// 🪟️ The bytes to hand a guest instead of the stored log `spr`, and the window they were cut as: every edit and transition the
/// head covers is left out, the head says where the revision chain stands. `None`, and the whole log is loaded, without a current
/// head, with nothing to leave out, or while the head's history has an undone, reordered or redoable edit.
pub async fn load_window(spr: &[u8]) -> Option<(Vec<u8>, semio_os_spr::HistoryWindow)> {
    let head = current_history_head(spr).await?;
    let mut state = head.state;
    if !(state.position.except.is_empty() && state.position.then.is_empty() && state.position.redo.is_empty()) {
        return None;
    }
    let mut window = semio_os_spr::history_window(spr, usize::MAX).await.ok()?;
    let omitted = state.horizon.omitted + state.horizon.links.len() as u64;
    if omitted == 0 || head.edits == 0 || head.edits > window.log.edits.len() {
        return None;
    }
    window.omitted = head.edits;
    window.omitted_transitions = window.log.transitions.len();
    window.log.edits = window.log.edits.iter().skip(head.edits).cloned().collect::<Vec<_>>().into();
    window.log.transitions.clear();
    state.horizon = HistoryHeadHorizon { before: state.horizon.links.last().map_or(state.horizon.before, |link| link.prefix_digest), omitted, links: Vec::new() };
    state.through = 0;
    let state = state.encode();
    let options = semio_os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() };
    let bytes = semio_os_spr::encode_history_sealed(&window.log, Some(semio_os_spr::HistorySeal { state: &state, edits: 0, transitions: 0 }), &options).await.ok()?;
    Some((bytes, window))
}
