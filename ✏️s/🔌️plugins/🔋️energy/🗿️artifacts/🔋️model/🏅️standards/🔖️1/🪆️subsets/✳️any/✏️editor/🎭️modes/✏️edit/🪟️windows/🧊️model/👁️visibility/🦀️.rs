//! 👁️ Local visibility of one 3d model window: which zones are hidden, how the three verbs change that set, and the
//! model view that leaves hidden zones out of the scene, of picking and of the gestures. Nothing of it touches the document.

use crate::editor_commands::refusal;
use crate::scene::{energy_model_scene_parts, EnergySceneDoor, EnergySceneModel, EnergySceneShading, EnergySceneStyle, EnergySceneSurface, EnergySceneWindow, EnergySceneZone};
use crate::config::{self, EnergyModelWindowConfig, EnergyModelWindowConfigMutation, SetHiddenZones};
use semio_plugin::{ActionDefinition, ActionKind, InteractiveJobClassification};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeSet;

/// 🙈️ Hides the zones of the selection.
pub const HIDE_ZONES_ACTION_ID: &str = "hide-zones";
/// 🔦️ Hides every zone outside the selection.
pub const ISOLATE_ZONES_ACTION_ID: &str = "isolate-zones";
/// 🌍️ Shows every zone again.
pub const SHOW_ALL_ZONES_ACTION_ID: &str = "show-all-zones";
/// ⌨️ The keys of the three verbs.
pub const KEYBINDINGS: &[(&str, &str)] = &[("h", HIDE_ZONES_ACTION_ID), ("i", ISOLATE_ZONES_ACTION_ID), ("shift+h", SHOW_ALL_ZONES_ACTION_ID)];
/// 🧱️ The most zones one window keeps hidden.
pub const MAXIMUM_HIDDEN_ZONES: usize = 512;

/// 🎬️ One visibility verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Hide,
    Isolate,
    ShowAll,
}

impl Verb {
    pub const ALL: [Self; 3] = [Self::Hide, Self::Isolate, Self::ShowAll];
    /// 🆔️ The action id.
    pub fn action_id(self) -> &'static str {
        match self {
            Self::Hide => HIDE_ZONES_ACTION_ID,
            Self::Isolate => ISOLATE_ZONES_ACTION_ID,
            Self::ShowAll => SHOW_ALL_ZONES_ACTION_ID,
        }
    }
    /// 🔎️ The verb of an action id.
    pub fn of(action_id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|verb| verb.action_id() == action_id)
    }
    fn label(self) -> LocalizedLabel {
        match self {
            Self::Hide => LocalizedLabel::native("Hide selected zones", "Ausgewählte Zonen ausblenden"),
            Self::Isolate => LocalizedLabel::native("Isolate selected zones", "Ausgewählte Zonen isolieren"),
            Self::ShowAll => LocalizedLabel::native("Show all zones", "Alle Zonen einblenden"),
        }
    }
}

/// 🚫️ Why a verb was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoZoneSelected,
    TooManyZones,
}

impl Refusal {
    /// 🏷️ The fault code.
    pub fn code(self) -> &'static str {
        match self {
            Self::NoZoneSelected => "energy.model.3d.visibility.no-zone",
            Self::TooManyZones => "energy.model.3d.visibility.too-many-zones",
        }
    }
    /// 💬️ The message in one language.
    pub fn message(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::NoZoneSelected => ("Select a zone first.", "Zuerst eine Zone auswählen."),
            Self::TooManyZones => ("At most 512 zones can be hidden.", "Höchstens 512 Zonen können ausgeblendet werden."),
        };
        match locale {
            Locale::En => en,
            Locale::De => de,
        }
    }
}

/// 🪟️ The action definitions of the 3d model window.
pub fn action_definitions() -> Vec<ActionDefinition> {
    Verb::ALL
        .into_iter()
        .map(|verb| {
            let mut action = ActionDefinition::bounded_catalog(verb.action_id(), verb.label(), ActionKind::View);
            action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
            action
        })
        .collect()
}

