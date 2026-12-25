//! 🧺️ The commands that act on several slots at once: each is one batch of mutations, so one undo step. They address
//! the ids they are given, else the selected slots of the shared domain. See [`super`].

use super::*;
use crate::editor::wfc3d::modes::edit::tools::fill::problem::{Wfc3dClosingRuns, Wfc3dRunScope, Wfc3dRunScopes, Wfc3dShownAssignments};
use crate::editor::wfc3d::modes::edit::windows::preview::scene::slot_target;
use crate::editor::wfc3d::neighbourhood;
use crate::mutations::restrict_slot;
use crate::schema::mutations::set_slot_pins::{pinning, KEEP_PIN, UNPIN};
use crate::schema::mutations::set_slot_restrictions::{restricting, KEEP_RESTRICTION, WFC_3D_SLOT_EDIT_LEAVES};
use std::collections::{BTreeMap, BTreeSet, HashSet};

const SELECT_HOP_REQUEST: u64 = 0x0077_fc3d_5e1e;
/// ⏯️ The start above is refused while a run is live; this hop lets a paused one go on, and it takes the new request.
const RESUME_HOP_REQUEST: u64 = 0x0077_fc3d_9e50;
/// 🪜️ How many named ids or slots one step of a multi-slot edit reads.
pub const WFC_3D_SLOT_EDIT_STEP: usize = 4_096;

/// 🧾️ What a command may read beside the document and the pane config.
#[derive(Clone, Debug, Default)]
pub struct Wfc3dCommandScope {
    pub instance: u32,
    pub revision: Vec<u8>,
    pub selected: Vec<String>,
    pub shown: BTreeMap<String, String>,
    pub stale: bool,
    pub window_id: Option<String>,
    pub locale: Option<semio_ui_locale::Locale>,
}

impl Wfc3dCommandScope {
    /// 🪪️ The scope of one command of an app instance on one document revision: its selection, what its preview shows, and
    /// whether the preview still shows another revision.
    pub fn of(instance: u32, revision: &[u8; 32], selected: &[String]) -> Self {
        let shown = Wfc3dShownAssignments::get(instance, revision);
        let stale = shown.is_empty() && Wfc3dShownAssignments::is_stale(instance, revision);
        Self { instance, revision: revision.to_vec(), selected: selected.to_vec(), shown, stale, window_id: None, locale: None }
    }

    /// 🪟️ The scope of a command dispatched by a person: their language, and the window its run belongs to, which is the
    /// view's preview window from whichever window the command comes, so that one view has one run; without one, the
    /// window the view names, else the focused one.
    pub fn in_window(mut self, view: Option<&semio_plugin::ViewModel>) -> Self {
        self.window_id = view.and_then(|view| {
            let preview = view.window_instances.iter().find(|window| window.window_kind_id == crate::editor::wfc3d::modes::edit::windows::preview::WFC_3D_PREVIEW_WINDOW);
            preview.map(|window| window.id.clone()).or_else(|| view.window_id.clone()).or_else(|| view.focused_window_id.clone())
        });
        self.locale = view.map(|view| view.locale);
        self
    }

    fn run_effects(&self) -> Result<Vec<Effect>, Fault> {
        if Wfc3dClosingRuns::holds(self.instance) {
            return Err(fault("wfc3d.run.closing", "The cancelled run is still closing. Try again in a moment."));
        }
        let window = self.window_id.as_deref().ok_or_else(|| fault("wfc3d.window.required", "A fill run starts from a window."))?;
        let resume = Effect::DispatchAction { req: RequestId(RESUME_HOP_REQUEST), action: semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID.into(), args: None, delay_ms: 0 };
        Ok(fill::start_fill_effects(window).into_iter().chain([resume]).collect())
    }

    fn slots(&self, document: &Wfc3dSnapshot, ids: &[String]) -> BTreeSet<String> {
        let named: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let selected: BTreeSet<&str> = self.selected.iter().map(String::as_str).collect();
        document.slots.iter().filter(|slot| if named.is_empty() { selected.contains(slot_target(&slot.id).as_str()) } else { named.contains(slot.id.as_str()) }).map(|slot| slot.id.clone()).collect()
    }
}

