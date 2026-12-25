//! 🔍️ The 3d inspector on the framework's Details tab: what the shared selection holds, one slot, several slots, an
//! edge, a tile or a rule, and with nothing selected the problem and its solve. Every state is written out in words and
//! every editable value is a field that dispatches the ordinary document command.

use crate::editor::wfc3d::modes::edit::tools::fill::problem::consistent_candidates;
use crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload;
use crate::editor::wfc3d::modes::edit::windows::preview::scene::{edge_target, slot_target, PreviewMarks};
use crate::editor::wfc3d::transient::Wfc3dTransient;
use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, TileMedia3d};
use crate::Wfc3dSnapshot;
use semio_plugin::{Buildable, BuiltNode, HasChildren, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_contract::{HasBase, InputKind, Label, ToggleAppearance, Trigger};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::{BTreeMap, BTreeSet};

pub const WFC_3D_BODY_INSPECTION: &str = "wfc.wfc3d.inspection";
const ROOT: &str = "wfc-wfc3d-inspector";
const CONTROLLER: &str = super::artifact::WFC_3D_CONTROLLER_ID;
/// ✂️ The most names one row lists before it counts the rest.
const LISTED: usize = 8;

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(WFC_3D_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}

//#region 🔖️Rows
#[derive(Clone)]
enum Arg {
    Text(String),
    Number(f64),
    Flag(bool),
}

type Args = Vec<(&'static str, Arg)>;

/// 🎛️ One control of a row: what it shows and the command a change of it dispatches.
enum Control {
    Button { slug: String, label: String, command: &'static str, args: Args },
    Number { value: f64, command: &'static str, args: Args },
    Text { value: String, command: &'static str, args: Args },
    Flag { on: bool, command: &'static str, args: Args },
    Choice { value: String, items: Vec<(&'static str, String)>, command: &'static str, args: Args },
    Vector { axes: Vec<(&'static str, String, f64)>, command: &'static str, args: Args },
}

/// 📇️ One inspector row before it becomes a tree item.
#[derive(Default)]
struct Row {
    key: String,
    label: String,
    value: String,
    granularity: Option<&'static str>,
    controls: Vec<Control>,
}

impl Row {
    fn new(key: impl AsRef<str>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { key: format!("{ROOT}.{}", key.as_ref()), label: label.into(), value: value.into(), ..Self::default() }
    }

    fn pick(mut self, target: String, granularity: &'static str) -> Self {
        self.key = target;
        self.granularity = Some(granularity);
        self
    }

    fn with(mut self, control: Control) -> Self {
        self.controls.push(control);
        self
    }

    fn button(self, slug: impl Into<String>, label: impl Into<String>, command: &'static str, args: Args) -> Self {
        self.with(Control::Button { slug: slug.into(), label: label.into(), command, args })
    }

    fn build(&self) -> UiAssemblyResult<BuiltNode> {
        let mut builder = semio_ui_contract::tree_item(ui_label(&self.label)?).try_id(self.key.clone()).map_err(|_| capacity())?;
        if !self.value.is_empty() {
            builder = builder.description(UiText::clipped(&self.value));
        }
        for (index, control) in self.controls.iter().enumerate() {
            builder = builder.try_child(control.build(&self.key, index, &self.label)?).map_err(|_| capacity())?;
        }
        let mut node = builder.try_build().map_err(|_| capacity())?;
        if let (Some(granularity), semio_plugin::Component::TreeItem(props)) = (self.granularity, &mut node.component) {
            props.granularity = Some(ui_text(granularity)?);
        }
        Ok(node)
    }
}

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "wfc wfc3d inspector admission failed")
}

fn ui_label(value: &str) -> UiAssemblyResult<Label> {
    Label::try_from(value.to_string()).map_err(|_| capacity())
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(capacity)
}

/// 🧳️ The argument map of one action; the map admits its keys in ascending order only.
fn arguments(args: &[(&'static str, Arg)]) -> UiAssemblyResult<UiValue> {
    let mut sorted: Vec<&(&'static str, Arg)> = args.iter().collect();
    sorted.sort_by_key(|(key, _)| *key);
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(capacity)?;
    for (key, value) in sorted {
        let value = match value {
            Arg::Text(text) => UiValue::Text(ui_text(text)?),
            Arg::Number(number) => UiValue::Number(*number),
            Arg::Flag(flag) => UiValue::Bool(*flag),
        };
        builder.push((*key).to_owned(), value).map_err(|_| capacity())?;
    }
    Ok(UiValue::Map(builder.finish()))
}

fn bound<B: HasBase>(builder: B, trigger: Trigger, command: &str, args: &[(&'static str, Arg)]) -> UiAssemblyResult<B> {
    let (action, args) = semio_plugin::ActionFactory::new(CONTROLLER).action(command, Some(arguments(args)?))?;
    match args {
        Some(args) => builder.try_on_with(trigger, action, args),
        None => builder.try_on(trigger, action),
    }
    .map_err(|_| capacity())
}

impl Control {
    fn build(&self, key: &str, index: usize, label: &str) -> UiAssemblyResult<BuiltNode> {
        let id = format!("{key}.control{index}");
        match self {
            Self::Button { slug, label, command, args } => {
                let target = semio_plugin::ActionFactory::new(CONTROLLER).action(command, Some(arguments(args)?))?;
                semio_ui_contract::tree_item(ui_label(label)?).try_id(format!("{key}.{slug}")).map_err(|_| capacity())?.target(semio_plugin::activation_target(target)?).try_build().map_err(|_| capacity())
            }
            Self::Number { value, command, args } => {
                let field = semio_ui_contract::input(InputKind::Number).number(*value).commit(ui_text("blur")?).try_id(id).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
                bound(field, Trigger::Commit, command, args)?.try_build().map_err(|_| capacity())
            }
            Self::Text { value, command, args } => {
                let field = semio_ui_contract::input(InputKind::Text).value(ui_text(value)?).commit(ui_text("blur")?).try_id(id).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
                bound(field, Trigger::Commit, command, args)?.try_build().map_err(|_| capacity())
            }
            Self::Flag { on, command, args } => {
                let field = semio_ui_contract::toggle(*on).appearance(ToggleAppearance::Checkbox).try_id(id).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
                bound(field, Trigger::Change, command, args)?.try_build().map_err(|_| capacity())
            }
            Self::Choice { value, items, command, args } => {
                let mut field = semio_ui_contract::select(ui_text(value)?).try_id(id).map_err(|_| capacity())?.try_label(label).map_err(|_| capacity())?;
                for (item, name) in items {
                    field = field.try_item(ui_text(item)?, ui_label(name)?).map_err(|_| capacity())?;
                }
                bound(field, Trigger::Change, command, args)?.try_build().map_err(|_| capacity())
            }
            Self::Vector { axes, command, args } => {
                let mut group = semio_ui_contract::vector_input(ui_label(label)?).commit(ui_text("blur")?).try_id(id.clone()).map_err(|_| capacity())?;
                for (field, name, value) in axes {
                    let mut named = args.clone();
                    named.push(("field", Arg::Text((*field).to_owned())));
                    let (action, action_args) = semio_plugin::ActionFactory::new(CONTROLLER).action(command, Some(arguments(&named)?))?;
                    group = group
                        .try_axis(&format!("{id}.{field}"), ui_label(name)?, *value, |input| {
                            match action_args {
                                Some(action_args) => input.try_on_with(Trigger::Commit, action, action_args),
                                None => input.try_on(Trigger::Commit, action),
                            }
                            .map_err(|(input, _)| input)
                        })
                        .map_err(|_| capacity())?;
                }
                group.try_build().map_err(|_| capacity())
            }
        }
    }
}

/// 🗂️ One inspector section: a stable slug, its heading and its rows.
type Section = (&'static str, String, Vec<Row>);
//#endregion 🔖️Rows

//#region 🔖️Facts
/// 🧠️ What the inspector reads: the document, what the preview shows of it and what is consistent by hand.
struct Facts<'a> {
    document: &'a Wfc3dSnapshot,
    marks: PreviewMarks,
    candidates: std::sync::Arc<crate::editor::wfc3d::modes::edit::tools::fill::problem::Wfc3dCandidates>,
    locale: Locale,
    /// 🧷️ Whether a solve shows tiles that keeping would pin.
    keepable: bool,
}

impl Facts<'_> {
    fn text(&self, en: &'static str, de: &'static str) -> &'static str {
        match self.locale {
            Locale::En => en,
            Locale::De => de,
        }
    }

    fn name(&self, tile: &str) -> String {
        self.document.tiles.iter().find(|declared| declared.id == tile).and_then(|declared| declared.label.clone()).unwrap_or_else(|| tile.to_owned())
    }

    fn index(&self, slot: &str) -> Option<usize> {
        self.document.slots.iter().position(|declared| declared.id == slot)
    }

    fn left(&self, slot: &str) -> &[usize] {
        self.index(slot).and_then(|index| self.candidates.candidates.get(index)).map_or(&[], Vec::as_slice)
    }

    fn count(&self, slot: &str) -> usize {
        self.marks.counts.get(slot).map_or_else(|| if self.marks.shown.contains_key(slot) { 1 } else { self.left(slot).len() }, |count| *count as usize)
    }

    fn state(&self, slot: &Slot3d) -> &'static str {
        if self.marks.taken_back(&slot.id).is_some() {
            self.text("Contradicted, taken back", "Widerspruch, zurückgenommen")
        } else if self.marks.conflict.as_deref() == Some(slot.id.as_str()) || (self.left(&slot.id).is_empty() && !self.document.tiles.is_empty()) {
            self.text("Contradiction", "Widerspruch")
        } else if slot.pinned_tile_id.is_some() {
            self.text("Pinned", "Angeheftet")
        } else if self.marks.shown.contains_key(&slot.id) {
            self.text("Collapsed", "Kollabiert")
        } else if !slot.restricted_tile_ids.is_empty() {
            self.text("Restricted", "Eingeschränkt")
        } else {
            self.text("Open", "Offen")
        }
    }

    fn listed(&self, names: Vec<String>) -> String {
        match names.len() {
            0 => self.text("none", "keine").to_owned(),
            count if count <= LISTED => names.join(", "),
            count => format!("{}, {} {} {}", names[..LISTED].join(", "), self.text("and", "und"), count - LISTED, self.text("more", "weitere")),
        }
    }

    fn possible(&self, slot: &str) -> String {
        match self.marks.shown.get(slot) {
            Some(tile) => self.name(tile),
            None => self.listed(self.left(slot).iter().filter_map(|tile| self.document.tiles.get(*tile)).map(|tile| self.name(&tile.id)).collect()),
        }
    }

    fn media(&self, media: &TileMedia3d) -> String {
        match media {
            TileMedia3d::Mesh { positions, .. } => format!("{} ({} {})", self.text("Mesh", "Netz"), positions.len() / 3, self.text("corners", "Ecken")),
            TileMedia3d::MeshChild { child, .. } => format!("{} {}", self.text("Linked mesh", "Verknüpftes Netz"), child.child_id),
        }
    }
}
//#endregion 🔖️Facts

//#region 🔖️Slots
/// ☑️ What the candidate list holds, then every tile as a candidate of the selected slots, with the pin and the restriction toggle that act on all of them.
fn candidate_rows(facts: &Facts<'_>, slots: &[&Slot3d]) -> Vec<Row> {
    let all: Vec<&str> = facts.document.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let restriction: BTreeSet<&str> = match slots.first().filter(|first| slots.iter().all(|slot| slot.restricted_tile_ids == first.restricted_tile_ids)) {
        Some(first) if !first.restricted_tile_ids.is_empty() => first.restricted_tile_ids.iter().map(String::as_str).collect(),
        _ => all.iter().copied().collect(),
    };
    let basis = Row::new("candidate-basis", facts.text("Basis", "Grundlage"), facts.text("What pins, restrictions and rules leave after propagation, before any search; not every tile listed need lead to a solution", "Was angeheftete Kacheln, Einschränkungen und Regeln nach der Propagation übrig lassen, vor jeder Suche; nicht jede genannte Kachel führt zu einer Lösung"));
    std::iter::once(basis)
        .chain(facts.document.tiles.iter().enumerate().map(|(index, tile)| {
            let allowed = slots.iter().filter(|slot| slot.pinned_tile_id.as_ref().map_or_else(|| slot.restricted_tile_ids.is_empty() || slot.restricted_tile_ids.contains(&tile.id), |pinned| pinned == &tile.id)).count();
            let possible = slots.iter().filter(|slot| facts.left(&slot.id).contains(&index)).count();
            let excluded = slots.iter().filter(|slot| !slot.restricted_tile_ids.is_empty() && !slot.restricted_tile_ids.contains(&tile.id)).count();
            let state = if excluded > 0 && slots.len() == 1 {
                facts.text("Unavailable: excluded by the restriction", "Nicht verfügbar: durch die Einschränkung ausgeschlossen").to_owned()
            } else if excluded > 0 {
                format!("{} {excluded}/{}", facts.text("Unavailable: excluded by the restriction in", "Nicht verfügbar: durch die Einschränkung ausgeschlossen in"), slots.len())
            } else if allowed == 0 {
                facts.text("Excluded by hand", "Von Hand ausgeschlossen").to_owned()
            } else if possible == 0 {
                facts.text("Excluded by the rules", "Durch die Regeln ausgeschlossen").to_owned()
            } else if slots.len() == 1 {
                facts.text("Possible after propagation", "Nach Propagation möglich").to_owned()
            } else {
                format!("{} {possible}/{}", facts.text("Possible after propagation in", "Nach Propagation möglich in"), slots.len())
            };
            let mut row = Row::new(format!("candidate.{}", tile.id), facts.name(&tile.id), format!("{state} · {} {} · {}", facts.text("weight", "Gewicht"), tile.weight, facts.media(&tile.media)));
            if excluded == 0 {
                row = row.button("pin", facts.text("Pin", "Anheften"), "pin-slots", vec![("tileId", Arg::Text(tile.id.clone()))]);
            }
            let mut toggled = restriction.clone();
            if !toggled.remove(tile.id.as_str()) {
                toggled.insert(tile.id.as_str());
            }
            if !toggled.is_empty() {
                let label = if restriction.contains(tile.id.as_str()) { facts.text("Rule out", "Ausschließen") } else { facts.text("Allow again", "Wieder zulassen") };
                row = row.button("toggle", label, "restrict-slots", vec![("tileIds", Arg::Text(toggled.into_iter().collect::<Vec<_>>().join(",")))]);
            }
            row
        }))
        .collect()
}

fn neighbour_rows(facts: &Facts<'_>, slot: &Slot3d) -> Vec<Row> {
    let mut by_relation: BTreeMap<&str, Vec<(&SlotEdge, &str)>> = BTreeMap::new();
    for edge in &facts.document.edges {
        for (own, other) in [(&edge.from_slot_id, &edge.to_slot_id), (&edge.to_slot_id, &edge.from_slot_id)] {
            if own == &slot.id {
                by_relation.entry(&edge.relation).or_default().push((edge, other));
            }
        }
    }
    let mut listed: BTreeSet<&str> = [slot.id.as_str()].into();
    let mut rows = Vec::new();
    for (relation, neighbours) in by_relation {
        for (edge, other) in neighbours {
            let Some(next) = facts.index(other).map(|index| &facts.document.slots[index]) else { continue };
            let wave = if facts.marks.wave.contains(&next.id) { facts.text(" · narrowed just now", " · gerade eingeschränkt") } else { "" };
            let row = Row::new(format!("neighbour.{}", edge.id), format!("{relation}: {}", next.id), format!("{} · {}{wave}", facts.state(next), facts.possible(&next.id)));
            rows.push(if listed.insert(&next.id) { row.pick(slot_target(&next.id), super::artifact::WFC_3D_GRANULARITY_SLOT) } else { row });
        }
    }
    if rows.is_empty() {
        rows.push(Row::new("neighbour.none", facts.text("No edges", "Keine Kanten"), ""));
    }
    rows
}

fn action_rows(facts: &Facts<'_>) -> Vec<Row> {
    let run = |key: &str, label: &'static str, command: &'static str| Row::new(key, label, "").button("run", label, command, Vec::new());
    let mut rows = vec![
        run("collapse", facts.text("Collapse selected", "Auswahl kollabieren"), "collapse-selected-slots"),
        run("release", facts.text("Release pins and restrictions", "Angeheftete Kacheln und Einschränkungen lösen"), "release-slots"),
        run("neighbours", facts.text("Select neighbours", "Nachbarn auswählen"), "select-neighbours"),
        run("connected", facts.text("Select connected", "Verbundene auswählen"), "select-connected"),
    ];
    if facts.keepable {
        rows.insert(1, run("keep", facts.text("Keep shown tiles", "Gezeigte Kacheln behalten"), "keep-preview"));
    }
    rows
}

fn geometry_rows(facts: &Facts<'_>, slot: &Slot3d) -> Vec<Row> {
    let id = ("id", Arg::Text(slot.id.clone()));
    let position = vec![("x", facts.text("X", "X").to_owned(), slot.x), ("y", "Y".to_owned(), slot.y), ("z", "Z".to_owned(), slot.z)];
    let size = vec![("width", facts.text("Width", "Breite").to_owned(), slot.width), ("height", facts.text("Height", "Höhe").to_owned(), slot.height), ("depth", facts.text("Depth", "Tiefe").to_owned(), slot.depth)];
    vec![
        Row::new("position", facts.text("Position", "Position"), format!("{}, {}, {}", slot.x, slot.y, slot.z)).with(Control::Vector { axes: position, command: "move-slot", args: vec![id.clone(), ("x", Arg::Number(slot.x)), ("y", Arg::Number(slot.y)), ("z", Arg::Number(slot.z))] }),
        Row::new("size", facts.text("Size", "Größe"), format!("{} × {} × {}", slot.width, slot.height, slot.depth)).with(Control::Vector { axes: size, command: "resize-slot", args: vec![id.clone(), ("width", Arg::Number(slot.width)), ("height", Arg::Number(slot.height)), ("depth", Arg::Number(slot.depth))] }),
        Row::new("delete", facts.text("Slot", "Slot"), slot.id.clone()).button("run", facts.text("Delete slot", "Slot löschen"), "delete-slot", vec![id]),
    ]
}

fn slot_sections(facts: &Facts<'_>, slots: &[&Slot3d]) -> Vec<Section> {
    let mut identity = Vec::new();
    let heading = match slots {
        [slot] => {
            let state = match facts.marks.taken_back(&slot.id) {
                Some(back) => format!("{} · {back} {}", facts.state(slot), facts.text("possible again", "wieder möglich")),
                None => facts.state(slot).to_owned(),
            };
            identity.push(Row::new("state", facts.text("State", "Zustand"), state));
            if let Some(tile) = facts.marks.shown.get(&slot.id) {
                identity.push(Row::new("tile", facts.text("Shown tile", "Gezeigte Kachel"), facts.name(tile)));
            }
            identity.push(Row::new("count", facts.text("Candidates left", "Verbleibende Kandidaten"), facts.count(&slot.id).to_string()));
            let entropy = facts.index(&slot.id).and_then(|index| facts.candidates.entropy.get(index).copied().flatten()).unwrap_or(0.0);
            identity.push(Row::new("entropy", facts.text("Entropy", "Entropie"), format!("{entropy:.3}")));
            if facts.marks.active.as_deref() == Some(slot.id.as_str()) {
                identity.push(Row::new("active", facts.text("Search", "Suche"), facts.text("Choosing this slot now", "Wählt gerade diesen Slot")));
            }
            if facts.marks.undone.contains(&slot.id) {
                identity.push(Row::new("undone", facts.text("Search", "Suche"), facts.text("Choice was just undone", "Wahl wurde gerade zurückgenommen")));
            }
            format!("{} {}", facts.text("Slot", "Slot"), slot.id)
        }
        _ => {
            let mut states: BTreeMap<&str, usize> = BTreeMap::new();
            for slot in slots {
                *states.entry(facts.state(slot)).or_default() += 1;
            }
            identity.extend(states.into_iter().enumerate().map(|(index, (state, count))| Row::new(format!("state.{index}"), state, count.to_string())));
            let shared = |read: fn(&Slot3d) -> f64| slots.windows(2).all(|pair| read(pair[0]) == read(pair[1])).then(|| read(slots[0]).to_string()).unwrap_or_else(|| facts.text("mixed", "gemischt").to_owned());
            identity.push(Row::new("size", facts.text("Size", "Größe"), format!("{} × {} × {}", shared(|slot| slot.width), shared(|slot| slot.height), shared(|slot| slot.depth))));
            format!("{} {}", slots.len(), facts.text("slots", "Slots"))
        }
    };
    let mut sections = vec![("identity", heading, identity), ("actions", facts.text("Actions", "Aktionen").to_owned(), action_rows(facts)), ("candidates", facts.text("Candidates", "Kandidaten").to_owned(), candidate_rows(facts, slots))];
    if let [slot] = slots {
        sections.push(("neighbours", facts.text("Neighbours", "Nachbarn").to_owned(), neighbour_rows(facts, slot)));
        sections.push(("geometry", facts.text("Geometry", "Geometrie").to_owned(), geometry_rows(facts, slot)));
    }
    sections
}
//#endregion 🔖️Slots

//#region 🔖️Entities
fn edge_sections(facts: &Facts<'_>, edge: &SlotEdge) -> Vec<Section> {
    let args = |field: &str| {
        vec![("field", Arg::Text(field.to_owned())), ("id", Arg::Text(edge.id.clone())), ("fromSlotId", Arg::Text(edge.from_slot_id.clone())), ("toSlotId", Arg::Text(edge.to_slot_id.clone())), ("relation", Arg::Text(edge.relation.clone()))]
    };
    let field = |key: &str, label: &'static str, name: &'static str, value: &str| Row::new(key, label, "").with(Control::Text { value: value.to_owned(), command: "change-edge", args: args(name) });
    let mut rows = vec![
        field("from", facts.text("Start slot", "Startplatz"), "fromSlotId", &edge.from_slot_id),
        field("to", facts.text("End slot", "Zielplatz"), "toSlotId", &edge.to_slot_id),
        field("relation", facts.text("Relation", "Relation"), "relation", &edge.relation),
    ];
    if [&edge.from_slot_id, &edge.to_slot_id].into_iter().any(|end| facts.marks.wave.contains(end)) {
        rows.push(Row::new("wave", facts.text("Search", "Suche"), facts.text("Propagation just passed", "Propagation lief gerade hier durch")));
    }
    rows.push(Row::new("delete", facts.text("Edge", "Kante"), edge.id.clone()).button("run", facts.text("Delete edge", "Kante löschen"), "disconnect-slots", vec![("id", Arg::Text(edge.id.clone()))]));
    let ends = [&edge.from_slot_id, &edge.to_slot_id]
        .into_iter()
        .filter_map(|id| facts.index(id).map(|index| &facts.document.slots[index]))
        .map(|slot| Row::new(format!("end.{}", slot.id), slot.id.clone(), format!("{} · {}", facts.state(slot), facts.possible(&slot.id))).pick(slot_target(&slot.id), super::artifact::WFC_3D_GRANULARITY_SLOT))
        .collect();
    vec![("edge", format!("{} {}", facts.text("Edge", "Kante"), edge.id), rows), ("ends", facts.text("Joined slots", "Verbundene Slots").to_owned(), ends)]
}

fn rule_row(facts: &Facts<'_>, rule: &GraphRule) -> Row {
    let relation = rule.relation.clone().unwrap_or_default();
    let args = |field: &str| vec![("field", Arg::Text(field.to_owned())), ("id", Arg::Text(rule.id.clone())), ("relation", Arg::Text(relation.clone())), ("allowed", Arg::Flag(rule.allowed))];
    let allowed = if rule.allowed { facts.text("Allowed", "Erlaubt") } else { facts.text("Forbidden", "Verboten") };
    Row::new(format!("rule.{}", rule.id), format!("{} → {}", facts.name(&rule.tile_a_id), facts.name(&rule.tile_b_id)), format!("{} · {allowed}", if relation.is_empty() { facts.text("every relation", "jede Relation") } else { &relation }))
        .pick(super::artifact::rule_target_id(rule), super::artifact::WFC_3D_GRANULARITY_RULE)
        .with(Control::Flag { on: rule.allowed, command: "change-rule", args: args("allowed") })
        .with(Control::Text { value: relation.clone(), command: "change-rule", args: args("relation") })
        .button("delete", facts.text("Delete rule", "Regel löschen"), "delete-rule", vec![("id", Arg::Text(rule.id.clone()))])
}

/// 📐️ The primitive a mesh was made from, told by its corner count, and its extent in the slot box.
fn primitive(media: &TileMedia3d) -> Option<(&'static str, [f64; 3], String)> {
    let TileMedia3d::Mesh { positions, color, .. } = media else { return None };
    let shape = match positions.len() / 3 {
        8 => "box",
        6 => "wedge",
        5 => "pyramid",
        _ => return None,
    };
    let size = std::array::from_fn(|axis| positions.chunks(3).filter_map(|corner| corner.get(axis).copied()).fold(0.0_f64, f64::max));
    let color = color.as_ref().map_or_else(String::new, |color| format!("#{:02x}{:02x}{:02x}{:02x}", color.r, color.g, color.b, color.a));
    Some((shape, size, color))
}

fn tile_sections(facts: &Facts<'_>, tile: &Tile) -> Vec<Section> {
    let id = ("tileId", Arg::Text(tile.id.clone()));
    let mut fields = vec![
        Row::new("label", facts.text("Label", "Bezeichnung"), "").with(Control::Text { value: tile.label.clone().unwrap_or_default(), command: "change-tile-label", args: vec![id.clone(), ("field", Arg::Text("label".into()))] }),
        Row::new("weight", facts.text("Weight", "Gewicht"), "").with(Control::Number { value: tile.weight, command: "change-tile-weight", args: vec![id.clone(), ("field", Arg::Text("weight".into()))] }),
        Row::new("media", facts.text("Media", "Medien"), facts.media(&tile.media)),
    ];
    if let Some((shape, size, color)) = primitive(&tile.media) {
        let args = |field: Option<&str>| {
            let mut args = vec![id.clone(), ("shape", Arg::Text(shape.into())), ("width", Arg::Number(size[0])), ("height", Arg::Number(size[1])), ("depth", Arg::Number(size[2])), ("color", Arg::Text(color.clone()))];
            args.extend(field.map(|field| ("field", Arg::Text(field.to_owned()))));
            args
        };
        let shapes = vec![("box", facts.text("Box", "Quader").to_owned()), ("wedge", facts.text("Wedge", "Keil").to_owned()), ("pyramid", facts.text("Pyramid", "Pyramide").to_owned())];
        let axes = vec![("width", facts.text("Width", "Breite").to_owned(), size[0]), ("height", facts.text("Height", "Höhe").to_owned(), size[1]), ("depth", facts.text("Depth", "Tiefe").to_owned(), size[2])];
        fields.push(Row::new("shape", facts.text("Shape", "Form"), "").with(Control::Choice { value: shape.to_owned(), items: shapes, command: "change-tile-media", args: args(Some("shape")) }));
        fields.push(Row::new("extent", facts.text("Size in the slot", "Größe im Slot"), "").with(Control::Vector { axes, command: "change-tile-media", args: args(None) }));
        fields.push(Row::new("color", facts.text("Color", "Farbe"), "").with(Control::Text { value: color.clone(), command: "change-tile-media", args: args(Some("color")) }));
    }
    fields.push(Row::new("delete", facts.text("Tile", "Kachel"), tile.id.clone()).button("run", facts.text("Delete tile", "Kachel löschen"), "delete-tile", vec![("id", Arg::Text(tile.id.clone()))]));
    let rules = facts.document.rules.iter().filter(|rule| rule.tile_a_id == tile.id || rule.tile_b_id == tile.id).map(|rule| rule_row(facts, rule)).collect();
    vec![("tile", format!("{} {}", facts.text("Tile", "Kachel"), facts.name(&tile.id)), fields), ("rules", facts.text("Rules using this tile", "Regeln mit dieser Kachel").to_owned(), rules)]
}
//#endregion 🔖️Entities

//#region 🔖️Summary
/// 🧩️ Why nothing fits at `slot`: the pins and restrictions on it and beside it, else the rules alone.
fn cause(facts: &Facts<'_>, slot: &str) -> String {
    let beside: BTreeSet<&str> = facts.document.edges.iter().filter(|edge| edge.from_slot_id == slot || edge.to_slot_id == slot).flat_map(|edge| [edge.from_slot_id.as_str(), edge.to_slot_id.as_str()]).chain([slot]).collect();
    let held: Vec<String> = facts.document.slots.iter().filter(|other| beside.contains(other.id.as_str()) && (other.pinned_tile_id.is_some() || !other.restricted_tile_ids.is_empty())).map(|other| other.id.clone()).collect();
    if held.is_empty() {
        return facts.text("The rules allow no tile here. Change a rule.", "Die Regeln erlauben hier keine Kachel. Eine Regel ändern.").to_owned();
    }
    format!("{} {}", facts.text("No tile fits the rules beside these pins or restrictions; release one or change a rule:", "Keine Kachel passt nach den Regeln zu diesen Anheftungen oder Einschränkungen; eine lösen oder eine Regel ändern:"), facts.listed(held))
}

fn summary_sections(facts: &Facts<'_>) -> Vec<Section> {
    let document = facts.document;
    let pinned = document.slots.iter().filter(|slot| slot.pinned_tile_id.is_some()).count();
    let restricted = document.slots.iter().filter(|slot| !slot.restricted_tile_ids.is_empty()).count();
    let consistency = match &facts.marks.conflict {
        Some(slot) if facts.marks.taken_back(slot).is_some() => format!("{} {slot}", facts.text("Contradicted and taken back at slot", "Widerspruch zurückgenommen bei Slot")),
        Some(slot) => format!("{} {slot}", facts.text("Contradiction at slot", "Widerspruch bei Slot")),
        None => facts.text("No contradiction", "Kein Widerspruch").to_owned(),
    };
    let mut problem = vec![
        Row::new("slots", facts.text("Slots", "Slots"), document.slots.len().to_string()),
        Row::new("edges", facts.text("Edges", "Kanten"), document.edges.len().to_string()),
        Row::new("tiles", facts.text("Tiles", "Kacheln"), document.tiles.len().to_string()),
        Row::new("rules", facts.text("Rules", "Regeln"), document.rules.len().to_string()),
        Row::new("hand", facts.text("Pinned / restricted", "Angeheftet / eingeschränkt"), format!("{pinned} / {restricted}")),
        Row::new("consistency", facts.text("Consistency", "Konsistenz"), consistency),
    ];
    if let Some(slot) = facts.marks.conflict.as_deref().filter(|slot| facts.marks.taken_back(slot).is_none()) {
        problem.push(Row::new("cause", facts.text("Cause", "Ursache"), cause(facts, slot)));
    }
    let run = |key: &str, label: &'static str, command: &'static str| Row::new(key, label, "").button("run", label, command, Vec::new());
    let mut solve = vec![
        Row::new("decided", facts.text("Decided slots", "Entschiedene Slots"), format!("{} / {}", facts.marks.shown.len(), document.slots.len())),
        run("solve", facts.text("Solve", "Lösen"), "solve"),
    ];
    if facts.keepable {
        solve.push(run("keep", facts.text("Keep shown tiles", "Gezeigte Kacheln behalten"), "keep-preview"));
    }
    vec![("problem", facts.text("Problem", "Problem").to_owned(), problem), ("run", facts.text("Solve", "Lösen").to_owned(), solve), ("legend", facts.text("Reading the graph", "Den Graphen lesen").to_owned(), legend_rows(facts))]
}

/// 🗝️ What the shapes and signs of the 3D views mean; a slot's name shows there once it is selected.
fn legend_rows(facts: &Facts<'_>) -> Vec<Row> {
    let row = |key: &str, shape: &'static str, meaning: &'static str| Row::new(format!("legend.{key}"), shape, meaning);
    vec![
        row("open", facts.text("Cube in a wire cage", "Würfel im Drahtkäfig"), facts.text("Open: the larger the cube, the more candidates; the number says how many", "Offen: je größer der Würfel, desto mehr Kandidaten; die Zahl nennt wie viele")),
        row("decided", facts.text("Tile filling its box", "Kachel, die ihren Kasten füllt"), facts.text("Decided: collapsed or pinned", "Entschieden: kollabiert oder angeheftet")),
        row("pinned", facts.text("Dot above the box", "Punkt über dem Kasten"), facts.text("Pinned", "Angeheftet")),
        row("restricted", facts.text("Number with the word restricted", "Zahl mit dem Wort eingeschränkt"), facts.text("Open and restricted to some tiles", "Offen und auf einige Kacheln eingeschränkt")),
        row("active", facts.text("Ring and ▶", "Ring und ▶"), facts.text("The search is choosing this slot", "Die Suche wählt gerade diesen Slot")),
        row("undone", facts.text("Dot and ↶", "Punkt und ↶"), facts.text("A choice was just undone", "Eine Wahl wurde gerade zurückgenommen")),
        row("contradiction", facts.text("Cross and ✕ 0", "Kreuz und ✕ 0"), facts.text("Contradiction: no candidate left", "Widerspruch: kein Kandidat übrig")),
        row("taken-back", facts.text("Cross and ✕ ↶", "Kreuz und ✕ ↶"), facts.text("Contradicted and taken back; the number says how many are possible again", "Widerspruch, zurückgenommen; die Zahl nennt, wie viele wieder möglich sind")),
        row("edge", facts.text("Thin bar between boxes", "Dünner Balken zwischen Kästen"), facts.text("An edge; select it to read its relation", "Eine Kante; auswählen, um ihre Relation zu lesen")),
        row("wave", facts.text("Thick bar", "Dicker Balken"), facts.text("Candidates were just narrowed at one of its slots", "Bei einem ihrer Slots wurden gerade Kandidaten eingeschränkt")),
    ]
}

fn view_section(facts: &Facts<'_>, view_mode: &str, depth: u32) -> Section {
    let modes = vec![("all", facts.text("Show everything", "Alles zeigen").to_owned()), ("ghost", facts.text("Ghost the rest", "Rest abschwächen").to_owned()), ("isolate", facts.text("Isolate", "Isolieren").to_owned())];
    let rows = vec![
        Row::new("view-mode", facts.text("Around the selection", "Um die Auswahl"), "").with(Control::Choice { value: view_mode.to_owned(), items: modes, command: "change-view", args: vec![("field", Arg::Text("viewMode".into()))] }),
        Row::new("view-depth", facts.text("Neighbours up to", "Nachbarn bis"), "").with(Control::Number { value: f64::from(depth), command: "change-view", args: vec![("field", Arg::Text("neighbourDepth".into())), ("viewMode", Arg::Text(view_mode.to_owned()))] }),
    ];
    ("view", facts.text("3D view", "3D-Ansicht").to_owned(), rows)
}
//#endregion 🔖️Summary

/// 🧾️ What one render of the inspector reads.
pub struct Wfc3dInspection<'a> {
    pub transient: &'a Wfc3dTransient,
    pub live: Option<&'a Wfc3dFillTickPayload>,
    pub selected: &'a [String],
    pub view_mode: &'a str,
    pub neighbour_depth: u32,
}

/// 🪟️ The body for the current selection: slots first, else the last picked edge, tile or rule, else the summary.
pub fn render(document: &Wfc3dSnapshot, view: &ViewModel, inspection: &Wfc3dInspection<'_>) -> UiAssemblyResult<BuiltNode> {
    let marks = inspection.live.map_or_else(|| PreviewMarks::from_transient(document, inspection.transient), PreviewMarks::from_fill);
    let facts = Facts { document, marks, candidates: consistent_candidates(document, &BTreeMap::new()), locale: view.locale, keepable: inspection.live.is_some() || !inspection.transient.cells.is_empty() };
    let selected: BTreeSet<&str> = inspection.selected.iter().map(String::as_str).collect();
    let slots: Vec<&Slot3d> = document.slots.iter().filter(|slot| selected.contains(slot_target(&slot.id).as_str())).collect();
    let last = |find: &dyn Fn(&str) -> Option<Vec<Section>>| inspection.selected.iter().rev().find_map(|target| find(target));
    let mut sections = if !slots.is_empty() {
        slot_sections(&facts, &slots)
    } else {
        last(&|target| {
            document
                .edges
                .iter()
                .find(|edge| edge_target(&edge.id) == target)
                .map(|edge| edge_sections(&facts, edge))
                .or_else(|| document.tiles.iter().find(|tile| super::artifact::tile_target_id(tile) == target).map(|tile| tile_sections(&facts, tile)))
                .or_else(|| document.rules.iter().find(|rule| super::artifact::rule_target_id(rule) == target).map(|rule| vec![("rule", format!("{} {}", facts.text("Rule", "Regel"), rule.id), vec![rule_row(&facts, rule)])]))
        })
        .unwrap_or_else(|| summary_sections(&facts))
    };
    sections.push(view_section(&facts, inspection.view_mode, inspection.neighbour_depth));
    let windows = TreeWindows::for_body(view, WFC_3D_BODY_INSPECTION);
    let mut panel = PanelTreeBuilder::new(ROOT)?;
    for (slug, heading, rows) in &sections {
        panel = panel.window_section(&windows, &format!("{ROOT}.{slug}"), Some(ui_label(heading)?), true, rows, Row::build)?;
    }
    panel.interaction_domain(CONTROLLER, super::artifact::WFC_3D_INTERACTION_DOMAIN)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
