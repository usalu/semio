//! 📄️ WFC 3D grid artifact panel — the artifact tree: tiles, rules, pinned, restricted and masked cells.

use crate::editor::grid3d::modes::edit::windows::grid;
use crate::schema::snapshot::{cell_key, Grid3dHeuristic, Grid3dRestart, Grid3dRestartKind, Grid3dRule, Grid3dSolver, Grid3dTile};
use crate::Grid3dSnapshot;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::ViewModel;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract::Label;
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const WFC_GRID3D_BODY_ARTIFACT: &str = "wfc.grid3d.artifact";
pub const WFC_GRID3D_CONTROLLER_ID: &str = "s.wfc.grid3d@1/*#editor";
pub const WFC_GRID3D_TREE_NAMESPACE: &str = "wfc-grid3d-artifact";
pub const WFC_GRID3D_GRANULARITY_TILE: &str = "tile";
pub const WFC_GRID3D_TREE_TILES: &str = "wfc-grid3d-artifact.tiles";
pub const WFC_GRID3D_GRANULARITY_RULE: &str = "rule";
pub const WFC_GRID3D_TREE_RULES: &str = "wfc-grid3d-artifact.rules";
pub const WFC_GRID3D_TREE_PINS: &str = "wfc-grid3d-artifact.pins";
pub const WFC_GRID3D_TREE_RESTRICTIONS: &str = "wfc-grid3d-artifact.restrictions";
pub const WFC_GRID3D_TREE_MASKS: &str = "wfc-grid3d-artifact.masks";
pub const WFC_GRID3D_TREE_SOLVER: &str = "wfc-grid3d-artifact.solver";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_GRID3D_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

//#endregion 🔖️Definition

//#region 🔖️Targets
fn text(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

/// 🧭️ One neighbour direction by its stencil index, in the order `+x −x +y −y +z −z`.
pub fn side_label(locale: Locale, direction: usize) -> &'static str {
    match direction {
        0 => text(locale, "Right (+X)", "Rechts (+X)"),
        1 => text(locale, "Left (−X)", "Links (−X)"),
        2 => text(locale, "Top (+Y)", "Oben (+Y)"),
        3 => text(locale, "Bottom (−Y)", "Unten (−Y)"),
        4 => text(locale, "Back (+Z)", "Hinten (+Z)"),
        _ => text(locale, "Front (−Z)", "Vorne (−Z)"),
    }
}

/// 🏷️ The name a tile is shown under: its label, else its id.
pub fn tile_name(snapshot: &Grid3dSnapshot, id: &str) -> String {
    snapshot.tiles.iter().find(|tile| tile.id == id).and_then(|tile| tile.label.clone()).unwrap_or_else(|| id.to_owned())
}

fn rule_item(snapshot: &Grid3dSnapshot, locale: Locale, rule: &Grid3dRule) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let allowed = if rule.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") };
    pick_item(rule_target_id(rule), format!("{} → {}", tile_name(snapshot, &rule.tile_a_id), tile_name(snapshot, &rule.tile_b_id)), Some(format!("{} · {allowed}", side_label(locale, rule.direction.stencil_index()))), "link", WFC_GRID3D_GRANULARITY_RULE)
}

pub fn tile_target_id(e: &Grid3dTile) -> String {
    format!("tile:{}", e.id)
}

pub fn rule_target_id(e: &Grid3dRule) -> String {
    format!("rule:{}", e.id)
}

/// 🔑️ The row id of a pinned, restricted or masked cell is the cell's own id, so picking it here selects the cell everywhere.
pub fn cell_target_id(x: u32, y: u32, z: u32) -> String {
    cell_key(x, y, z)
}
//#endregion 🔖️Targets

//#region ⚙️Solver
fn heuristic_label(locale: Locale, heuristic: Grid3dHeuristic) -> &'static str {
    match heuristic {
        Grid3dHeuristic::WeightedEntropy => text(locale, "Weighted entropy", "Gewichtete Entropie"),
        Grid3dHeuristic::Mrv => text(locale, "Fewest options first", "Wenigste Optionen zuerst"),
        Grid3dHeuristic::Scanline => text(locale, "Scanline", "Zeilenweise"),
    }
}

