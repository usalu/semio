//! 🔍️ The grid3d inspector on the framework's Details tab: what the shared `cell` selection holds, one cell, several cells, a tile or
//! a rule, and with nothing selected the problem and its collapse. Every state is written out in words and every editable value
//! dispatches the ordinary document command.

use crate::editor::grid3d::commands::cell_selection::{self, Cell};
use crate::editor::grid3d::modes::edit::tools::fill::Grid3dFillPayload;
use crate::editor::grid3d::modes::edit::windows::{grid, preview};
use crate::editor::grid3d::panels::artifact as artifact_panel;
use crate::editor::grid3d::window::Grid3dWindowConfig;
use crate::schema::scene_internals::cell_extent;
use crate::schema::scene_internals::volume::{cell_index, CellState, Marks};
use crate::schema::snapshot::{cell_key, Grid3dRule, Grid3dTile, Grid3dTileMedia};
use crate::Grid3dSnapshot;
use semio_plugin::{Buildable, BuiltNode, HasChildren, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_contract::{HasBase, InputKind, Label, ToggleAppearance, Trigger};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::{BTreeMap, BTreeSet};

pub const WFC_GRID3D_BODY_INSPECTION: &str = "wfc.grid3d.inspection";
const ROOT: &str = "wfc-grid3d-inspector";
const CONTROLLER: &str = artifact_panel::WFC_GRID3D_CONTROLLER_ID;
/// ✂️ The most names one row lists before it counts the rest.
const LISTED: usize = 8;

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(WFC_GRID3D_BODY_INSPECTION.into()),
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
    PluginAssemblyError::new("ui.fixed-capacity", "wfc grid3d inspector admission failed")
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
        }
    }
}

/// 🗂️ One inspector section: a stable slug, its heading and its rows.
type Section = (&'static str, String, Vec<Row>);
//#endregion 🔖️Rows

//#region 🔖️Facts
/// 🧠️ What the inspector reads: the document and the states the preview shows of it.
struct Facts<'a> {
    document: &'a Grid3dSnapshot,
    states: Vec<CellState>,
    marks: Marks,
    searched: std::ops::Range<usize>,
    keepable: bool,
    locale: Locale,
}

impl Facts<'_> {
    fn text(&self, en: &'static str, de: &'static str) -> &'static str {
        match self.locale {
            Locale::En => en,
            Locale::De => de,
        }
    }

    fn name(&self, tile: usize) -> String {
        self.document.tiles.get(tile).map_or_else(String::new, |tile| tile.label.clone().unwrap_or_else(|| tile.id.clone()))
    }

    fn state_at(&self, (x, y, z): Cell) -> CellState {
        let index = cell_index(self.document, x, y, z);
        self.states.get(index).copied().unwrap_or(CellState::Masked)
    }

    fn state_name(&self, state: CellState) -> &'static str {
        match state {
            CellState::Masked => self.text("Masked", "Ausgeblendet"),
            CellState::Contradiction => self.text("Contradiction: no tile fits", "Widerspruch: keine Kachel passt"),
            CellState::Pinned(_) => self.text("Pinned", "Angeheftet"),
            CellState::Decided(_) => self.text("Collapsed", "Kollabiert"),
            CellState::Restricted(_) => self.text("Restricted", "Eingeschränkt"),
            CellState::Open(_) => self.text("Open", "Offen"),
        }
    }

    fn listed(&self, names: Vec<String>) -> String {
        match names.len() {
            0 => self.text("none", "keine").to_owned(),
            count if count <= LISTED => names.join(", "),
            count => format!("{} {} {} {}", names[..LISTED].join(", "), self.text("and", "und"), count - LISTED, self.text("more", "weitere")),
        }
    }

    fn entropy(&self, tiles: &[usize]) -> f64 {
        let weights: Vec<f64> = tiles.iter().filter_map(|&tile| self.document.tiles.get(tile)).map(|tile| tile.weight).filter(|weight| *weight > 0.0).collect();
        let sum: f64 = weights.iter().sum();
        if weights.len() < 2 {
            return 0.0;
        }
        sum.ln() - weights.iter().map(|weight| weight * weight.ln()).sum::<f64>() / sum
    }

    fn media(&self, media: &Grid3dTileMedia) -> String {
        match media {
            Grid3dTileMedia::Mesh { mesh } if mesh.positions.is_empty() => self.text("Box", "Quader").to_owned(),
            Grid3dTileMedia::Mesh { mesh } => format!("{} ({} {})", self.text("Mesh", "Netz"), mesh.positions.len() / 3, self.text("corners", "Ecken")),
            Grid3dTileMedia::MeshChild { child, .. } => format!("{} {}", self.text("Linked mesh", "Verknüpftes Netz"), child.child_id),
        }
    }
}
//#endregion 🔖️Facts