/// 🎯️ The zones a selection stands for: selected zones, and the zones of selected surfaces and windows.
pub fn selected_zones(model: &impl EnergySceneModel, selection: &[u32]) -> Vec<u32> {
    let selected: BTreeSet<u32> = selection.iter().copied().collect();
    let hosts: BTreeSet<u32> = model.fenestrations().filter(|window| selected.contains(&window.id.0)).map(|window| window.surface_id.0).collect();
    let mut zones: BTreeSet<u32> = model.zones().map(|zone| zone.id.0).filter(|id| selected.contains(id)).collect();
    zones.extend(model.surfaces().filter(|surface| selected.contains(&surface.id.0) || hosts.contains(&surface.id.0)).map(|surface| surface.zone_id.0));
    zones.into_iter().collect()
}

/// 🚪️ Resolves typed door targets without confusing equal numeric IDs in other families.
pub fn selected_zones_for_targets(model: &impl EnergySceneModel, selection: &[String]) -> Vec<u32> {
    let numeric: Vec<u32> = selection.iter().filter_map(|id| id.parse().ok()).collect();
    let mut zones: BTreeSet<u32> = selected_zones(model, &numeric).into_iter().collect();
    let doors: BTreeSet<u32> = selection.iter().filter_map(|id| crate::editor_interaction::energy_door_target_entity(id).map(|id| id.0)).collect();
    let hosts: BTreeSet<u32> = model.doors().filter(|door| doors.contains(&door.id.0)).map(|door| door.surface_id.0).collect();
    zones.extend(model.surfaces().filter(|surface| hosts.contains(&surface.id.0)).map(|surface| surface.zone_id.0));
    zones.into_iter().collect()
}

/// 🧮️ The hidden set after `verb`, ascending and limited to the zones that exist.
pub fn hidden_after(verb: Verb, zones: &[u32], selected: &[u32], hidden: &[u32]) -> Result<Vec<u32>, Refusal> {
    if verb != Verb::ShowAll && selected.is_empty() {
        return Err(Refusal::NoZoneSelected);
    }
    let existing: BTreeSet<u32> = zones.iter().copied().collect();
    let selected: BTreeSet<u32> = selected.iter().copied().collect();
    let next: Vec<u32> = match verb {
        Verb::Hide => existing.into_iter().filter(|id| selected.contains(id) || hidden.contains(id)).collect(),
        Verb::Isolate => existing.into_iter().filter(|id| !selected.contains(id)).collect(),
        Verb::ShowAll => Vec::new(),
    };
    if next.len() > MAXIMUM_HIDDEN_ZONES {
        return Err(Refusal::TooManyZones);
    }
    Ok(next)
}

/// 🫥️ A model without its hidden zones, their surfaces and their windows.
pub struct Visible<'a, M> {
    model: &'a M,
    concealed: BTreeSet<u32>,
    concealed_doors: BTreeSet<u32>,
    zones: usize,
}

