//! 📄️ WFC 2D grid artifact panel — the artifact tree: tiles, rules, pinned cells, masked cells.

use crate::protocol::{DomainTopology, InteractionTopology};
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcCell2d, WfcHeuristic2d, WfcPinnedCell2d, WfcRestartKind2d, WfcSolver2d, WfcTile2d};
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
pub const WFC_GRID2D_INTERACTION_ARTIFACT: &str = "artifact";
pub const WFC_GRID2D_TREE_NAMESPACE: &str = "wfc-grid2d-artifact";
pub const WFC_GRID2D_GRANULARITY_TILE: &str = "tile";
pub const WFC_GRID2D_TREE_TILES: &str = "wfc-grid2d-artifact.tiles";
pub const WFC_GRID2D_GRANULARITY_RULE: &str = "rule";
pub const WFC_GRID2D_TREE_RULES: &str = "wfc-grid2d-artifact.rules";
pub const WFC_GRID2D_GRANULARITY_PIN: &str = "pin";
pub const WFC_GRID2D_TREE_PINS: &str = "wfc-grid2d-artifact.pins";
pub const WFC_GRID2D_GRANULARITY_MASK: &str = "mask";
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

/// 🕹️ The one domain this tree picks through: every entity row of the artifact, flat and non-transitive.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: WFC_GRID2D_INTERACTION_ARTIFACT.into(),
        label: LocalizedLabel::native("Artifact", "Artefakt"),
        granularities: vec![
            GranularityDefinition { id: WFC_GRID2D_GRANULARITY_TILE.into(), label: LocalizedLabel::native("Tile", "Kachel"), icon_id: "grid-2x2".into() },
            GranularityDefinition { id: WFC_GRID2D_GRANULARITY_RULE.into(), label: LocalizedLabel::native("Rule", "Regel"), icon_id: "link".into() },
            GranularityDefinition { id: WFC_GRID2D_GRANULARITY_PIN.into(), label: LocalizedLabel::native("Pin", "Anheftung"), icon_id: "pin".into() },
            GranularityDefinition { id: WFC_GRID2D_GRANULARITY_MASK.into(), label: LocalizedLabel::native("Mask", "Ausblendung"), icon_id: "eye-off".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: false },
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

pub fn tile_target_id(e: &WfcTile2d) -> String {
    format!("tile:{}", e.id)
}

pub fn rule_target_id(e: &WfcAdjacencyRule2d) -> String {
    format!("rule:{}", e.id)
}

pub fn pin_target_id(e: &WfcPinnedCell2d) -> String {
    format!("pin:{}:{}", e.x, e.y)
}

pub fn mask_target_id(e: &WfcCell2d) -> String {
    format!("mask:{}:{}", e.x, e.y)
}

/// 🧭️ The addressable ids of the `artifact` domain, in tree order — the framework validates every selection write against them.
pub fn interaction_topology(snapshot: &Grid2dSnapshot) -> InteractionTopology {
    let mut ordered = Vec::new();
    ordered.extend(snapshot.tiles.iter().map(|e| TopologyNode { id: tile_target_id(e), granularity: WFC_GRID2D_GRANULARITY_TILE.into(), parent: None }));
    ordered.extend(snapshot.rules.iter().map(|e| TopologyNode { id: rule_target_id(e), granularity: WFC_GRID2D_GRANULARITY_RULE.into(), parent: None }));
    ordered.extend(snapshot.pinned.iter().map(|e| TopologyNode { id: pin_target_id(e), granularity: WFC_GRID2D_GRANULARITY_PIN.into(), parent: None }));
    ordered.extend(snapshot.masked.iter().map(|e| TopologyNode { id: mask_target_id(e), granularity: WFC_GRID2D_GRANULARITY_MASK.into(), parent: None }));
    InteractionTopology { domains: [(WFC_GRID2D_INTERACTION_ARTIFACT.to_string(), DomainTopology { ordered })].into_iter().collect() }
}
//#endregion 🔖️Targets

//#region 🔖️Render
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc grid2d artifact tree text admission failed"))
}

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "wfc grid2d artifact tree admission failed")
}

fn action_args(values: Vec<(&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(capacity)?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| capacity())?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

fn action_text(value: &str) -> UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value).map(semio_plugin::UiValue::Text).ok_or_else(capacity)
}