//#region 🔖️Cells
/// ☑️ Every tile as a candidate of the selected cells, with the pin and the restriction toggle that act on all of them.
fn candidate_rows(facts: &Facts<'_>, cells: &[Cell]) -> Vec<Row> {
    let document = facts.document;
    let restriction_of = |&(x, y, z): &Cell| document.restricted.iter().find(|cell| (cell.x, cell.y, cell.z) == (x, y, z)).map(|cell| &cell.tile_ids);
    let all = || document.tiles.iter().map(|tile| tile.id.as_str()).collect::<BTreeSet<&str>>();
    let restriction = match cells.first().and_then(restriction_of) {
        Some(first) if cells.iter().all(|cell| restriction_of(cell) == Some(first)) => first.iter().map(String::as_str).collect(),
        _ => all(),
    };
    let possible: Vec<Vec<usize>> = cells.iter().map(|&cell| cell_selection::candidates(document, &facts.states, cell)).collect();
    document
        .tiles
        .iter()
        .enumerate()
        .map(|(index, tile)| {
            let count = possible.iter().filter(|left| left.contains(&index)).count();
            let barred = cells.iter().any(|&cell| cell_selection::excludes(document, cell, &tile.id));
            let state = match (count, cells.len()) {
                _ if barred => facts.text("Unavailable: the restriction excludes it", "Nicht verfügbar: die Einschränkung schließt sie aus").to_owned(),
                (0, _) => facts.text("Excluded", "Ausgeschlossen").to_owned(),
                (_, 1) => facts.text("Possible next to its neighbours", "Neben den Nachbarn möglich").to_owned(),
                (count, total) => format!("{} {count}/{total}", facts.text("Possible next to the neighbours in", "Neben den Nachbarn möglich in")),
            };
            let mut row = Row::new(format!("candidate.{}", tile.id), facts.name(index), format!("{state} · {} {} · {}", facts.text("weight", "Gewicht"), tile.weight, facts.media(&tile.media)));
            if !barred {
                row = row.button("pin", facts.text("Pin", "Anheften"), "pin-cells", vec![("tileId", Arg::Text(tile.id.clone()))]);
            }
            let mut toggled: BTreeSet<&str> = restriction.clone();
            if !toggled.remove(tile.id.as_str()) {
                toggled.insert(tile.id.as_str());
            }
            if !toggled.is_empty() {
                let label = if restriction.contains(tile.id.as_str()) { facts.text("Rule out", "Ausschließen") } else { facts.text("Allow again", "Wieder zulassen") };
                row = row.button("toggle", label, "restrict-cells", vec![("tileIds", Arg::Text(toggled.into_iter().collect::<Vec<_>>().join(",")))]);
            }
            row
        })
        .collect()
}

fn neighbour_rows(facts: &Facts<'_>, cell: Cell) -> Vec<Row> {
    let document = facts.document;
    let own = cell_selection::candidates(document, &facts.states, cell);
    let mut listed: BTreeSet<Cell> = [cell].into();
    (0..6)
        .map(|direction| match cell_selection::neighbour(document, cell, direction) {
            None => Row::new(format!("neighbour.{direction}"), artifact_panel::side_label(facts.locale, direction), facts.text("Grid border", "Rasterrand")),
            Some(next) => {
                let theirs = cell_selection::domain(document, &facts.states, next);
                let support = cell_selection::supported(document, &theirs, direction ^ 1, &own);
                let wave = if facts.marks.wave.contains(&cell_index(document, next.0, next.1, next.2)) { facts.text(" · narrowed just now", " · gerade eingeschränkt") } else { "" };
                let key = cell_key(next.0, next.1, next.2);
                let row = Row::new(format!("neighbour.{direction}"), format!("{}: {key}", artifact_panel::side_label(facts.locale, direction)), format!("{} · {}: {}{wave}", facts.state_name(facts.state_at(next)), facts.text("still supports", "stützt noch"), facts.listed(support.into_iter().map(|tile| facts.name(tile)).collect())));
                if listed.insert(next) { row.pick(key, grid::INTERACTION_GRANULARITY_CELL) } else { row }
            }
        })
        .collect()
}

