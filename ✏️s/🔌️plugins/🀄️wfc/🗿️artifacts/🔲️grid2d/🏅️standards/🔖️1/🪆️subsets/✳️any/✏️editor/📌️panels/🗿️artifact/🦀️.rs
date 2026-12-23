//! 📄️ WFC 2D grid artifact panel — the artifact tree: tiles, rules, pinned, restricted and masked cells, solver settings. Entity rows pick through the `cell` domain both panes and the inspector share.

use crate::protocol::{DomainTopology, InteractionTopology};
use crate::editor::grid2d::cells;
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcCell2d, WfcPinnedCell2d, WfcRestrictedCell2d, WfcTile2d};
use crate::Grid2dSnapshot;
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::MergeMode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::TopologyNode;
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
pub const WFC_GRID2D_BODY_ARTIFACT: &str = "wfc.grid2d.artifact";
pub const WFC_GRID2D_CONTROLLER_ID: &str = "s.wfc.grid2d@1/*#editor";
pub const WFC_GRID2D_TREE_NAMESPACE: &str = "wfc-grid2d-artifact";
pub const WFC_GRID2D_TREE_TILES: &str = "wfc-grid2d-artifact.tiles";
pub const WFC_GRID2D_TREE_RULES: &str = "wfc-grid2d-artifact.rules";
pub const WFC_GRID2D_TREE_PINS: &str = "wfc-grid2d-artifact.pins";
pub const WFC_GRID2D_TREE_RESTRICTIONS: &str = "wfc-grid2d-artifact.restrictions";
pub const WFC_GRID2D_TREE_MASKS: &str = "wfc-grid2d-artifact.masks";
pub const WFC_GRID2D_TREE_SOLVER: &str = "wfc-grid2d-artifact.solver";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_GRID2D_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

/// 🕹️ The one interaction domain of the artifact: cells, tiles and rules, flat and non-transitive.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: cells::DOMAIN.into(),
        label: LocalizedLabel::native("Grid", "Raster"),
        granularities: vec![
            GranularityDefinition { id: cells::GRANULARITY_CELL.into(), label: LocalizedLabel::native("Cell", "Zelle"), icon_id: "square".into() },
            GranularityDefinition { id: cells::GRANULARITY_TILE.into(), label: LocalizedLabel::native("Tile", "Kachel"), icon_id: "grid-2x2".into() },
            GranularityDefinition { id: cells::GRANULARITY_RULE.into(), label: LocalizedLabel::native("Rule", "Regel"), icon_id: "link".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: false },
    }
}
//#endregion 🔖️Definition

//#region 🔖️Targets
pub(super) fn text(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

/// 🧭️ The compass name of a rule direction.
pub fn direction_name(direction: crate::schema::snapshot::WfcDirection2d, locale: Locale) -> &'static str {
    use crate::schema::snapshot::WfcDirection2d;
    match direction {
        WfcDirection2d::Left => text(locale, "West", "Westen"),
        WfcDirection2d::Right => text(locale, "East", "Osten"),
        WfcDirection2d::Top => text(locale, "North", "Norden"),
        WfcDirection2d::Bottom => text(locale, "South", "Süden"),
    }
}

pub fn tile_target_id(e: &WfcTile2d) -> String {
    cells::tile_target_id(&e.id)
}

pub fn rule_target_id(e: &WfcAdjacencyRule2d) -> String {
    cells::rule_target_id(&e.id)
}

pub fn pin_target_id(e: &WfcPinnedCell2d) -> String {
    cells::cell_id(e.x, e.y)
}

pub fn restriction_target_id(e: &WfcRestrictedCell2d) -> String {
    cells::cell_id(e.x, e.y)
}

pub fn mask_target_id(e: &WfcCell2d) -> String {
    cells::cell_id(e.x, e.y)
}

/// 🗂️ The pins and restrictions that get a row of their own: a cell is listed once, a mask outranking a pin outranking a restriction.
pub fn listed(snapshot: &Grid2dSnapshot) -> (Vec<WfcPinnedCell2d>, Vec<WfcRestrictedCell2d>) {
    let mut seen: std::collections::HashSet<(u32, u32)> = snapshot.masked.iter().map(|cell| (cell.x, cell.y)).collect();
    let pins = snapshot.pinned.iter().filter(|cell| seen.insert((cell.x, cell.y))).cloned().collect();
    let restrictions = snapshot.restricted.iter().filter(|cell| seen.insert((cell.x, cell.y))).cloned().collect();
    (pins, restrictions)
}