fn restart_label(locale: Locale, kind: Grid3dRestartKind) -> &'static str {
    match kind {
        Grid3dRestartKind::Never => text(locale, "Never", "Nie"),
        Grid3dRestartKind::Fixed => text(locale, "Fixed", "Fest"),
        Grid3dRestartKind::Geometric => text(locale, "Geometric", "Geometrisch"),
        Grid3dRestartKind::Luby => text(locale, "Luby", "Luby-Folge"),
    }
}

/// 🎛️ The `change-solver` argument bag that installs `solver` — every row of the section dispatches the whole settings so one activation is one undoable mutation.
fn solver_action(solver: &Grid3dSolver) -> UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    let text_value = |value: &str| semio_plugin::UiText::try_from_str(value).map(semio_plugin::UiValue::Text).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid3d solver text admission failed / Text des wfc-grid3d-Lösers nicht aufgenommen"));
    let mut map = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid3d solver map admission failed / Abbildung des wfc-grid3d-Lösers nicht aufgenommen"))?;
    let full = |_| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid3d solver map entry admission failed");
    map.push("heuristic".to_owned(), text_value(solver.heuristic.label())?).map_err(full)?;
    if let Some(budget) = solver.max_backtracks {
        map.push("maxBacktracks".to_owned(), semio_plugin::UiValue::Number(budget as f64)).map_err(full)?;
    }
    map.push("restart".to_owned(), text_value(solver.restart.kind.label())?).map_err(full)?;
    if let Some(base) = solver.restart.base {
        map.push("restartBase".to_owned(), semio_plugin::UiValue::Number(base as f64)).map_err(full)?;
    }
    if let Some(factor) = solver.restart.factor {
        map.push("restartFactor".to_owned(), semio_plugin::UiValue::Number(factor)).map_err(full)?;
    }
    map.push("maxAttempts".to_owned(), semio_plugin::UiValue::Number(f64::from(solver.max_attempts))).map_err(full)?;
    semio_plugin::ActionFactory::new(WFC_GRID3D_CONTROLLER_ID).action("change-solver", Some(semio_plugin::UiValue::Map(map.finish())))
}

fn restart_defaults(kind: Grid3dRestartKind) -> Grid3dRestart {
    match kind {
        Grid3dRestartKind::Never => Grid3dRestart { kind, base: None, factor: None },
        Grid3dRestartKind::Fixed | Grid3dRestartKind::Luby => Grid3dRestart { kind, base: Some(100), factor: None },
        Grid3dRestartKind::Geometric => Grid3dRestart { kind, base: Some(100), factor: Some(2.0) },
    }
}

/// 🎛️ The solver settings section: one activatable row per heuristic and restart kind (the current one marked), then the numeric settings as read-only rows whose edit form is the `change-solver` command.
pub fn solver_rows(solver: &Grid3dSolver, locale: Locale) -> UiAssemblyResult<semio_plugin::UiFixedList<semio_plugin::BuiltNode>> {
    let mark = |current: bool| current.then(|| "✓".to_owned());
    let mut rows = Vec::new();
    for heuristic in Grid3dHeuristic::ALL {
        let next = Grid3dSolver { heuristic, ..solver.clone() };
        rows.push(semio_plugin::tree_item_with_action(format!("{WFC_GRID3D_TREE_SOLVER}.heuristic.{}", heuristic.label()), format!("{}: {}", text(locale, "Heuristic", "Heuristik"), heuristic_label(locale, heuristic)).as_str(), mark(solver.heuristic == heuristic), solver_action(&next)?));
    }
    for kind in Grid3dRestartKind::ALL {
        let next = Grid3dSolver { restart: if solver.restart.kind == kind { solver.restart.clone() } else { restart_defaults(kind) }, ..solver.clone() };
        rows.push(semio_plugin::tree_item_with_action(format!("{WFC_GRID3D_TREE_SOLVER}.restart.{}", kind.label()), format!("{}: {}", text(locale, "Restart", "Neustart"), restart_label(locale, kind)).as_str(), mark(solver.restart.kind == kind), solver_action(&next)?));
    }
    let unlimited = text(locale, "unlimited", "unbegrenzt");
    rows.push(semio_plugin::tree_item_desc(format!("{WFC_GRID3D_TREE_SOLVER}.max-backtracks"), ui_label(text(locale, "Max backtracks", "Max. Rücksprünge"))?, Some(solver.max_backtracks.map_or_else(|| unlimited.to_owned(), |budget| budget.to_string()))));
    rows.push(semio_plugin::tree_item_desc(format!("{WFC_GRID3D_TREE_SOLVER}.restart-base"), ui_label(text(locale, "Restart base", "Neustart-Basis"))?, solver.restart.base.map(|base| base.to_string())));
    rows.push(semio_plugin::tree_item_desc(format!("{WFC_GRID3D_TREE_SOLVER}.restart-factor"), ui_label(text(locale, "Restart factor", "Neustart-Faktor"))?, solver.restart.factor.map(|factor| factor.to_string())));
    rows.push(semio_plugin::tree_item_desc(format!("{WFC_GRID3D_TREE_SOLVER}.max-attempts"), ui_label(text(locale, "Max attempts", "Max. Versuche"))?, Some(solver.max_attempts.to_string())));
    semio_plugin::ui_node_list(rows)
}
//#endregion ⚙️Solver