fn action_rows(facts: &Facts<'_>) -> Vec<Row> {
    let run = |key: &str, label: &'static str, command: &'static str, args: Args| Row::new(key, label, "").button("run", label, command, args);
    let axis = |name: &str| vec![("axis", Arg::Text(name.to_owned()))];
    let keep = facts.keepable.then(|| run("keep", facts.text("Keep shown tiles", "Gezeigte Kacheln behalten"), "keep-preview", Vec::new()));
    [run("collapse", facts.text("Collapse selected", "Auswahl kollabieren"), "collapse-selected", Vec::new())].into_iter().chain(keep).chain([
        run("release", facts.text("Release pins and restrictions", "Anheftungen und Einschränkungen lösen"), "release-cells", Vec::new()),
        run("mask", facts.text("Mask", "Ausblenden"), "mask-cells", Vec::new()),
        run("unmask", facts.text("Unmask", "Einblenden"), "unmask-cells", Vec::new()),
        run("neighbours", facts.text("Select neighbours", "Nachbarn auswählen"), "select-neighbours", Vec::new()),
        run("layer", facts.text("Select layer", "Ebene auswählen"), "select-layer", axis("z")),
        run("column", facts.text("Select column", "Säule auswählen"), "select-column", axis("y")),
    ])
    .collect()
}

fn cell_sections(facts: &Facts<'_>, cells: &[Cell]) -> Vec<Section> {
    let document = facts.document;
    let mut identity = Vec::new();
    let hidden = cells.iter().all(|&cell| facts.state_at(cell) == CellState::Masked);
    let heading = match cells {
        &[cell @ (x, y, z)] => {
            let state = facts.state_at(cell);
            let size = cell_extent(document, x, y, z);
            let index = cell_index(document, x, y, z);
            identity.push(Row::new("position", facts.text("Position (x, y, z)", "Position (x, y, z)"), format!("{x}, {y}, {z}")));
            identity.push(Row::new("size", facts.text("Size", "Größe"), format!("{} × {} × {}", size[0], size[1], size[2])));
            identity.push(Row::new("state", facts.text("State", "Zustand"), facts.state_name(state)));
            if let CellState::Pinned(tile) | CellState::Decided(tile) = state {
                identity.push(Row::new("tile", facts.text("Shown tile", "Gezeigte Kachel"), facts.name(tile)));
            }
            if !hidden {
                let left = cell_selection::candidates(document, &facts.states, cell);
                identity.push(Row::new("count", facts.text("Possible next to its neighbours", "Neben den Nachbarn möglich"), left.len().to_string()));
                if let (true, CellState::Open(count) | CellState::Restricted(count)) = (facts.searched.contains(&index), state) {
                    identity.push(Row::new("searched", facts.text("Left in the collapse", "Im Kollaps übrig"), count.to_string()));
                }
                identity.push(Row::new("entropy", facts.text("Entropy", "Entropie"), format!("{:.3}", facts.entropy(&left))));
                if left.is_empty() {
                    identity.push(Row::new("cause", facts.text("Cause", "Ursache"), facts.text("Pins, restrictions or neighbours leave no tile here. Release a pin or a restriction.", "Anheftungen, Einschränkungen oder Nachbarn lassen hier keine Kachel zu. Eine Anheftung oder Einschränkung lösen.")));
                }
            }
            if facts.marks.active == Some(index) {
                identity.push(Row::new("active", facts.text("Search", "Suche"), facts.text("Choosing this cell now", "Wählt gerade diese Zelle")));
            }
            if facts.marks.retracted == Some(index) {
                let again = match state {
                    CellState::Open(count) | CellState::Restricted(count) => count,
                    _ => 1,
                };
                identity.push(Row::new("retracted", facts.text("Search", "Suche"), format!("{} {again} {}", facts.text("Contradicted, taken back ·", "Widerspruch, zurückgenommen · wieder"), facts.text("possible again", "möglich"))));
            } else if facts.marks.undone.contains(&index) {
                identity.push(Row::new("undone", facts.text("Search", "Suche"), facts.text("Choice was just undone", "Wahl wurde gerade zurückgenommen")));
            }
            format!("{} {}", facts.text("Cell", "Zelle"), cell_key(x, y, z))
        }
        _ => {
            let mut states: BTreeMap<&str, usize> = BTreeMap::new();
            for &cell in cells {
                *states.entry(facts.state_name(facts.state_at(cell))).or_default() += 1;
            }
            identity.extend(states.into_iter().enumerate().map(|(index, (state, count))| Row::new(format!("state.{index}"), state, count.to_string())));
            let shared = |axis: usize| {
                let size = |&(x, y, z): &Cell| cell_extent(document, x, y, z)[axis];
                cells.windows(2).all(|pair| size(&pair[0]) == size(&pair[1])).then(|| size(&cells[0]).to_string()).unwrap_or_else(|| facts.text("mixed", "gemischt").to_owned())
            };
            identity.push(Row::new("size", facts.text("Size", "Größe"), format!("{} × {} × {}", shared(0), shared(1), shared(2))));
            format!("{} {}", cells.len(), facts.text("cells", "Zellen"))
        }
    };
    let mut sections = vec![("identity", heading, identity), ("actions", facts.text("Actions", "Aktionen").to_owned(), action_rows(facts))];
    if !hidden {
        sections.push(("candidates", facts.text("Candidates", "Kandidaten").to_owned(), candidate_rows(facts, cells)));
        if let &[cell] = cells {
            sections.push(("neighbours", facts.text("Neighbours", "Nachbarn").to_owned(), neighbour_rows(facts, cell)));
        }
    }
    sections
}
//#endregion 🔖️Cells

