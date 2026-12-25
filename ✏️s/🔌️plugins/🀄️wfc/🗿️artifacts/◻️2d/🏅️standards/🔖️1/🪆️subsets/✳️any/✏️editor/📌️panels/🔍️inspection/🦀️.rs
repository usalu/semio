//! 🔍️ The WFC 2D inspector: what the framework selection names, what each slot can still become and why, and every action on it.

use crate::editor::wfc2d::collapse_view::{contradiction_words, marks, Wfc2dMark, Wfc2dCollapseView, Wfc2dSlotState, Wfc2dSlotView};
use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload;
use crate::editor::wfc2d::panels::artifact::{target_of, WFC_2D_CONTROLLER_ID, WFC_2D_ENTITY_PREFIXES, WFC_2D_GRANULARITY_SLOT, WFC_2D_SLOT_DOMAIN};
use crate::editor::wfc2d::slot_facts::{authored_candidates, neighbours, shared, supported};
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dTile};
use crate::Wfc2dSnapshot;
use semio_plugin::{tree_item_desc, tree_item_with_action, ui_node_list, ActionFactory, ActionId, INTERACTION_SELECT_ACTION_ID, BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiFixedList, UiListBuilder, UiMapBuilder, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeSet;
use ui::{Buildable, HasBase, HasChildren};

pub const WFC_2D_BODY_INSPECTION: &str = "wfc.wfc2d.inspection";
const ROOT: &str = "wfc-wfc2d-inspector";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(WFC_2D_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}

//#region 🔖️Model
/// 🧭️ What the inspector is about: the first kind the selection names, slots first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wfc2dInspected {
    Nothing,
    Slots(Vec<String>),
    Edge(String),
    Tile(String),
    Rule(String),
}

/// 🧭️ Resolves the framework selection against the document; stale ids are ignored.
pub fn inspected(document: &Wfc2dSnapshot, selection: &[String]) -> Wfc2dInspected {
    let picked: BTreeSet<&str> = selection.iter().map(String::as_str).collect();
    let slots: Vec<String> = document.slots.iter().filter(|slot| picked.contains(slot.id.as_str())).map(|slot| slot.id.clone()).collect();
    if !slots.is_empty() {
        return Wfc2dInspected::Slots(slots);
    }
    let [edge, tile, rule] = WFC_2D_ENTITY_PREFIXES.map(|prefix| selection.iter().filter_map(move |id| id.strip_prefix(prefix)).collect::<Vec<_>>());
    if let Some(found) = document.edges.iter().find(|item| edge.contains(&item.id.as_str())) {
        Wfc2dInspected::Edge(found.id.clone())
    } else if let Some(found) = document.tiles.iter().find(|item| tile.contains(&item.id.as_str())) {
        Wfc2dInspected::Tile(found.id.clone())
    } else if let Some(found) = document.rules.iter().find(|item| rule.contains(&item.id.as_str())) {
        Wfc2dInspected::Rule(found.id.clone())
    } else {
        Wfc2dInspected::Nothing
    }
}

/// ✂️ The restriction that results from letting `tile` in or out of the slots' current one.
pub fn toggled_restriction(document: &Wfc2dSnapshot, ids: &[String], tile: &str) -> (bool, Vec<String>) {
    let held: Vec<BTreeSet<String>> = document
        .slots
        .iter()
        .filter(|slot| ids.contains(&slot.id))
        .map(|slot| document.tiles.iter().filter(|known| slot.allowed_tile_ids.is_empty() || slot.allowed_tile_ids.contains(&known.id)).map(|known| known.id.clone()).collect())
        .collect();
    let allowed = held.iter().all(|tiles| tiles.contains(tile));
    let mut next: BTreeSet<String> = held.into_iter().flatten().collect();
    if allowed {
        next.remove(tile);
    } else {
        next.insert(tile.to_string());
    }
    (allowed, next.into_iter().collect())
}
//#endregion 🔖️Model

//#region 🔖️Controls
fn fixed(rows: Vec<BuiltNode>) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    ui_node_list(rows.into_iter().map(Ok))
}

fn refused<E>(_: E) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "wfc wfc2d inspector admission failed")
}

