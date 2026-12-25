//! 👀️ What a viewer sees of the collapse, slot by slot: the graph window, the preview and the inspector all read this one projection, so a slot never shows two states at once.

use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload;
use crate::editor::wfc2d::slot_facts::authored_candidates;
use crate::editor::wfc2d::transient::{assignment_index, Wfc2dTransient};
use crate::Wfc2dSnapshot;
use std::collections::{BTreeMap, BTreeSet};

/// 🧺️ How many remaining tiles a slot view carries.
pub const WFC_2D_VIEW_CANDIDATES: usize = 8;

/// 🚦️ The one state a slot is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Wfc2dSlotState {
    Open,
    Restricted,
    Pinned,
    Collapsed,
    Contradiction,
}

/// 🔎️ One slot as every surface shows it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Wfc2dSlotView {
    pub id: String,
    pub state: Wfc2dSlotState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tile: Option<String>,
    pub count: u32,
    pub candidates: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub active: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub wave: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub undone: bool,
}

/// 🌊️ The whole board: its slots in document order and the edges the wave is passing over.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wfc2dCollapseView {
    pub slots: Vec<Wfc2dSlotView>,
    pub wave_edges: Vec<String>,
}

impl Wfc2dCollapseView {
    pub fn slot(&self, id: &str) -> Option<&Wfc2dSlotView> {
        self.slots.iter().find(|slot| slot.id == id)
    }
}

/// 👀️ Projects the document, the last solve and the live run onto what each slot shows; a finished run leaves no activity behind, only its contradiction.
pub fn collapse_view(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, fill: Option<&Wfc2dFillTickPayload>) -> Wfc2dCollapseView {
    let running = fill.filter(|run| !run.done);
    let wave: BTreeSet<&str> = running.map(|run| run.activity.wave.iter().map(String::as_str).collect()).unwrap_or_default();
    let undone: BTreeSet<&str> = running.map(|run| run.activity.undone.iter().map(String::as_str).collect()).unwrap_or_default();
    let active = running.and_then(|run| run.activity.active.as_deref());
    let conflict = fill.and_then(|run| run.activity.conflict.as_deref());
    let stored = assignment_index(transient, document);
    let slots = document
        .slots
        .iter()
        .map(|slot| {
            let id = slot.id.as_str();
            let authored = authored_candidates(document, slot);
            let solved = match fill {
                Some(run) => run.assignments.get(id).and_then(Option::as_deref),
                None => stored.get(id).copied(),
            };
            let pinned = slot.pinned_tile_id.as_deref().filter(|tile| document.tiles.iter().any(|known| known.id == *tile));
            let tile = pinned.or(solved).map(str::to_string);
            let open = fill.and_then(|run| run.open.get(id));
            let (state, count, candidates) = if conflict == Some(id) {
                match (&tile, open) {
                    (Some(tile), _) => (Wfc2dSlotState::Contradiction, 1, vec![tile.clone()]),
                    (None, Some(open)) => (Wfc2dSlotState::Contradiction, open.count, open.tiles.clone()),
                    (None, None) => (Wfc2dSlotState::Contradiction, 0, Vec::new()),
                }
            } else if let Some(tile) = &tile {
                (if pinned.is_some() { Wfc2dSlotState::Pinned } else { Wfc2dSlotState::Collapsed }, 1, vec![tile.clone()])
            } else {
                let state = if slot.allowed_tile_ids.is_empty() { Wfc2dSlotState::Open } else { Wfc2dSlotState::Restricted };
                match open {
                    Some(open) => (state, open.count, open.tiles.clone()),
                    None => (state, u32::try_from(authored.len()).unwrap_or(u32::MAX), authored),
                }
            };
            let tile = if state == Wfc2dSlotState::Contradiction { None } else { tile };
            Wfc2dSlotView { id: slot.id.clone(), state, tile, count, candidates: candidates.into_iter().take(WFC_2D_VIEW_CANDIDATES).collect(), active: active == Some(id), wave: wave.contains(id), undone: undone.contains(id) }
        })
        .collect();
    let touched = |id: &str| wave.contains(id) || active == Some(id) || conflict == Some(id);
    let wave_edges = document
        .edges
        .iter()
        .filter(|edge| (wave.contains(edge.from_slot_id.as_str()) && touched(&edge.to_slot_id)) || (wave.contains(edge.to_slot_id.as_str()) && touched(&edge.from_slot_id)))
        .map(|edge| edge.id.clone())
        .collect();
    Wfc2dCollapseView { slots, wave_edges }
}

/// 👁️ Slot id → tile id of every slot the windows show a tile for: what `keep-preview` pins and a picture export draws.
pub fn shown_assignments(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, fill: Option<&Wfc2dFillTickPayload>) -> BTreeMap<String, String> {
    collapse_view(document, transient, fill).slots.into_iter().filter_map(|slot| slot.tile.map(|tile| (slot.id, tile))).collect()
}