/// 🧭️ The addressable ids of the `cell` domain: tiles, rules and every cell of the grid — the framework validates every selection write against them.
pub fn interaction_topology(snapshot: &Grid2dSnapshot) -> InteractionTopology {
    let node = |id: String, granularity: &str| TopologyNode { id, granularity: granularity.into(), parent: None };
    let mut ordered = Vec::new();
    ordered.extend(snapshot.tiles.iter().map(|e| node(tile_target_id(e), cells::GRANULARITY_TILE)));
    ordered.extend(snapshot.rules.iter().map(|e| node(rule_target_id(e), cells::GRANULARITY_RULE)));
    ordered.extend((0..snapshot.height).flat_map(|y| (0..snapshot.width).map(move |x| node(cells::cell_id(x, y), cells::GRANULARITY_CELL))));
    InteractionTopology { domains: [(cells::DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}
//#endregion 🔖️Targets

//#region 🔖️Render
pub(super) fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

pub(super) fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid2d artifact tree text admission failed"))
}

pub(super) fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "wfc grid2d artifact tree admission failed")
}

pub(super) fn action_args(values: Vec<(&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(capacity)?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| capacity())?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

pub(super) fn action_text(value: &str) -> UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value).map(semio_plugin::UiValue::Text).ok_or_else(capacity)
}

/// 🎬️ One row action: activating it dispatches `command` with `values` through the artifact's editor controller; a verb whose required arguments are still missing opens its staged form with the supplied ones filled in.
pub(super) fn action_item(key: String, label: &str, command: &str, values: Vec<(&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let target = semio_plugin::ActionFactory::new(WFC_GRID2D_CONTROLLER_ID).action(command, Some(action_args(values)?))?;
    semio_ui_contract::tree_item(ui_label(label)?).try_id(key).map_err(|_| capacity())?.target(semio_plugin::activation_target(target)?).try_build().map_err(|_| capacity())
}

pub(super) fn pick_item(id: String, label: String, description: Option<String>, icon: &str, granularity: &str, actions: Vec<semio_plugin::BuiltNode>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut builder = semio_ui_contract::tree_item(ui_label(UiText::clipped(&label).as_str())?).try_id(id).map_err(|_| capacity())?;
    if let Some(description) = description {
        builder = builder.description(UiText::clipped(&description));
    }
    for action in actions {
        builder = builder.try_child(action).map_err(|_| capacity())?;
    }
    let mut node = builder.try_build().map_err(|_| capacity())?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(ui_text(icon)?);
        props.granularity = Some(ui_text(granularity)?);
    }
    Ok(node)
}

fn tile_actions(tile: &WfcTile2d, locale: Locale) -> UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
    let id = || action_text(&tile.id);
    Ok(vec![
        action_item(format!("{}.rename", tile_target_id(tile)), text(locale, "Rename…", "Umbenennen …"), "change-tile-label", vec![("id", id()?)])?,
        action_item(format!("{}.media", tile_target_id(tile)), text(locale, "Change colour…", "Farbe ändern …"), "change-tile-media", vec![("id", id()?)])?,
        action_item(format!("{}.delete", tile_target_id(tile)), text(locale, "Delete tile", "Kachel löschen"), "delete-tile", vec![("id", id()?)])?,
    ])
}

fn rule_actions(rule: &WfcAdjacencyRule2d, locale: Locale) -> UiAssemblyResult<Vec<semio_plugin::BuiltNode>> {
    let id = || action_text(&rule.id);
    let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_token(rule.direction);
    Ok(vec![
        action_item(
            format!("{}.toggle", rule_target_id(rule)),
            if rule.allowed { text(locale, "Forbid pair", "Paar verbieten") } else { text(locale, "Allow pair", "Paar erlauben") },
            "change-rule",
            vec![("id", id()?), ("direction", action_text(direction)?), ("allowed", semio_plugin::UiValue::Bool(!rule.allowed))],
        )?,
        action_item(format!("{}.delete", rule_target_id(rule)), text(locale, "Delete rule", "Regel löschen"), "delete-rule", vec![("id", id()?)])?,
    ])
}