fn full() -> PluginAssemblyError {
    refused("capacity")
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<ui::Label> {
    value.as_ref().try_into().map_err(refused)
}

fn text_value(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(full)
}

fn text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> {
    text_value(value).map(UiValue::Text)
}

fn list(values: &[String]) -> UiAssemblyResult<UiValue> {
    let mut builder = UiListBuilder::try_new().ok_or_else(full)?;
    for value in values {
        builder.push(text(value)?).map_err(refused)?;
    }
    Ok(UiValue::List(builder.finish()))
}

fn args(mut entries: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<UiValue> {
    entries.sort_by_key(|(key, _)| *key);
    let mut builder = UiMapBuilder::try_new().ok_or_else(full)?;
    for (key, value) in entries {
        builder.push(key.to_owned(), value).map_err(refused)?;
    }
    Ok(UiValue::Map(builder.finish()))
}

fn button(id: &str, caption: &str, action: &str, entries: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    let action = ActionFactory::new(WFC_2D_CONTROLLER_ID).action(action, Some(args(entries)?))?;
    tree_item_with_action(format!("{ROOT}.{id}"), label(caption)?, None, action)
}

fn fact(id: &str, caption: &str, value: impl Into<String>) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), label(caption)?, Some(value.into()))
}

fn group(id: &str, caption: &str, children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(label(caption)?).try_id(format!("{ROOT}.{id}")).map_err(refused)?.try_children(children).map_err(refused)?.try_build().map_err(refused)
}