/// 🎬️ One row action: activating it dispatches `command` with `values` through the artifact's editor controller; a verb whose required arguments are still missing opens its staged form with the supplied ones filled in.
fn action_item(key: String, label: &str, command: &str, values: Vec<(&'static str, semio_plugin::UiValue)>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let target = semio_plugin::ActionFactory::new(WFC_GRID2D_CONTROLLER_ID).action(command, Some(action_args(values)?))?;
    semio_ui_contract::tree_item(ui_label(label)?).try_id(key).map_err(|_| capacity())?.target(semio_plugin::activation_target(target)?).try_build().map_err(|_| capacity())
}

fn pick_item(id: String, label: String, description: Option<String>, icon: &str, granularity: &str, actions: Vec<semio_plugin::BuiltNode>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut builder = semio_ui_contract::tree_item(ui_label(label)?).try_id(id).map_err(|_| capacity())?;
    if let Some(description) = description {
        builder = builder.description(ui_text(&description)?);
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

/// 🎛️ The solver settings as the section's rows, each `(key, label, value)` in display order; a row activates `change-solver` pre-filled with every current setting, so the form edits one value and keeps the rest.
fn solver_rows(solver: &WfcSolver2d, locale: Locale) -> Vec<(&'static str, &'static str, String)> {
    let heuristic = match solver.heuristic {
        WfcHeuristic2d::WeightedEntropy => text(locale, "Weighted entropy", "Gewichtete Entropie"),
        WfcHeuristic2d::Mrv => text(locale, "Fewest options first", "Wenigste Optionen zuerst"),
        WfcHeuristic2d::Scanline => text(locale, "Row by row", "Zeile für Zeile"),
    };
    let restart = match solver.restart.kind {
        WfcRestartKind2d::Never => text(locale, "Never", "Nie").to_owned(),
        WfcRestartKind2d::Fixed => format!("{} {}", text(locale, "Fixed every", "Fest alle"), solver.restart.base.unwrap_or(1)),
        WfcRestartKind2d::Luby => format!("{} {}", text(locale, "Luby unit", "Luby-Einheit"), solver.restart.base.unwrap_or(1)),
        WfcRestartKind2d::Geometric => format!("{} {} × {}", text(locale, "Geometric from", "Geometrisch ab"), solver.restart.base.unwrap_or(1), solver.restart.factor.unwrap_or(2.0)),
    };
    let budget = solver.max_backtracks.map_or_else(|| text(locale, "Unlimited", "Unbegrenzt").to_owned(), |budget| budget.to_string());
    vec![
        ("heuristic", text(locale, "Cell choice", "Zellwahl"), heuristic.to_owned()),
        ("backtracks", text(locale, "Backtrack budget", "Rückschritt-Budget"), budget),
        ("restart", text(locale, "Restart", "Neustart"), restart),
        ("attempts", text(locale, "Attempts", "Versuche"), solver.max_attempts.to_string()),
    ]
}

fn solver_values(solver: &WfcSolver2d) -> UiAssemblyResult<Vec<(&'static str, semio_plugin::UiValue)>> {
    let mut values = vec![("heuristic", action_text(solver.heuristic.label())?), ("restart", action_text(solver.restart.kind.label())?), ("maxAttempts", semio_plugin::UiValue::Number(f64::from(solver.max_attempts)))];
    if let Some(budget) = solver.max_backtracks {
        values.push(("maxBacktracks", semio_plugin::UiValue::Number(budget as f64)));
    }
    if let Some(base) = solver.restart.base {
        values.push(("restartBase", semio_plugin::UiValue::Number(base as f64)));
    }
    if let Some(factor) = solver.restart.factor {
        values.push(("restartFactor", semio_plugin::UiValue::Number(factor)));
    }
    Ok(values)
}

/// 🪟️ Every section is windowed — each entity list is unbounded — and carries only entity rows; the tree root carries the single `interactionSelect`.
pub fn render(snapshot: &Grid2dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_GRID2D_BODY_ARTIFACT);
    PanelTreeBuilder::new(WFC_GRID2D_TREE_NAMESPACE)?
        .window_section_or_placeholder(&windows, WFC_GRID2D_TREE_TILES, Some(ui_label(text(locale, "Tiles", "Kacheln"))?), true, &snapshot.tiles, |e| pick_item(tile_target_id(e), e.label.clone().unwrap_or_else(|| e.id.clone()), Some(format!("{} {}", text(locale, "Weight", "Gewicht"), e.weight)), "grid-2x2", WFC_GRID2D_GRANULARITY_TILE, tile_actions(e, locale)?), ui_label(text(locale, "No tiles yet.", "Noch keine Kacheln."))?)?
        .window_section(&windows, WFC_GRID2D_TREE_RULES, Some(ui_label(text(locale, "Rules", "Regeln"))?), true, &snapshot.rules, |e| pick_item(rule_target_id(e), format!("{} → {}", e.tile_a_id, e.tile_b_id), Some(format!("{:?} · {}", e.direction, if e.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") })), "link", WFC_GRID2D_GRANULARITY_RULE, rule_actions(e, locale)?))?
        .window_section(&windows, WFC_GRID2D_TREE_PINS, Some(ui_label(text(locale, "Pinned Cells", "Angeheftete Zellen"))?), true, &snapshot.pinned, |e| pick_item(pin_target_id(e), format!("({}, {})", e.x, e.y), Some(e.tile_id.clone()), "pin", WFC_GRID2D_GRANULARITY_PIN, Vec::new()))?
        .window_section(&windows, WFC_GRID2D_TREE_MASKS, Some(ui_label(text(locale, "Masked Cells", "Ausgeblendete Zellen"))?), true, &snapshot.masked, |e| pick_item(mask_target_id(e), format!("({}, {})", e.x, e.y), None, "eye-off", WFC_GRID2D_GRANULARITY_MASK, Vec::new()))?
        .window_section(&windows, WFC_GRID2D_TREE_SOLVER, Some(ui_label(text(locale, "Solver", "Löser"))?), true, &solver_rows(&snapshot.solver, locale), |(key, label, value)| action_item(format!("solver:{key}"), &format!("{label}: {value}"), "change-solver", solver_values(&snapshot.solver)?))?
        .interaction_domain(WFC_GRID2D_CONTROLLER_ID, WFC_GRID2D_INTERACTION_ARTIFACT)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
