//! 🪟️ A window over a history log for an owner that holds only the newest edits: what it loads, what it fetches later and how what it
//! appends reaches the whole log. Older edits stay with whoever holds the stored bytes.
use super::*;

/// 🚫️ Why a window could not be served or saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryWindowError {
    /// 🩹️ The stored log does not decode where it was asked: `history.edit-damaged`.
    Damaged,
    /// 🚚️ The stored log no longer holds the history the window was cut from: `history.moved`.
    Moved,
}

impl HistoryWindowError {
    /// 🏷️ The stable code of the refusal.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Damaged => "history.edit-damaged",
            Self::Moved => "history.moved",
        }
    }
}

/// 🪟️ The newest edits and transitions of a history, and how many older ones were left out before them.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryWindow {
    pub omitted: usize,
    pub omitted_transitions: usize,
    pub log: HistoryLog,
}

/// 🔎️ Decodes the stored log, verifying every record.
async fn stored(spr: &[u8]) -> Result<HistoryLog, HistoryWindowError> {
    decode_history(spr, &DecodeOptions { verification: VerificationLevel::Full, ..Default::default() }).await.map_err(|_| HistoryWindowError::Damaged)
}

/// 🪟️ The window of at most the newest `keep` edits of `spr`; transitions, composition, conflicts and viewer stay whole.
pub async fn history_window(spr: &[u8], keep: usize) -> Result<HistoryWindow, HistoryWindowError> {
    let mut log = stored(spr).await?;
    let omitted = log.edits.len().saturating_sub(keep);
    if omitted > 0 {
        log.edits = log.edits.iter().skip(omitted).cloned().collect::<Vec<_>>().into();
    }
    Ok(HistoryWindow { omitted, omitted_transitions: 0, log })
}

/// 📤️ The `count` edits from position `from` of the whole log, for an owner whose window starts at `omitted` with `first`.
pub async fn history_window_edits(spr: &[u8], from: usize, count: usize, omitted: usize, first: Option<&str>) -> Result<Vec<HistoryEdit>, HistoryWindowError> {
    let log = stored(spr).await?;
    if first.is_some_and(|first| log.edits.iter().nth(omitted).is_none_or(|edit| edit.id != first)) || from.saturating_add(count) > log.edits.len() {
        return Err(HistoryWindowError::Moved);
    }
    Ok(log.edits.iter().skip(from).take(count).cloned().collect())
}

/// 💾️ The bytes to append to the whole log `spr` so that it holds what `after` added to the window `before`. Nothing older than the
/// window is needed from the owner. [`HistoryWindowError::Moved`] when `after` is no append of `before`, or `spr` no longer ends with it.
pub async fn history_window_tail(spr: &[u8], before: &HistoryWindow, after: &HistoryLog) -> Result<Vec<u8>, HistoryWindowError> {
    let mut whole = stored(spr).await?;
    let held = &before.log;
    let ends_alike = whole.edits.len() == before.omitted + held.edits.len() && whole.edits.iter().skip(before.omitted).eq(held.edits.iter()) && whole.transitions.len() == before.omitted_transitions + held.transitions.len() && whole.transitions[before.omitted_transitions.min(whole.transitions.len())..] == held.transitions[..];
    let appends = held.edits.len() <= after.edits.len() && held.edits.iter().zip(after.edits.iter()).all(|(held, after)| held == after) && after.transitions.starts_with(&held.transitions);
    if !ends_alike || !appends {
        return Err(HistoryWindowError::Moved);
    }
    whole.edits = whole.edits.iter().cloned().chain(after.edits.iter().skip(held.edits.len()).cloned()).collect::<Vec<_>>().into();
    whole.transitions.extend(after.transitions.iter().skip(held.transitions.len()).cloned());
    let next = encode_history(&whole, &EncodeOptions { write_backwards_section: true, ..Default::default() }).await.map_err(|_| HistoryWindowError::Damaged)?;
    history_tail(spr, &next).await.map_err(|_| HistoryWindowError::Damaged)?.ok_or(HistoryWindowError::Moved)
}