fn fault(code: &'static str, message: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

/// 🕳️ The refusal of an edit that names `slots` slots the document does not have; nothing of the edit is applied.
pub fn unknown_slot(slots: usize) -> Fault {
    fault("wfc3d.slot.unknown", "A named slot is not in the document.").with_param("count", slots.to_string())
}

/// 🚫️ The refusal of a pin that `slots` of the targeted slots exclude by their restriction; nothing of the edit is applied.
pub fn excluded_tile(slots: usize) -> Fault {
    fault("wfc3d.slot.tile-excluded", "A restriction excludes this tile. Change or lift the restriction first.").with_param("count", slots.to_string())
}

fn batch(mutations: Vec<Wfc3dMutation>) -> Emit<Wfc3dMutation, Wfc3dConfigMutation> {
    if mutations.is_empty() {
        Emit::default()
    } else {
        Emit::mutations(mutations)
    }
}

fn select_effect(ids: &BTreeSet<String>) -> Effect {
    let targets = ids.iter().map(|id| format!("{{\"granularity\":\"node\",\"id\":{}}}", semio_framework_pack_json::to_json_string(&slot_target(id)))).collect::<Vec<_>>().join(",");
    Effect::DispatchAction {
        req: RequestId(SELECT_HOP_REQUEST),
        action: "interactionSelect".into(),
        args: Some(semio_framework_value::dsl_value!({ "domainId": WFC_3D_INTERACTION_DOMAIN, "targets": format!("[{targets}]"), "merge": "replace", "method": "pick" })),
        delay_ms: 0,
    }
}

fn chosen_tiles(document: &Wfc3dSnapshot, config: &Wfc3dConfig, tiles: &[String]) -> Result<Vec<String>, Fault> {
    let mut chosen: Vec<String> = if tiles.is_empty() { wfc3d_active_tile_id(config, document).into_iter().collect() } else { tiles.to_vec() };
    chosen.sort();
    chosen.dedup();
    if chosen.is_empty() || chosen.iter().any(|tile| !document.tiles.iter().any(|declared| &declared.id == tile)) {
        return Err(fault("wfc3d.tile.unknown-pin", "No tile is armed or the named tile is not declared."));
    }
    Ok(chosen)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotEditKind {
    Pin,
    Restrict,
    Release,
    Keep,
}

/// 🪜️ A multi-slot edit planned in bounded steps and emitted as ONE undo step: a few slot changes as single-slot
/// operations, more as one packed operation for the pins and one for the restrictions.
pub struct Wfc3dSlotEdit {
    kind: SlotEditKind,
    named: Vec<String>,
    by_target: bool,
    wanted: HashSet<String>,
    indexed: usize,
    everything: bool,
    matched: usize,
    tiles: Vec<String>,
    words: BTreeMap<String, u16>,
    shown: BTreeMap<String, String>,
    pins: Vec<u16>,
    restrictions: Vec<u16>,
    changes: usize,
    excluded: usize,
}

impl Wfc3dSlotEdit {
    /// 🚦️ Checks what can be refused before any slot is read; `None` for a command that edits no set of slots.
    pub fn begin(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, config: &Wfc3dConfig, scope: &Wfc3dCommandScope) -> Result<Option<Self>, Fault> {
        let (kind, ids, tiles) = match command {
            Wfc3dEditorCommand::PinSlots { ids, tile_id } => {
                let named = if tile_id.is_empty() { Vec::new() } else { vec![tile_id.clone()] };
                (SlotEditKind::Pin, ids, vec![chosen_tiles(document, config, &named)?.remove(0)])
            }
            Wfc3dEditorCommand::RestrictSlots { ids, tile_ids } => {
                let mut tiles = chosen_tiles(document, config, tile_ids)?;
                if tiles.len() == document.tiles.len() {
                    tiles.clear();
                }
                (SlotEditKind::Restrict, ids, tiles)
            }
            Wfc3dEditorCommand::ReleaseSlots { ids } => (SlotEditKind::Release, ids, Vec::new()),
            Wfc3dEditorCommand::KeepPreview { ids } => (SlotEditKind::Keep, ids, Vec::new()),
            _ => return Ok(None),
        };
        let by_target = ids.is_empty();
        let named = if by_target { scope.selected.clone() } else { ids.clone() };
        if kind == SlotEditKind::Keep && scope.shown.is_empty() {
            return Err(if scope.stale {
                fault("wfc3d.preview.stale", "The document changed after this solve. Solve again, then keep the result.")
            } else {
                fault("wfc3d.preview.nothing-shown", "Solve first, then keep what the preview shows.")
            });
        }
        if kind != SlotEditKind::Keep && named.is_empty() {
            return Err(fault("wfc3d.selection.empty", "Select at least one slot."));
        }
        let words: BTreeMap<String, u16> = document.tiles.iter().zip(0..UNPIN).map(|(tile, index)| (tile.id.clone(), index)).collect();
        let everything = named.is_empty();
        let shown = if kind == SlotEditKind::Keep { scope.shown.clone() } else { BTreeMap::new() };
        Ok(Some(Self { kind, named, by_target, wanted: HashSet::new(), indexed: 0, everything, matched: 0, tiles, words, shown, pins: Vec::new(), restrictions: Vec::new(), changes: 0, excluded: 0 }))
    }

    /// 📊️ The named ids and slots read so far.
    pub fn read(&self) -> usize {
        self.indexed + self.pins.len()
    }

    /// 👣️ Reads at most `budget` named ids and slots; `true` once every slot is planned.
    pub fn step(&mut self, document: &Wfc3dSnapshot, mut budget: usize) -> bool {
        let next = self.indexed.saturating_add(budget).min(self.named.len());
        self.wanted.extend(self.named[self.indexed..next].iter().cloned());
        budget -= next - self.indexed;
        self.indexed = next;
        if self.indexed < self.named.len() {
            return false;
        }
        let from = self.pins.len();
        let to = from.saturating_add(budget).min(document.slots.len());
        for slot in &document.slots[from..to] {
            let hit = self.everything || if self.by_target { self.wanted.contains(&slot_target(&slot.id)) } else { self.wanted.contains(&slot.id) };
            let (mut pin, mut restriction) = (KEEP_PIN, KEEP_RESTRICTION);
            if hit {
                self.matched += 1;
                let restricted = &slot.restricted_tile_ids;
                match self.kind {
                    SlotEditKind::Pin => {
                        if !restricted.is_empty() && !restricted.contains(&self.tiles[0]) {
                            self.excluded += 1;
                        } else if slot.pinned_tile_id.as_ref() != Some(&self.tiles[0]) {
                            pin = self.words.get(&self.tiles[0]).copied().unwrap_or(KEEP_PIN);
                        }
                    }
                    SlotEditKind::Restrict => {
                        if restricted != &self.tiles {
                            restriction = 0;
                        }
                    }
                    SlotEditKind::Release => {
                        if slot.pinned_tile_id.is_some() {
                            pin = UNPIN;
                        }
                        if !restricted.is_empty() {
                            restriction = 0;
                        }
                    }
                    SlotEditKind::Keep => {
                        if let Some(tile) = self.shown.get(&slot.id).filter(|tile| slot.pinned_tile_id.as_ref() != Some(*tile)) {
                            if !restricted.is_empty() && !restricted.contains(tile) {
                                self.excluded += 1;
                            } else {
                                pin = self.words.get(tile).copied().unwrap_or(KEEP_PIN);
                            }
                        }
                    }
                }
            }
            self.changes += usize::from(pin != KEEP_PIN) + usize::from(restriction != KEEP_RESTRICTION);
            self.pins.push(pin);
            self.restrictions.push(restriction);
        }
        if self.pins.len() < document.slots.len() {
            return false;
        }
        if self.kind == SlotEditKind::Keep && self.matched == 0 && !self.everything && self.by_target {
            self.everything = true;
            self.pins.clear();
            self.restrictions.clear();
            self.excluded = 0;
            return false;
        }
        true
    }

    /// 🏁️ The emission of a fully planned edit.
    pub fn finish(self, document: &Wfc3dSnapshot) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
        if self.kind != SlotEditKind::Keep && self.matched == 0 {
            return Err(fault("wfc3d.selection.empty", "Select at least one slot."));
        }
        let unknown = if self.by_target { 0 } else { self.wanted.len().saturating_sub(self.matched) };
        if unknown > 0 {
            return Err(unknown_slot(unknown));
        }
        if self.excluded > 0 {
            return Err(excluded_tile(self.excluded));
        }
        if self.changes == 0 {
            return Ok(Emit::default());
        }
        let mut mutations = Vec::new();
        if self.kind != SlotEditKind::Keep && self.changes <= WFC_3D_SLOT_EDIT_LEAVES {
            for ((slot, pin), restriction) in document.slots.iter().zip(&self.pins).zip(&self.restrictions) {
                let restrict = (*restriction != KEEP_RESTRICTION).then(|| restrict_slot(slot.id.clone(), self.tiles_of_restriction()));
                let pinned = match *pin {
                    KEEP_PIN => None,
                    UNPIN => Some(unpin_slot(slot.id.clone())),
                    _ => Some(pin_slot(slot.id.clone(), self.tiles[0].clone())),
                };
                mutations.extend(pinned.into_iter().chain(restrict));
            }
            return Ok(batch(mutations));
        }
        let lifted = self.tiles_of_restriction();
        let restrictions = restricting(document, self.restrictions.iter().enumerate().filter(|(_, word)| **word != KEEP_RESTRICTION).map(|(at, _)| (at, lifted.as_slice())));
        let pins = pinning(document, self.pins.iter().enumerate().filter(|(_, word)| **word != KEEP_PIN).map(|(at, word)| (at, (*word != UNPIN).then(|| document.tiles[usize::from(*word)].id.as_str()))));
        mutations.extend(restrictions.into_iter().chain(pins));
        Ok(batch(mutations))
    }

    /// 🧱️ The restriction a changed slot takes.
    fn tiles_of_restriction(&self) -> Vec<String> {
        if self.kind == SlotEditKind::Restrict {
            self.tiles.clone()
        } else {
            Vec::new()
        }
    }
}

/// 🧺️ The emission of one multi-slot command; `None` for every other command.
pub fn batch_emit(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, config: &Wfc3dConfig, scope: &Wfc3dCommandScope) -> Result<Option<Emit<Wfc3dMutation, Wfc3dConfigMutation>>, Fault> {
    let targets = |ids: &[String]| {
        let slots = scope.slots(document, ids);
        if slots.is_empty() {
            return Err(fault("wfc3d.selection.empty", "Select at least one slot."));
        }
        Ok(slots)
    };
    if let Some(mut edit) = Wfc3dSlotEdit::begin(command, document, config, scope)? {
        while !edit.step(document, usize::MAX) {}
        return edit.finish(document).map(Some);
    }
    let emit = match command {
        Wfc3dEditorCommand::CollapseSelectedSlots { ids } => {
            let slots = targets(ids)?;
            let effects = scope.run_effects()?;
            Wfc3dRunScopes::set(scope.instance, Some(Wfc3dRunScope { slots: Some(slots), revision: scope.revision.clone(), held: scope.shown.clone() }));
            Emit { effects, ..Default::default() }
        }
        Wfc3dEditorCommand::Solve => {
            let effects = scope.run_effects()?;
            Wfc3dRunScopes::set(scope.instance, Some(Wfc3dRunScope { slots: None, revision: scope.revision.clone(), held: scope.shown.clone() }));
            Emit { effects, ..Default::default() }
        }
        Wfc3dEditorCommand::SelectNeighbours { ids } => Emit { effects: vec![select_effect(&neighbourhood::within(document, &targets(ids)?, Some(1)))], ..Default::default() },
        Wfc3dEditorCommand::SelectConnected { ids } => Emit { effects: vec![select_effect(&neighbourhood::within(document, &targets(ids)?, None))], ..Default::default() },
        Wfc3dEditorCommand::ChangeView { view_mode, neighbour_depth } => {
            if !["all", "ghost", "isolate"].contains(&view_mode.as_str()) {
                return Err(fault("wfc3d.args.invalid", "The view is all, ghost or isolate."));
            }
            let neighbour_depth = neighbour_depth.map_or(config.neighbour_depth, |depth| depth.min(u64::from(u32::MAX)) as u32);
            Emit::config(vec![Wfc3dConfigMutation::ChangeView(crate::editor::wfc3d::config::ChangeView { view_mode: view_mode.clone(), neighbour_depth })])
        }
        _ => return Ok(None),
    };
    Ok(Some(emit))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