fn row(id: &str, caption: &str, control: impl Into<BuiltNode>, trigger: ui::Trigger, action: &str, entries: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{ROOT}.{id}");
    let mut control = control.into();
    control.key = text_value(format!("{id}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(WFC_2D_CONTROLLER_ID).action(action, Some(args(entries)?))?;
    control.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(id).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

/// ✍️ One field: the edited value reaches the command under the name `field` carries.
fn field(id: &str, caption: &str, kind: ui::InputKind, value: impl AsRef<str>, action: &str, mut entries: Vec<(&'static str, UiValue)>, name: &str) -> UiAssemblyResult<BuiltNode> {
    entries.push(("field", text(name)?));
    let input = ui::input(kind).value(text_value(value)?);
    match kind {
        ui::InputKind::Number => row(id, caption, input, ui::Trigger::Change, action, entries),
        _ => row(id, caption, input.commit(text_value("blur")?), ui::Trigger::Commit, action, entries),
    }
}
//#endregion 🔖️Controls

//#region 🔖️Words
fn word(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::De => de,
        _ => en,
    }
}

/// 🚦️ A state in words, led by its sign so it never reads by colour alone.
pub fn state_text(locale: Locale, slot: &Wfc2dSlotView) -> String {
    let words = match slot.state {
        Wfc2dSlotState::Open => word(locale, "○ Open", "○ Offen"),
        Wfc2dSlotState::Restricted => word(locale, "⊂ Restricted", "⊂ Eingeschränkt"),
        Wfc2dSlotState::Pinned => word(locale, "📌 Pinned", "📌 Angeheftet"),
        Wfc2dSlotState::Collapsed => word(locale, "✓ Collapsed", "✓ Kollabiert"),
        Wfc2dSlotState::Contradiction => return format!("{} {}", if slot.count == 0 { "∅" } else { "↶" }, contradiction_words(locale, slot.count)),
    };
    words.to_string()
}

/// 🌊️ What the last search step did, in words: each sign with its meaning and, among several slots, the slots it marks.
pub fn last_step(locale: Locale, states: &[&Wfc2dSlotView]) -> String {
    let mut meanings: Vec<(String, Vec<&str>)> = Vec::new();
    let marked: [fn(Locale, &Wfc2dSlotView) -> Option<String>; 4] = [
        |locale, slot| (slot.state == Wfc2dSlotState::Contradiction).then(|| format!("⚠ {}", contradiction_words(locale, slot.count))),
        |locale, slot| slot.active.then(|| word(locale, "▶ being decided", "▶ wird entschieden").to_string()),
        |locale, slot| slot.wave.then(|| word(locale, "≈ narrowed just now", "≈ gerade eingegrenzt").to_string()),
        |locale, slot| slot.undone.then(|| word(locale, "↶ taken back", "↶ zurückgenommen").to_string()),
    ];
    for mark in marked {
        for slot in states {
            let Some(meaning) = mark(locale, slot) else { continue };
            match meanings.iter_mut().find(|(known, _)| *known == meaning) {
                Some((_, ids)) => ids.push(slot.id.as_str()),
                None => meanings.push((meaning, vec![slot.id.as_str()])),
            }
        }
    }
    let lines = meanings.into_iter().map(|(meaning, ids)| if states.len() == 1 { meaning } else { format!("{meaning}: {}", ids.join(", ")) });
    lines.collect::<Vec<_>>().join(" · ")
}

/// 🧮️ What the listed candidates of a slot are computed from: the running search propagates over the graph, everything else reads the slot alone.
pub fn basis(locale: Locale, run: Option<&Wfc2dFillTickPayload>, state: &Wfc2dSlotView) -> &'static str {
    match state.state {
        Wfc2dSlotState::Pinned => word(locale, "The pin", "Die Anheftung"),
        Wfc2dSlotState::Collapsed => word(locale, "Decided by the solve", "Von der Lösung kollabiert"),
        _ if run.is_some_and(|run| !run.done || run.open.contains_key(&state.id)) => word(locale, "Search: after propagation over the graph", "Suche: nach Ausbreitung über den Graphen"),
        _ => word(locale, "This slot alone: neighbours not propagated", "Nur dieser Slot: Nachbarn nicht ausgebreitet"),
    }
}

/// 🧺️ The tiles known to remain for a slot and whether that list is complete: a view lists only the first few, which the slot's own pin and restriction make whole again unless a run has propagated further.
fn remaining(document: &Wfc2dSnapshot, run: Option<&Wfc2dFillTickPayload>, state: &Wfc2dSlotView) -> (Vec<String>, bool) {
    if state.candidates.len() >= state.count as usize {
        return (state.candidates.clone(), true);
    }
    match (run, document.slots.iter().find(|slot| slot.id == state.id)) {
        (None, Some(slot)) => (authored_candidates(document, slot), true),
        _ => (state.candidates.clone(), false),
    }
}

fn tile_name<'a>(document: &'a Wfc2dSnapshot, id: &'a str) -> &'a str {
    document.tiles.iter().find(|tile| tile.id == id).and_then(|tile| tile.label.as_deref()).unwrap_or(id)
}

fn names(document: &Wfc2dSnapshot, ids: &[String]) -> String {
    ids.iter().map(|id| tile_name(document, id)).collect::<Vec<_>>().join(", ")
}

fn entropy(document: &Wfc2dSnapshot, candidates: &[String]) -> f64 {
    let weights: Vec<f64> = candidates.iter().filter_map(|id| document.tiles.iter().find(|tile| tile.id == *id)).map(|tile| tile.weight).filter(|weight| *weight > 0.0).collect();
    let total: f64 = weights.iter().sum();
    weights.iter().map(|weight| -(weight / total) * (weight / total).log2()).sum::<f64>() + 0.0
}
//#endregion 🔖️Words

//#region 🔖️Slots
/// 👆️ The framework selection verb that makes `slot_id` the selection of every window, the tree and this panel.
fn pick_slot(slot_id: &str) -> UiAssemblyResult<(ActionId, Option<UiValue>)> {
    let targets = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(vec![semio_framework_pack_json::object([
        ("granularity".into(), semio_framework_pack_json::Value::String(WFC_2D_GRANULARITY_SLOT.into())),
        ("id".into(), semio_framework_pack_json::Value::String(target_of(slot_id))),
    ])]));
    let entries = vec![("domainId", text(WFC_2D_SLOT_DOMAIN)?), ("targets", text(targets)?), ("merge", text("replace")?), ("method", text("pick")?)];
    ActionFactory::new(WFC_2D_CONTROLLER_ID).action(INTERACTION_SELECT_ACTION_ID, Some(args(entries)?))
}

fn slot_actions(locale: Locale, ids: &[String], shown: bool) -> UiAssemblyResult<Vec<BuiltNode>> {
    [
        ("release", word(locale, "Release", "Freigeben"), "release-slots"),
        ("keep", word(locale, "Keep shown result", "Angezeigtes übernehmen"), "keep-preview"),
        ("collapse", word(locale, "Collapse selected", "Ausgewählte kollabieren"), "collapse-selected-slots"),
        ("neighbours", word(locale, "Select neighbours", "Nachbarn auswählen"), "select-neighbours"),
        ("connected", word(locale, "Select connected", "Verbundene auswählen"), "select-connected"),
    ]
    .into_iter()
    .filter(|(id, _, _)| shown || *id != "keep")
    .map(|(id, caption, action)| button(&format!("actions.{id}"), caption, action, vec![("ids", list(ids)?)]))
    .collect()
}

/// 🀄️ One tile as a choice for the selected slots: its weight and look, pin it, let it in or out.
fn choice(document: &Wfc2dSnapshot, locale: Locale, ids: &[String], tile: &Wfc2dTile, possible: Option<bool>) -> UiAssemblyResult<BuiltNode> {
    let (allowed, next) = toggled_restriction(document, ids, &tile.id);
    let barring = document.slots.iter().filter(|slot| ids.contains(&slot.id) && slot.excludes(&tile.id)).count();
    let (sign, meaning) = match (barring, possible) {
        (0, Some(true)) => ("●", word(locale, "still possible", "noch möglich")),
        (0, Some(false)) => ("○", word(locale, "ruled out", "ausgeschieden")),
        (0, None) => ("◌", word(locale, "not listed", "nicht gelistet")),
        _ => ("✕", word(locale, "excluded", "ausgeschlossen")),
    };
    let mut children = vec![
        fact(&format!("tile.{}.standing", tile.id), word(locale, "Standing", "Stand"), format!("{sign} {meaning}"))?,
        fact(&format!("tile.{}.weight", tile.id), word(locale, "Weight", "Gewicht"), format!("{} · {}", tile.weight, crate::editor::wfc2d::panels::artifact::media_text(locale, &tile.media)))?,
    ];
    if barring == 0 {
        children.push(button(&format!("tile.{}.pin", tile.id), word(locale, "Pin to this tile", "An diese Kachel anheften"), "pin-slots", vec![("ids", list(ids)?), ("tileId", text(&tile.id)?)])?);
    } else {
        children.push(fact(&format!("tile.{}.unavailable", tile.id), word(locale, "Unavailable", "Nicht verfügbar"), format!("{} {barring}", word(locale, "Excluded by restriction on slots:", "Durch Einschränkung ausgeschlossen auf Slots:")))?);
    }
    if !next.is_empty() {
        let caption = if allowed { word(locale, "Exclude", "Ausschließen") } else { word(locale, "Allow", "Zulassen") };
        children.push(button(&format!("tile.{}.toggle", tile.id), caption, "restrict-slots", vec![("ids", list(ids)?), ("tileIds", list(&next)?)])?);
    }
    group(&format!("tile.{}", tile.id), &format!("{sign} {}", tile_name(document, &tile.id)), children)
}

fn slot_fields(locale: Locale, slot: &Wfc2dSlot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let base = |other: &'static str, value: f64| -> UiAssemblyResult<Vec<(&'static str, UiValue)>> { Ok(vec![("id", text(&slot.id)?), (other, UiValue::Number(value.into()))]) };
    Ok(vec![
        field("slot.x", word(locale, "X", "X"), ui::InputKind::Number, slot.x.to_string(), "move-slot", base("y", slot.y)?, "x")?,
        field("slot.y", word(locale, "Y", "Y"), ui::InputKind::Number, slot.y.to_string(), "move-slot", base("x", slot.x)?, "y")?,
        field("slot.width", word(locale, "Width", "Breite"), ui::InputKind::Number, slot.width.to_string(), "resize-slot", base("height", slot.height)?, "width")?,
        field("slot.height", word(locale, "Height", "Höhe"), ui::InputKind::Number, slot.height.to_string(), "resize-slot", base("width", slot.width)?, "height")?,
    ])
}