/// 🎛️ The four solver settings, each opening the solver form filled with the current values.
fn solver_rows(snapshot: &Grid2dSnapshot, locale: Locale) -> UiAssemblyResult<Vec<(&'static str, String, String)>> {
    let solver = &snapshot.solver;
    Ok(vec![
        ("heuristic", text(locale, "Cell choice", "Zellwahl").to_string(), solver.heuristic.label().to_string()),
        ("backtracks", text(locale, "Backtrack budget", "Rücksprungbudget").to_string(), solver.max_backtracks.map_or_else(|| text(locale, "Unlimited", "Unbegrenzt").to_string(), |budget| budget.to_string())),
        ("restart", text(locale, "Restart", "Neustart").to_string(), solver.restart.kind.label().to_string()),
        ("attempts", text(locale, "Attempts", "Versuche").to_string(), solver.max_attempts.to_string()),
    ])
}

fn solver_item(snapshot: &Grid2dSnapshot, row: &(&'static str, String, String), locale: Locale) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let solver = &snapshot.solver;
    let key = format!("{WFC_GRID2D_TREE_SOLVER}.{}", row.0);
    let mut values = vec![("heuristic", action_text(solver.heuristic.label())?), ("restart", action_text(solver.restart.kind.label())?), ("maxAttempts", semio_plugin::UiValue::Number(f64::from(solver.max_attempts).into()))];
    if let Some(base) = solver.restart.base {
        values.push(("restartBase", semio_plugin::UiValue::Number((base as f64).into())));
    }
    if let Some(factor) = solver.restart.factor {
        values.push(("restartFactor", semio_plugin::UiValue::Number(factor.into())));
    }
    if let Some(budget) = solver.max_backtracks {
        values.push(("maxBacktracks", semio_plugin::UiValue::Number((budget as f64).into())));
    }
    let change = action_item(format!("{key}.change"), text(locale, "Change…", "Ändern …"), "change-solver", values)?;
    semio_ui_contract::tree_item(ui_label(&row.1)?).try_id(key).map_err(|_| capacity())?.description(ui_text(&row.2)?).try_child(change).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

/// 🪟️ Every section is windowed — each entity list is unbounded; the tree root carries the single `interactionSelect`.
pub fn render(snapshot: &Grid2dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_GRID2D_BODY_ARTIFACT);
    let (pins, restrictions) = listed(snapshot);
    let settings = solver_rows(snapshot, locale)?;
    PanelTreeBuilder::new(WFC_GRID2D_TREE_NAMESPACE)?
        .window_section_or_placeholder(&windows, WFC_GRID2D_TREE_TILES, Some(ui_label(text(locale, "Tiles", "Kacheln"))?), true, &snapshot.tiles, |e| pick_item(tile_target_id(e), e.label.clone().unwrap_or_else(|| e.id.clone()), Some(format!("{} {}", text(locale, "Weight", "Gewicht"), e.weight)), "grid-2x2", cells::GRANULARITY_TILE, tile_actions(e, locale)?), ui_label(text(locale, "No tiles yet.", "Noch keine Kacheln."))?)?
        .window_section(&windows, WFC_GRID2D_TREE_RULES, Some(ui_label(text(locale, "Rules", "Regeln"))?), true, &snapshot.rules, |e| pick_item(rule_target_id(e), format!("{} → {}", e.tile_a_id, e.tile_b_id), Some(format!("{} · {}", direction_name(e.direction, locale), if e.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") })), "link", cells::GRANULARITY_RULE, rule_actions(e, locale)?))?
        .window_section(&windows, WFC_GRID2D_TREE_PINS, Some(ui_label(text(locale, "Pinned Cells", "Angeheftete Zellen"))?), true, &pins, |e| pick_item(pin_target_id(e), format!("({}, {})", e.x, e.y), Some(e.tile_id.clone()), "pin", cells::GRANULARITY_CELL, Vec::new()))?
        .window_section(&windows, WFC_GRID2D_TREE_RESTRICTIONS, Some(ui_label(text(locale, "Restricted Cells", "Eingeschränkte Zellen"))?), true, &restrictions, |e| pick_item(restriction_target_id(e), format!("({}, {})", e.x, e.y), Some(e.tile_ids.join(", ")), "filter", cells::GRANULARITY_CELL, Vec::new()))?
        .window_section(&windows, WFC_GRID2D_TREE_MASKS, Some(ui_label(text(locale, "Masked Cells", "Ausgeblendete Zellen"))?), true, &snapshot.masked, |e| pick_item(mask_target_id(e), format!("({}, {})", e.x, e.y), None, "eye-off", cells::GRANULARITY_CELL, Vec::new()))?
        .window_section(&windows, WFC_GRID2D_TREE_SOLVER, Some(ui_label(text(locale, "Solver", "Solver"))?), true, &settings, |row| solver_item(snapshot, row, locale))?
        .interaction_domain(WFC_GRID2D_CONTROLLER_ID, cells::DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
