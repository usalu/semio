//! 🪟️ A folder document opens by its saved head: the guest is handed the load window of the stored log, saves by appending to the
//! whole log, and the whole history is loaded only when the guest says a request needs it.
use super::*;

/// 🚫️ The guest's refusal of a request that needs history its window left out.
pub const HISTORY_WINDOWED_FAULT_CODE: &str = "history.windowed";

/// 🪟️ What a windowed guest holds: the bytes it was handed or last returned, and the window the whole log must end with.
#[derive(Clone)]
pub struct GuestWindow {
    pub spr: Vec<u8>,
    pub window: store::os_spr::HistoryWindow,
}

/// 📝️ Why a stored head was passed over although the document has one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeadNote {
    Damaged,
    Outdated,
}

impl HeadNote {
    /// 🏷️ The stable code of the note.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Damaged => "head-damaged",
            Self::Outdated => "head-outdated",
        }
    }

    /// 💬️ The note a reader of the artifact's notices sees.
    pub const fn text(self) -> &'static str {
        match self {
            Self::Damaged => "head-damaged: the saved head is damaged, the whole history was loaded · der gespeicherte Kopfstand ist beschädigt, die ganze Historie wurde geladen",
            Self::Outdated => "head-outdated: the saved head is outdated, the whole history was loaded · der gespeicherte Kopfstand ist veraltet, die ganze Historie wurde geladen",
        }
    }
}

/// 🧭️ How the stored log is loaded.
pub enum LoadPlan {
    Window(GuestWindow),
    Whole(Option<HeadNote>),
}

/// 🧭️ The load window of `spr` when it has a current head; else the whole log, with a note when a head was there and could not be used.
pub async fn plan(spr: &[u8]) -> LoadPlan {
    if let Some((spr, window)) = store::os_store::text_format::load_window(spr).await {
        return LoadPlan::Window(GuestWindow { spr, window });
    }
    LoadPlan::Whole(match store::os_spr::history_head(spr).await {
        Ok(store::os_spr::HistoryHead::Corrupt) => Some(HeadNote::Damaged),
        Ok(store::os_spr::HistoryHead::Stale) => Some(HeadNote::Outdated),
        Ok(store::os_spr::HistoryHead::Current { .. }) if store::os_store::text_format::current_history_head(spr).await.is_none() => Some(HeadNote::Outdated),
        _ => None,
    })
}

impl GuestWindow {
    /// 💾️ The whole log after the guest returned `guest`: `whole` with what the guest added to its window appended, and the window it
    /// holds from now on. `None` when the guest added nothing.
    pub async fn appended(&self, whole: &[u8], guest: Vec<u8>) -> Result<Option<(Vec<u8>, Self)>, Fault> {
        let after = store::os_spr::decode_history(&guest, &store::os_spr::DecodeOptions::default()).await.map_err(|error| Fault { code: "folder.persistence".into(), message: format!("the editor's history does not decode: {error}") })?;
        if after.edits.len() == self.window.log.edits.len() && after.transitions.len() == self.window.log.transitions.len() {
            return Ok(None);
        }
        let tail = store::os_spr::history_window_tail(whole, &self.window, &after).await.map_err(|error| Fault { code: error.code().into(), message: format!("{}: the stored history does not continue the history the editor opened", error.code()) })?;
        let mut next = whole.to_vec();
        next.extend_from_slice(&tail);
        let window = store::os_spr::HistoryWindow { omitted: self.window.omitted, omitted_transitions: self.window.omitted_transitions, log: after };
        Ok(Some((next, Self { spr: guest, window })))
    }
}

/// 🚫️ Whether the guest refused because its window leaves out history the request needs.
pub fn refused_windowed(result: &Result<Vec<AppFrame>, Fault>) -> bool {
    match result {
        Err(fault) => fault.code == HISTORY_WINDOWED_FAULT_CODE,
        Ok(frames) => frames.iter().any(|frame| matches!(frame, AppFrame::Error(fault) if fault.code == HISTORY_WINDOWED_FAULT_CODE)),
    }
}