fn identity(document: &Wfc2dSnapshot, locale: Locale, run: Option<&Wfc2dFillTickPayload>, state: &Wfc2dSlotView) -> UiAssemblyResult<Vec<BuiltNode>> {
    let signs = marks(state);
    let mut rows = vec![fact("state", word(locale, "State", "Zustand"), format!("{}{}{}", state_text(locale, state), if signs.is_empty() { "" } else { " · " }, signs))?];
    if let Some(tile) = &state.tile {
        rows.push(fact("tile", word(locale, "Tile", "Kachel"), tile_name(document, tile))?);
    }
    let step = last_step(locale, &[state]);
    if !step.is_empty() {
        rows.push(fact("step", word(locale, "Last step", "Letzter Schritt"), step)?);
    }
    rows.push(fact("count", word(locale, "Candidates", "Kandidaten"), state.count.to_string())?);
    rows.push(fact("basis", word(locale, "Candidates from", "Kandidaten aus"), basis(locale, run, state))?);
    let (tiles, whole) = remaining(document, run, state);
    rows.push(fact("entropy", word(locale, "Entropy (bit)", "Entropie (Bit)"), if whole { format!("{:.3}", entropy(document, &tiles)) } else { "–".to_string() })?);
    Ok(rows)
}

fn slots_panel(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView, run: Option<&Wfc2dFillTickPayload>, locale: Locale, windows: &TreeWindows<'_>, ids: &[String]) -> UiAssemblyResult<PanelTreeBuilder> {
    let states: Vec<&Wfc2dSlotView> = ids.iter().filter_map(|id| view.slot(id)).collect();
    let mut panel = PanelTreeBuilder::new(ROOT)?;
    let known: Vec<(Vec<String>, bool)> = states.iter().map(|state| remaining(document, run, state)).collect();
    let possible: BTreeSet<&str> = known.iter().flat_map(|(tiles, _)| tiles.iter().map(String::as_str)).collect();
    let whole = known.iter().all(|(_, whole)| *whole);
    if let [state] = states[..] {
        panel = panel.section(format!("{ROOT}.slot"), Some(label(format!("{} {}", word(locale, "Slot", "Slot"), state.id))?), true, fixed(identity(document, locale, run, state)?)?)?;
    } else {
        let mixed = word(locale, "differs", "verschieden");
        let mut rows = vec![
            fact("state", word(locale, "State", "Zustand"), shared(states.iter().map(|state| state_text(locale, state))).unwrap_or_else(|| mixed.to_string()))?,
            fact("tile", word(locale, "Tile", "Kachel"), shared(states.iter().map(|state| state.tile.as_deref())).map_or(mixed.to_string(), |tile| tile.map_or_else(|| "–".to_string(), |tile| tile_name(document, tile).to_string())))?,
            fact("count", word(locale, "Candidates", "Kandidaten"), shared(states.iter().map(|state| state.count)).map_or(mixed.to_string(), |count| count.to_string()))?,
            fact("basis", word(locale, "Candidates from", "Kandidaten aus"), shared(states.iter().map(|state| basis(locale, run, state))).unwrap_or(mixed))?,
        ];
        let step = last_step(locale, &states);
        if !step.is_empty() {
            rows.push(fact("step", word(locale, "Last step", "Letzter Schritt"), step)?);
        }
        panel = panel.section(format!("{ROOT}.slots"), Some(label(format!("{} {}", states.len(), word(locale, "slots", "Slots")))?), true, fixed(rows)?)?;
    }
    panel = panel.section(format!("{ROOT}.actions"), Some(label(word(locale, "Actions", "Aktionen"))?), true, fixed(slot_actions(locale, ids, states.iter().any(|state| state.state == Wfc2dSlotState::Collapsed))?)?)?;
    panel = panel.window_section(windows, &format!("{ROOT}.tiles"), Some(label(word(locale, "Tiles", "Kacheln"))?), true, &document.tiles, |tile| choice(document, locale, ids, tile, if possible.contains(tile.id.as_str()) { Some(true) } else { whole.then_some(false) }))?;
    if let [state] = states[..] {
        let slot = document.slots.iter().find(|slot| slot.id == state.id).ok_or_else(full)?;
        let mine = if state.candidates.is_empty() { authored_candidates(document, slot) } else { remaining(document, run, state).0 };
        let around = neighbours(document, &state.id);
        panel = panel.window_section(windows, &format!("{ROOT}.neighbours"), Some(label(word(locale, "Neighbours by relation", "Nachbarn nach Relation"))?), true, &around, |near| {
            let theirs = view.slot(&near.slot_id).map(|other| remaining(document, run, other).0).unwrap_or_default();
            let kept = supported(document, &near.relation, &mine, &theirs);
            let summary = format!("{} {}/{}{}{}", word(locale, "supports", "stützt"), kept.len(), theirs.len(), if kept.is_empty() { "" } else { ": " }, names(document, &kept));
            tree_item_with_action(format!("{ROOT}.neighbour.{}", near.edge_id), label(format!("{} → {}", near.relation, near.slot_id))?, Some(summary), pick_slot(&near.slot_id)?)
        })?;
        panel = panel.section(format!("{ROOT}.geometry"), Some(label(word(locale, "Geometry", "Geometrie"))?), false, fixed(slot_fields(locale, slot)?)?)?;
    }
    Ok(panel)
}
//#endregion 🔖️Slots

