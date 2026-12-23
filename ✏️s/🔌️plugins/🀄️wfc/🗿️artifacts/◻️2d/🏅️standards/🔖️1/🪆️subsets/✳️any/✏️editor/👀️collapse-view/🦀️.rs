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

/// 👀️ Projects the document, the last solve and the live run onto what each slot shows.
pub fn collapse_view(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, fill: Option<&Wfc2dFillTickPayload>) -> Wfc2dCollapseView {
    let traced: BTreeMap<&str, &str> = fill.filter(|run| !run.done).map(|run| run.trace.iter().filter(|event| !event.discarded).map(|event| (event.slot_id.as_str(), event.tile_id.as_str())).collect()).unwrap_or_default();
    let wave: BTreeSet<&str> = fill.map(|run| run.activity.wave.iter().map(String::as_str).collect()).unwrap_or_default();
    let undone: BTreeSet<&str> = fill.map(|run| run.activity.undone.iter().map(String::as_str).collect()).unwrap_or_default();
    let active = fill.and_then(|run| run.activity.active.as_deref());
    let conflict = fill.and_then(|run| run.activity.conflict.as_deref());
    let stored = assignment_index(transient, document);
    let slots = document
        .slots
        .iter()
        .map(|slot| {
            let id = slot.id.as_str();
            let authored = authored_candidates(document, slot);
            let solved = match fill {
                Some(run) => traced.get(id).copied().or_else(|| run.assignments.get(id).and_then(Option::as_deref)),
                None => stored.get(id).copied(),
            };
            let pinned = slot.pinned_tile_id.as_deref().filter(|tile| document.tiles.iter().any(|known| known.id == *tile));
            let tile = pinned.or(solved).map(str::to_string);
            let open = fill.and_then(|run| run.open.get(id));
            let (state, count, candidates) = if conflict == Some(id) {
                (Wfc2dSlotState::Contradiction, 0, Vec::new())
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

/// 🔣️ The language-neutral signs of what is happening to a slot, never colour alone.
pub fn marks(slot: &Wfc2dSlotView) -> String {
    let mut marks = String::new();
    for (on, sign) in [(slot.state == Wfc2dSlotState::Contradiction, '⚠'), (slot.active, '▶'), (slot.wave, '≈'), (slot.undone, '↶')] {
        if on {
            marks.push(sign);
        }
    }
    marks
}

/// 🏷️ One line of at most `room` characters: signs, id, then the tile or the candidate count and the candidates that fit.
pub fn caption(slot: &Wfc2dSlotView, room: usize) -> String {
    let signs = marks(slot);
    let head = if signs.is_empty() { slot.id.clone() } else { format!("{signs} {}", slot.id) };
    let body = match slot.state {
        Wfc2dSlotState::Pinned => format!("📌{}", slot.tile.as_deref().unwrap_or_default()),
        Wfc2dSlotState::Collapsed => format!("✓{}", slot.tile.as_deref().unwrap_or_default()),
        Wfc2dSlotState::Contradiction => "∅".to_string(),
        Wfc2dSlotState::Restricted => format!("⊂{}:{}", slot.count, slot.candidates.join(",")),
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