//#region 🔖️Render
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid3d artifact tree text admission failed / Text des wfc-grid3d-Artefaktbaums nicht aufgenommen"))
}

fn pick_item(id: String, label: String, description: Option<String>, icon: &str, granularity: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, ui_label(label)?, description)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(ui_text(icon)?);
        props.granularity = Some(ui_text(granularity)?);
    }
    Ok(node)
}

/// 🪟️ Every section is windowed — each entity list is unbounded — and carries only entity rows; the tree root carries the single `interactionSelect`.
pub fn render(snapshot: &Grid3dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_GRID3D_BODY_ARTIFACT);
    PanelTreeBuilder::new(WFC_GRID3D_TREE_NAMESPACE)?
        .window_section_or_placeholder(&windows, WFC_GRID3D_TREE_TILES, Some(ui_label(text(locale, "Tiles", "Kacheln"))?), true, &snapshot.tiles, |e| pick_item(tile_target_id(e), e.label.clone().unwrap_or_else(|| e.id.clone()), Some(format!("{} {}", text(locale, "Weight", "Gewicht"), e.weight)), "box", WFC_GRID3D_GRANULARITY_TILE), ui_label(text(locale, "No tiles yet.", "Noch keine Kacheln."))?)?
        .window_section(&windows, WFC_GRID3D_TREE_RULES, Some(ui_label(text(locale, "Rules", "Regeln"))?), true, &snapshot.rules, |e| rule_item(snapshot, locale, e))?
        .window_section(&windows, WFC_GRID3D_TREE_PINS, Some(ui_label(text(locale, "Pinned Cells", "Angeheftete Zellen"))?), true, &snapshot.pinned, |e| pick_item(cell_target_id(e.x, e.y, e.z), format!("({}, {}, {})", e.x, e.y, e.z), Some(tile_name(snapshot, &e.tile_id)), "pin", grid::INTERACTION_GRANULARITY_CELL))?
        .window_section(&windows, WFC_GRID3D_TREE_RESTRICTIONS, Some(ui_label(text(locale, "Restricted Cells", "Eingeschränkte Zellen"))?), true, &snapshot.restricted, |e| pick_item(cell_target_id(e.x, e.y, e.z), format!("({}, {}, {})", e.x, e.y, e.z), Some(e.tile_ids.iter().map(|id| tile_name(snapshot, id)).collect::<Vec<_>>().join(", ")), "list-filter", grid::INTERACTION_GRANULARITY_CELL))?
        .window_section(&windows, WFC_GRID3D_TREE_MASKS, Some(ui_label(text(locale, "Masked Cells", "Ausgeblendete Zellen"))?), true, &snapshot.masked, |e| pick_item(cell_target_id(e.x, e.y, e.z), format!("({}, {}, {})", e.x, e.y, e.z), None, "eye-off", grid::INTERACTION_GRANULARITY_CELL))?
        .section(WFC_GRID3D_TREE_SOLVER, Some(ui_label(text(locale, "Solver", "Solver"))?), false, solver_rows(&snapshot.solver, locale)?)?
        .interaction_domain(WFC_GRID3D_CONTROLLER_ID, grid::INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