//#region 🔖️Entities
fn rule_line(document: &Wfc2dSnapshot, locale: Locale, rule: &Wfc2dRule) -> UiAssemblyResult<BuiltNode> {
    let verdict = if rule.allowed { word(locale, "✓ allowed", "✓ erlaubt") } else { word(locale, "✕ forbidden", "✕ verboten") };
    tree_item_desc(format!("{ROOT}.rule.{}", rule.id), label(format!("{} – {}", tile_name(document, &rule.tile_a_id), tile_name(document, &rule.tile_b_id)))?, Some(verdict.to_string()))
}

fn edge_panel(document: &Wfc2dSnapshot, locale: Locale, windows: &TreeWindows<'_>, edge: &Wfc2dSlotEdge) -> UiAssemblyResult<PanelTreeBuilder> {
    let rows = vec![
        fact("edge.ends", word(locale, "Connects", "Verbindet"), format!("{} → {}", edge.from_slot_id, edge.to_slot_id))?,
        field("edge.relation", word(locale, "Relation", "Relation"), ui::InputKind::Text, &edge.relation, "change-edge-relation", vec![("id", text(&edge.id)?)], "relation")?,
        button("edge.disconnect", word(locale, "Disconnect", "Trennen"), "disconnect-slots", vec![("id", text(&edge.id)?)])?,
    ];
    let applying: Vec<&Wfc2dRule> = document.rules.iter().filter(|rule| rule.relation.as_ref().is_none_or(|relation| *relation == edge.relation)).collect();
    PanelTreeBuilder::new(ROOT)?
        .section(format!("{ROOT}.edge"), Some(label(format!("{} {}", word(locale, "Edge", "Kante"), edge.id))?), true, fixed(rows)?)?
        .window_section(windows, &format!("{ROOT}.edge.rules"), Some(label(word(locale, "Rules that apply", "Geltende Regeln"))?), true, &applying, |rule| rule_line(document, locale, rule))
}