//#region 🔖️Entities
fn rule_row(facts: &Facts<'_>, rule: &Grid3dRule) -> Row {
    let name = |id: &str| facts.document.tiles.iter().position(|tile| tile.id == id).map_or_else(|| id.to_owned(), |tile| facts.name(tile));
    let allowed = if rule.allowed { facts.text("Allowed", "Erlaubt") } else { facts.text("Forbidden", "Verboten") };
    let args = vec![("id", Arg::Text(rule.id.clone())), ("tileAId", Arg::Text(rule.tile_a_id.clone())), ("tileBId", Arg::Text(rule.tile_b_id.clone())), ("direction", Arg::Text(rule.direction.label().to_string())), ("allowed", Arg::Flag(rule.allowed)), ("field", Arg::Text("allowed".into()))];
    Row::new(format!("rule.{}", rule.id), format!("{} → {}", name(&rule.tile_a_id), name(&rule.tile_b_id)), format!("{} · {allowed}", artifact_panel::side_label(facts.locale, rule.direction.stencil_index())))
        .pick(artifact_panel::rule_target_id(rule), grid::INTERACTION_GRANULARITY_RULE)
        .with(Control::Flag { on: rule.allowed, command: "change-rule", args })
        .button("delete", facts.text("Delete rule", "Regel löschen"), "delete-rule", vec![("id", Arg::Text(rule.id.clone()))])
}

fn tile_sections(facts: &Facts<'_>, index: usize, tile: &Grid3dTile) -> Vec<Section> {
    let id = ("tileId", Arg::Text(tile.id.clone()));
    let field = |name: &str| vec![id.clone(), ("field", Arg::Text(name.to_owned()))];
    let shapes = vec![("box", facts.text("Box", "Quader").to_owned()), ("wedge", facts.text("Wedge", "Keil").to_owned()), ("pyramid", facts.text("Pyramid", "Pyramide").to_owned())];
    let mut rows = vec![
        Row::new("name", facts.text("Id", "Id"), "").with(Control::Text { value: tile.id.clone(), command: "rename-tile", args: field("newId") }),
        Row::new("label", facts.text("Label", "Bezeichnung"), "").with(Control::Text { value: tile.label.clone().unwrap_or_default(), command: "change-tile-label", args: field("label") }),
        Row::new("weight", facts.text("Weight", "Gewicht"), "").with(Control::Number { value: tile.weight, command: "change-tile-weight", args: field("weight") }),
        Row::new("media", facts.text("Media", "Medien"), facts.media(&tile.media)),
        Row::new("shape", facts.text("Replace shape", "Form ersetzen"), "").with(Control::Choice { value: "box".into(), items: shapes, command: "change-tile-shape", args: field("shape") }),
    ];
    if let Grid3dTileMedia::Mesh { mesh } = &tile.media {
        let color = mesh.color.clone().unwrap_or(crate::schema::snapshot::Grid3dColor { r: 255, g: 255, b: 255, a: 255 });
        let channels = [("r", color.r), ("g", color.g), ("b", color.b), ("a", color.a)];
        let names = [facts.text("Red", "Rot"), facts.text("Green", "Grün"), facts.text("Blue", "Blau"), facts.text("Alpha", "Alpha")];
        rows.extend(channels.iter().zip(names).map(|(&(key, value), name)| {
            let mut args = field(key);
            args.extend(channels.iter().map(|&(other, value)| (other, Arg::Number(f64::from(value)))));
            Row::new(format!("color.{key}"), name, "").with(Control::Number { value: f64::from(value), command: "change-tile-color", args })
        }));
    }
    let pins = facts.document.pinned.iter().filter(|cell| cell.tile_id == tile.id).count();
    let lifted = facts.document.restricted.iter().filter(|cell| cell.tile_ids.len() == 1 && cell.tile_ids[0] == tile.id).count();
    let cost = if pins + lifted == 0 { String::new() } else { format!("{} {pins} · {} {lifted}", facts.text("Deleting removes pins:", "Löschen entfernt Anheftungen:"), facts.text("lifts restrictions:", "hebt Einschränkungen auf:")) };
    rows.push(Row::new("delete", facts.text("Tile", "Kachel"), cost).button("run", facts.text("Delete tile", "Kachel löschen"), "delete-tile", vec![("id", Arg::Text(tile.id.clone()))]));
    let rules = facts.document.rules.iter().filter(|rule| rule.tile_a_id == tile.id || rule.tile_b_id == tile.id).map(|rule| rule_row(facts, rule)).collect();
    vec![("tile", format!("{} {}", facts.text("Tile", "Kachel"), facts.name(index)), rows), ("rules", facts.text("Rules using this tile", "Regeln mit dieser Kachel").to_owned(), rules)]
}
//#endregion 🔖️Entities