impl<'a, M: EnergySceneModel> Visible<'a, M> {
    /// 🏗️ The view of `model` with `hidden` zones left out; ids of deleted zones are ignored.
    pub fn new(model: &'a M, hidden: &[u32]) -> Self {
        let mut concealed: BTreeSet<u32> = BTreeSet::new();
        let mut concealed_doors = BTreeSet::new();
        let mut zones = 0;
        if !hidden.is_empty() {
            let hidden: BTreeSet<u32> = hidden.iter().copied().collect();
            concealed.extend(model.zones().map(|zone| zone.id.0).filter(|id| hidden.contains(id)));
            zones = concealed.len();
            let surfaces: BTreeSet<u32> = model.surfaces().filter(|surface| hidden.contains(&surface.zone_id.0)).map(|surface| surface.id.0).collect();
            concealed.extend(model.fenestrations().filter(|window| surfaces.contains(&window.surface_id.0)).map(|window| window.id.0));
            concealed_doors.extend(model.doors().filter(|door| surfaces.contains(&door.surface_id.0)).map(|door| door.id.0));
            concealed.extend(surfaces);
        }
        Self { model, concealed, concealed_doors, zones }
    }
    /// 🖱️ The part of a selection that can still be grabbed.
    pub fn selection(&self, selection: &[u32]) -> Vec<u32> {
        selection.iter().copied().filter(|id| !self.concealed.contains(id)).collect()
    }
    /// 🧊️ Replaces the geometry of a scene built from the whole model, so its camera and fit stay those of the whole model.
    pub fn restrict(&self, scene: &mut semio_plugin::World3dScene, style: &EnergySceneStyle<'_>) {
        if !self.concealed.is_empty() {
            (scene.meshes_json, scene.instances_json) = energy_model_scene_parts(self, style);
        }
    }
    /// 📣️ The line that says something is hidden.
    pub fn notice(&self, locale: Locale) -> Option<String> {
        let count = self.zones;
        (count > 0).then(|| match (locale, count) {
            (Locale::En, 1) => "1 zone hidden (Shift+H shows all)".to_string(),
            (Locale::En, _) => format!("{count} zones hidden (Shift+H shows all)"),
            (Locale::De, 1) => "1 Zone ausgeblendet (Umschalt+H zeigt alle)".to_string(),
            (Locale::De, _) => format!("{count} Zonen ausgeblendet (Umschalt+H zeigt alle)"),
        })
    }
    /// 🏷️ The legend line of the window: the result caption, the notice, or both.
    pub fn caption(&self, results: Option<&str>, locale: Locale) -> Option<String> {
        match (results, self.notice(locale)) {
            (Some(results), Some(notice)) => Some(format!("{results} · {notice}")),
            (results, notice) => results.map(str::to_string).or(notice),
        }
    }
}

impl<M: EnergySceneModel> EnergySceneModel for Visible<'_, M> {
    fn name(&self) -> &str {
        self.model.name()
    }
    fn surfaces(&self) -> impl Iterator<Item = EnergySceneSurface<'_>> {
        self.model.surfaces().filter(|row| !self.concealed.contains(&row.id.0))
    }
    fn fenestrations(&self) -> impl Iterator<Item = EnergySceneWindow<'_>> {
        self.model.fenestrations().filter(|row| !self.concealed.contains(&row.id.0))
    }
    fn doors(&self) -> impl Iterator<Item = EnergySceneDoor<'_>> {
        self.model.doors().filter(|row| !self.concealed_doors.contains(&row.id.0))
    }
    fn shading_surfaces(&self) -> impl Iterator<Item = EnergySceneShading<'_>> {
        self.model.shading_surfaces()
    }
    fn zones(&self) -> impl Iterator<Item = EnergySceneZone<'_>> {
        self.model.zones().filter(|row| !self.concealed.contains(&row.id.0))
    }
}

/// 📬️ The window-config publication of `verb`, `None` when the hidden set stays as it is.
pub fn publication(verb: Verb, model: &impl EnergySceneModel, selection: &[String], view: Option<&semio_plugin::ViewModel>, stored: Option<&EnergyModelWindowConfig>) -> Result<Option<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let view = view.ok_or_else(|| refusal("energy.model.3d.window-required", "hiding zones requires a 3d model window", "das Ausblenden von Zonen braucht ein 3D-Modellfenster"))?;
    let zones: Vec<u32> = model.zones().map(|zone| zone.id.0).collect();
    let hidden = stored.map_or(&[][..], |window| window.hidden_zones.as_slice());
    let next = hidden_after(verb, &zones, &selected_zones_for_targets(model, selection), hidden).map_err(|refused| refusal(refused.code(), refused.message(Locale::En), refused.message(Locale::De)))?;
    if next == hidden {
        return Ok(None);
    }
    config::addressed(view, EnergyModelWindowConfigMutation::SetHiddenZones(SetHiddenZones { hidden_zones: next })).map(Some)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