fn tile_panel(locale: Locale, tile: &Wfc2dTile) -> UiAssemblyResult<PanelTreeBuilder> {
    let rows = vec![
        field("tile.label", word(locale, "Label", "Bezeichnung"), ui::InputKind::Text, tile.label.as_deref().unwrap_or(""), "change-tile-label", vec![("tileId", text(&tile.id)?)], "label")?,
        field("tile.weight", word(locale, "Weight", "Gewicht"), ui::InputKind::Number, tile.weight.to_string(), "change-tile-weight", vec![("tileId", text(&tile.id)?)], "weight")?,
        fact("tile.look", word(locale, "Look", "Aussehen"), crate::editor::wfc2d::panels::artifact::media_text(locale, &tile.media))?,
        button("tile.delete", word(locale, "Delete tile", "Kachel löschen"), "delete-tile", vec![("id", text(&tile.id)?)])?,
    ];
    PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.tile-fields"), Some(label(format!("{} {}", word(locale, "Tile", "Kachel"), tile.id))?), true, fixed(rows)?)
}

fn rule_panel(document: &Wfc2dSnapshot, locale: Locale, rule: &Wfc2dRule) -> UiAssemblyResult<PanelTreeBuilder> {
    let relation = rule.relation.clone().unwrap_or_default();
    let keep = |changed: &str| -> UiAssemblyResult<Vec<(&'static str, UiValue)>> {
        let mut entries = vec![("id", text(&rule.id)?), ("field", text(changed)?)];
        for (key, value) in [("tileAId", text(&rule.tile_a_id)?), ("tileBId", text(&rule.tile_b_id)?), ("relation", text(&relation)?), ("allowed", UiValue::Bool(rule.allowed))] {
            if key != changed {
                entries.push((key, value));
            }
        }
        Ok(entries)
    };
    let tile_select = |id: &str, caption: &str, value: &str, name: &str| -> UiAssemblyResult<BuiltNode> {
        let mut select = ui::select(text_value(value)?);
        for tile in &document.tiles {
            select = select.try_item(text_value(&tile.id)?, label(tile_name(document, &tile.id))?).map_err(refused)?;
        }
        row(id, caption, select, ui::Trigger::Change, "change-rule", keep(name)?)
    };
    let allowed = word(locale, "Allowed", "Erlaubt");
    let rows = vec![
        tile_select("rule.a", word(locale, "Tile A", "Kachel A"), &rule.tile_a_id, "tileAId")?,
        tile_select("rule.b", word(locale, "Tile B", "Kachel B"), &rule.tile_b_id, "tileBId")?,
        row("rule.relation", word(locale, "Relation (blank: every)", "Relation (leer: jede)"), ui::input(ui::InputKind::Text).value(text_value(&relation)?).commit(text_value("blur")?), ui::Trigger::Commit, "change-rule", keep("relation")?)?,
        row("rule.allowed", allowed, ui::toggle(rule.allowed).text(label(allowed)?), ui::Trigger::Change, "change-rule", keep("allowed")?)?,
        button("rule.delete", word(locale, "Delete rule", "Regel löschen"), "delete-rule", vec![("id", text(&rule.id)?)])?,
    ];
    PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.rule-fields"), Some(label(format!("{} {}", word(locale, "Rule", "Regel"), rule.id))?), true, fixed(rows)?)
}