//#region 🔖️Summary
fn summary_sections(facts: &Facts<'_>, payload: Option<&Grid3dFillPayload>, config: &Grid3dWindowConfig) -> Vec<Section> {
    let document = facts.document;
    let cells = document.width as usize * document.height as usize * document.depth as usize;
    let open = cells.saturating_sub(document.masked.len());
    let status = match payload {
        None if open > 0 && document.pinned.len() >= open => facts.text("Collapsed, every cell pinned", "Kollabiert, jede Zelle angeheftet"),
        None => facts.text("Not collapsed", "Nicht kollabiert"),
        Some(payload) if payload.contradiction => facts.text("Contradiction", "Widerspruch"),
        Some(payload) if (payload.decided as usize) < open => facts.text("Partly collapsed", "Teilweise kollabiert"),
        Some(_) => facts.text("Collapsed", "Kollabiert"),
    };
    let problem = vec![
        Row::new("size", facts.text("Grid", "Raster"), format!("{} × {} × {} = {cells}", document.width, document.height, document.depth)),
        Row::new("tiles", facts.text("Tiles", "Kacheln"), document.tiles.len().to_string()),
        Row::new("rules", facts.text("Rules", "Regeln"), document.rules.len().to_string()),
        Row::new("hand", facts.text("Pinned / restricted / masked", "Angeheftet / eingeschränkt / ausgeblendet"), format!("{} / {} / {}", document.pinned.len(), document.restricted.len(), document.masked.len())),
        Row::new("seed", facts.text("Seed", "Startwert"), "").with(Control::Number { value: document.seed as f64, command: "change-seed", args: vec![("field", Arg::Text("seed".into()))] }),
    ];
    let run = |key: &str, label: &'static str, command: &'static str| Row::new(key, label, "").button("run", label, command, Vec::new());
    let mut solve = vec![Row::new("status", facts.text("Status", "Status"), status)];
    if let Some(payload) = payload {
        solve.push(Row::new("decided", facts.text("Decided cells", "Entschiedene Zellen"), format!("{} / {open}", payload.decided)));
    }
    solve.push(run("solve", facts.text("Collapse all", "Alles kollabieren"), "solve"));
    solve.extend(facts.keepable.then(|| run("keep", facts.text("Keep shown tiles", "Gezeigte Kacheln behalten"), "keep-preview")));
    let layers = config.layers();
    let view = [("x", layers.x), ("y", layers.y), ("z", layers.z)]
        .into_iter()
        .map(|(axis, layer)| {
            let shown = if layer == 0 { facts.text("all", "alle").to_owned() } else { (layer - 1).to_string() };
            Row::new(format!("layer.{axis}"), format!("{} {axis}", facts.text("Layer", "Ebene")), shown)
                .button("previous", facts.text("Previous layer", "Vorherige Ebene"), "previous-layer", vec![("axis", Arg::Text(axis.into()))])
                .button("next", facts.text("Next layer", "Nächste Ebene"), "next-layer", vec![("axis", Arg::Text(axis.into()))])
        })
        .chain([Row::new("ghost", facts.text("Hidden cells", "Verborgene Zellen"), if layers.ghost { facts.text("faint", "angedeutet") } else { facts.text("removed", "entfernt") }).button("run", facts.text("Toggle", "Umschalten"), "toggle-layer-ghost", Vec::new())])
        .collect();
    vec![("problem", facts.text("Problem", "Problem").to_owned(), problem), ("run", facts.text("Collapse", "Kollaps").to_owned(), solve), ("view", facts.text("Layers", "Ebenen").to_owned(), view), ("legend", facts.text("Reading the grid", "Das Raster lesen").to_owned(), legend_rows(facts))]
}