/// ⚠️ A contradiction in words. The search has usually rewound by the time it is shown, so the slot's count says which of the two happened.
pub fn contradiction_words(locale: semio_ui_locale::Locale, count: u32) -> String {
    match (locale, count) {
        (semio_ui_locale::Locale::De, 0) => "Widerspruch: keine Kachel passt".to_string(),
        (_, 0) => "Contradiction: no tile fits".to_string(),
        (semio_ui_locale::Locale::De, _) => format!("Widerspruch, zurückgenommen · wieder {count} möglich"),
        _ => format!("Contradicted, taken back · {count} possible again"),
    }
}

/// 🗝️ Everything the graph draws to say something about a slot or an edge; the legend has one row for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wfc2dMark {
    Open,
    Restricted,
    Pinned,
    Collapsed,
    Contradiction,
    TakenBack,
    Active,
    Wave,
    Undone,
    WaveEdge,
}

impl Wfc2dMark {
    pub const ALL: [Self; 10] = [Self::Open, Self::Restricted, Self::Pinned, Self::Collapsed, Self::Contradiction, Self::TakenBack, Self::Active, Self::Wave, Self::Undone, Self::WaveEdge];

    pub fn key(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Restricted => "restricted",
            Self::Pinned => "pinned",
            Self::Collapsed => "collapsed",
            Self::Contradiction => "contradiction",
            Self::TakenBack => "taken-back",
            Self::Active => "active",
            Self::Wave => "wave",
            Self::Undone => "undone",
            Self::WaveEdge => "wave-edge",
        }
    }

    /// 🔣️ The language-neutral sign, never colour alone.
    pub fn sign(self) -> &'static str {
        match self {
            Self::Open => "□",
            Self::Restricted => "⊂",
            Self::Pinned => "📌",
            Self::Collapsed => "✓",
            Self::Contradiction => "⚠∅",
            Self::TakenBack => "⚠↶",
            Self::Active => "▶",
            Self::Wave => "≈",
            Self::Undone => "↶",
            Self::WaveEdge => "━",
        }
    }
}

/// 🧷️ The marks one slot shows: its state first, then what the last step did to it.
pub fn mark_kinds(slot: &Wfc2dSlotView) -> Vec<Wfc2dMark> {
    let Wfc2dSlotView { id: _, state, tile: _, count, candidates: _, active, wave, undone } = slot;
    let state = match state {
        Wfc2dSlotState::Open => Wfc2dMark::Open,
        Wfc2dSlotState::Restricted => Wfc2dMark::Restricted,
        Wfc2dSlotState::Pinned => Wfc2dMark::Pinned,
        Wfc2dSlotState::Collapsed => Wfc2dMark::Collapsed,
        Wfc2dSlotState::Contradiction if *count == 0 => Wfc2dMark::Contradiction,
        Wfc2dSlotState::Contradiction => Wfc2dMark::TakenBack,
    };
    std::iter::once(state).chain([(*active, Wfc2dMark::Active), (*wave, Wfc2dMark::Wave), (*undone, Wfc2dMark::Undone)].into_iter().filter_map(|(on, mark)| on.then_some(mark))).collect()
}

/// 🔣️ The signs of what is happening to a slot: a contradiction, then what the last step did.
pub fn marks(slot: &Wfc2dSlotView) -> String {
    let mut signs = String::new();
    for (on, sign) in [(slot.state == Wfc2dSlotState::Contradiction, "⚠"), (slot.active, Wfc2dMark::Active.sign()), (slot.wave, Wfc2dMark::Wave.sign()), (slot.undone, Wfc2dMark::Undone.sign())] {
        if on {
            signs.push_str(sign);
        }
    }
    signs
}

/// 🏷️ One line of at most `room` characters: signs, id, then the tile or the candidate count and the candidates that fit.
pub fn caption(slot: &Wfc2dSlotView, room: usize) -> String {
    let signs = marks(slot);
    let head = if signs.is_empty() { slot.id.clone() } else { format!("{signs} {}", slot.id) };
    let body = match slot.state {
        Wfc2dSlotState::Pinned => format!("{}{}", Wfc2dMark::Pinned.sign(), slot.tile.as_deref().unwrap_or_default()),
        Wfc2dSlotState::Collapsed => format!("{}{}", Wfc2dMark::Collapsed.sign(), slot.tile.as_deref().unwrap_or_default()),
        Wfc2dSlotState::Contradiction if slot.count == 0 => "∅".to_string(),
        Wfc2dSlotState::Contradiction => format!("↶{}:{}", slot.count, slot.candidates.join(",")),
        Wfc2dSlotState::Restricted => format!("{}{}:{}", Wfc2dMark::Restricted.sign(), slot.count, slot.candidates.join(",")),
        Wfc2dSlotState::Open => format!("{}:{}", slot.count, slot.candidates.join(",")),
    };
    fit(&format!("{head} {body}"), room)
}

/// ✂️ `text` cut to `room` characters with an ellipsis.
pub fn fit(text: &str, room: usize) -> String {
    match text.chars().count() <= room {
        true => text.to_string(),
        false => text.chars().take(room.saturating_sub(1)).chain(std::iter::once('…')).collect(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