/// 🗝️ What a sign of the graph means, in the words the inspector and the graph use.
fn meaning(locale: Locale, mark: Wfc2dMark) -> String {
    match mark {
        Wfc2dMark::Open => word(locale, "Open: the number counts the candidates", "Offen: die Zahl nennt die Kandidaten").to_string(),
        Wfc2dMark::Restricted => word(locale, "Restricted to some tiles", "Auf einige Kacheln eingeschränkt").to_string(),
        Wfc2dMark::Pinned => word(locale, "Pinned", "Angeheftet").to_string(),
        Wfc2dMark::Collapsed => word(locale, "Collapsed by the search, a preview until kept", "Von der Suche kollabiert, bis zur Übernahme eine Vorschau").to_string(),
        Wfc2dMark::Contradiction => contradiction_words(locale, 0),
        Wfc2dMark::TakenBack => word(locale, "Contradicted, taken back: the number says how many are possible again", "Widerspruch, zurückgenommen: die Zahl nennt, wie viele wieder möglich sind").to_string(),
        Wfc2dMark::Active => word(locale, "Being decided", "Wird entschieden").to_string(),
        Wfc2dMark::Wave => word(locale, "Narrowed just now", "Gerade eingegrenzt").to_string(),
        Wfc2dMark::Undone => word(locale, "Taken back", "Zurückgenommen").to_string(),
        Wfc2dMark::WaveEdge => word(locale, "Highlighted edge: the narrowing passed along it just now", "Hervorgehobene Kante: die Eingrenzung lief gerade darüber").to_string(),
    }
}