/// 🗝️ What the shapes in both windows mean; a cell's numbers show here once it is selected.
fn legend_rows(facts: &Facts<'_>) -> Vec<Row> {
    let row = |key: &str, shape: &'static str, meaning: &'static str| Row::new(format!("legend.{key}"), shape, meaning);
    vec![
        row("open", facts.text("Cube in a thin cage", "Würfel in dünnem Käfig"), facts.text("Open: the larger the cube, the more candidates", "Offen: je größer der Würfel, desto mehr Kandidaten")),
        row("restricted", facts.text("Cube with four corner blocks", "Würfel mit vier Eckblöcken"), facts.text("Restricted to some tiles", "Auf einige Kacheln eingeschränkt")),
        row("pinned", facts.text("Tile in a strong cage", "Kachel in kräftigem Käfig"), facts.text("Pinned", "Angeheftet")),
        row("decided", facts.text("Tile without a cage", "Kachel ohne Käfig"), facts.text("Collapsed", "Kollabiert")),
        row("masked", facts.text("Flat plate", "Flache Platte"), facts.text("Masked", "Ausgeblendet")),
        row("contradiction", facts.text("Three crossed bars", "Drei gekreuzte Balken"), facts.text("Contradiction: no tile fits", "Widerspruch: keine Kachel passt")),
        row("active", facts.text("Thick cage", "Dicker Käfig"), facts.text("The search is choosing this cell", "Die Suche wählt gerade diese Zelle")),
        row("wave", facts.text("Six blocks on the faces", "Sechs Blöcke an den Seiten"), facts.text("Candidates were just narrowed", "Kandidaten wurden gerade eingeschränkt")),
        row("undone", facts.text("Small pyramid in a corner", "Kleine Pyramide in einer Ecke"), facts.text("A choice was just undone", "Eine Wahl wurde gerade zurückgenommen")),
    ]
}
//#endregion 🔖️Summary

/// 🪟️ The body for the current selection: cells first, else the last picked tile or rule, else the summary with the layer controls.
pub fn render(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, selected: &[String], payload: Option<&Grid3dFillPayload>, view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let (states, marks) = preview::shown_states(document, payload);
    let searched = payload.map_or(0..0, |payload| payload.first as usize..(payload.first + payload.count) as usize);
    let keepable = payload.is_some_and(|payload| payload.decided > 0);
    let facts = Facts { document, states, marks, searched, keepable, locale: view.locale };
    let cells = cell_selection::cells_of(document, selected, config.layers());
    let entity = || {
        selected.iter().rev().find_map(|target| {
            document
                .tiles
                .iter()
                .enumerate()
                .find(|(_, tile)| artifact_panel::tile_target_id(tile) == *target)
                .map(|(index, tile)| tile_sections(&facts, index, tile))
                .or_else(|| document.rules.iter().find(|rule| artifact_panel::rule_target_id(rule) == *target).map(|rule| vec![("rule", format!("{} {}", facts.text("Rule", "Regel"), rule.id), vec![rule_row(&facts, rule)])]))
        })
    };
    let sections = if cells.is_empty() { entity().unwrap_or_else(|| summary_sections(&facts, payload, config)) } else { cell_sections(&facts, &cells) };
    let windows = TreeWindows::for_body(view, WFC_GRID3D_BODY_INSPECTION);
    let mut panel = PanelTreeBuilder::new(ROOT)?;
    for (slug, heading, rows) in &sections {
        panel = panel.window_section(&windows, &format!("{ROOT}.{slug}"), Some(ui_label(heading)?), true, rows, Row::build)?;
    }
    panel.interaction_domain(CONTROLLER, grid::INTERACTION_DOMAIN)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