/// 🧾️ Without a selection: the problem and how far the run or the last solve got.
fn summary_panel(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView, run: Option<&Wfc2dFillTickPayload>, unsolvable: bool, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let pinned = document.slots.iter().filter(|slot| slot.pinned_tile_id.is_some()).count();
    let restricted = document.slots.iter().filter(|slot| !slot.allowed_tile_ids.is_empty()).count();
    let decided = view.slots.iter().filter(|slot| slot.tile.is_some()).count();
    let status = match run {
        _ if view.slots.iter().any(|slot| slot.state == Wfc2dSlotState::Contradiction && slot.count == 0) || unsolvable || run.is_some_and(|run| run.contradiction) => word(locale, "∅ Contradiction", "∅ Widerspruch"),
        Some(run) if !run.done => word(locale, "▶ Collapsing", "▶ Kollabieren"),
        _ if decided == document.slots.len() && decided > 0 => word(locale, "✓ Solved", "✓ Gelöst"),
        _ => word(locale, "○ Not solved", "○ Nicht gelöst"),
    };
    let problem = vec![
        fact("slots", word(locale, "Slots", "Slots"), document.slots.len().to_string())?,
        fact("edges", word(locale, "Edges", "Kanten"), document.edges.len().to_string())?,
        fact("tiles", word(locale, "Tiles", "Kacheln"), document.tiles.len().to_string())?,
        fact("rules", word(locale, "Rules", "Regeln"), document.rules.len().to_string())?,
        fact("pinned", word(locale, "Pinned", "Angeheftet"), pinned.to_string())?,
        fact("restricted", word(locale, "Restricted", "Eingeschränkt"), restricted.to_string())?,
        field("seed", word(locale, "Seed", "Startwert"), ui::InputKind::Number, document.seed.to_string(), "change-seed", Vec::new(), "seed")?,
    ];
    let mut result = vec![
        fact("status", word(locale, "Status", "Status"), status)?,
        fact("decided", word(locale, "Decided", "Festgelegt"), format!("{decided}/{}", document.slots.len()))?,
        button("solve", word(locale, "Solve", "Lösen"), "solve", Vec::new())?,
    ];
    if view.slots.iter().any(|slot| slot.state == Wfc2dSlotState::Collapsed) {
        result.push(button("keep-all", word(locale, "Keep shown result", "Angezeigtes übernehmen"), "keep-preview", Vec::new())?);
    }
    PanelTreeBuilder::new(ROOT)?
        .section(format!("{ROOT}.problem"), Some(label(word(locale, "Problem", "Problem"))?), true, fixed(problem)?)?
        .section(format!("{ROOT}.run"), Some(label(word(locale, "Run", "Lauf"))?), true, fixed(result)?)?
        .section(format!("{ROOT}.legend"), Some(label(word(locale, "Reading the graph", "Den Graphen lesen"))?), false, fixed(Wfc2dMark::ALL.iter().map(|mark| fact(&format!("legend.{}", mark.key()), mark.sign(), meaning(locale, *mark))).collect::<UiAssemblyResult<Vec<_>>>()?)?)
}
//#endregion 🔖️Entities

//#region 🔖️Render
/// 🛠️ Every row dispatches an existing typed command; the selection stays the framework's.
pub fn render(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView, run: Option<&Wfc2dFillTickPayload>, unsolvable: bool, selection: &[String], view_model: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let locale = view_model.locale;
    let windows = TreeWindows::for_body(view_model, WFC_2D_BODY_INSPECTION);
    let panel = match inspected(document, selection) {
        Wfc2dInspected::Slots(ids) => slots_panel(document, view, run, locale, &windows, &ids)?,
        Wfc2dInspected::Edge(id) => edge_panel(document, locale, &windows, document.edges.iter().find(|edge| edge.id == id).ok_or_else(full)?)?,
        Wfc2dInspected::Tile(id) => tile_panel(locale, document.tiles.iter().find(|tile| tile.id == id).ok_or_else(full)?)?,
        Wfc2dInspected::Rule(id) => rule_panel(document, locale, document.rules.iter().find(|rule| rule.id == id).ok_or_else(full)?)?,
        Wfc2dInspected::Nothing => summary_panel(document, view, run, unsolvable, locale)?,
    };
    panel.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
