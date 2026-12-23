//! 📄️ WFC 3D slot-graph artifact panel — the artifact tree: slots, edges, tiles, rules.

use crate::protocol::{DomainTopology, InteractionTopology};
use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, Wfc3dHeuristic, Wfc3dRestartKind, Wfc3dSolver};
use crate::Wfc3dSnapshot;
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
pub const WFC_3D_BODY_ARTIFACT: &str = "wfc.wfc3d.artifact";
pub const WFC_3D_CONTROLLER_ID: &str = "s.wfc.wfc3d@1/*#editor";
pub const WFC_3D_INTERACTION_DOMAIN: &str = "slot";
pub const WFC_3D_TREE_NAMESPACE: &str = "wfc-wfc3d-artifact";
pub const WFC_3D_GRANULARITY_SLOT: &str = "node";
pub const WFC_3D_TREE_SLOTS: &str = "wfc-wfc3d-artifact.slots";
pub const WFC_3D_GRANULARITY_EDGE: &str = "edge";
pub const WFC_3D_TREE_EDGES: &str = "wfc-wfc3d-artifact.edges";
pub const WFC_3D_GRANULARITY_TILE: &str = "tile";
pub const WFC_3D_TREE_TILES: &str = "wfc-wfc3d-artifact.tiles";
pub const WFC_3D_GRANULARITY_RULE: &str = "rule";
pub const WFC_3D_TREE_RULES: &str = "wfc-wfc3d-artifact.rules";
pub const WFC_3D_TREE_SOLVER: &str = "wfc-wfc3d-artifact.solver";
pub const WFC_3D_SOLVER_COMMAND: &str = "change-solver";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_3D_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

/// 🕹️ The one domain every window, this tree and the inspector pick through: slots, edges, tiles and rules, flat and
/// non-transitive. A slot's granularity is `node`, the graph canvas' own word for it.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: WFC_3D_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Slot graph", "Slot-Graph"),
        granularities: vec![
            GranularityDefinition { id: WFC_3D_GRANULARITY_SLOT.into(), label: LocalizedLabel::native("Slot", "Slot"), icon_id: "box-select".into() },
            GranularityDefinition { id: WFC_3D_GRANULARITY_EDGE.into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "spline".into() },
            GranularityDefinition { id: WFC_3D_GRANULARITY_TILE.into(), label: LocalizedLabel::native("Tile", "Kachel"), icon_id: "box".into() },
            GranularityDefinition { id: WFC_3D_GRANULARITY_RULE.into(), label: LocalizedLabel::native("Rule", "Regel"), icon_id: "link".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: true },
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

pub fn slot_target_id(e: &Slot3d) -> String {
    format!("slot:{}", e.id)
}

pub fn edge_target_id(e: &SlotEdge) -> String {
    format!("edge:{}", e.id)
}

pub fn tile_target_id(e: &Tile) -> String {
    format!("tile:{}", e.id)
}

pub fn rule_target_id(e: &GraphRule) -> String {
    format!("rule:{}", e.id)
}

/// 🧭️ The addressable ids of the shared domain, in tree order — the framework validates every selection write against them.
pub fn interaction_topology(snapshot: &Wfc3dSnapshot) -> InteractionTopology {
    let mut ordered = Vec::new();
    ordered.extend(snapshot.slots.iter().map(|e| TopologyNode { id: slot_target_id(e), granularity: WFC_3D_GRANULARITY_SLOT.into(), parent: None }));
    ordered.extend(snapshot.edges.iter().map(|e| TopologyNode { id: edge_target_id(e), granularity: WFC_3D_GRANULARITY_EDGE.into(), parent: None }));
    ordered.extend(snapshot.tiles.iter().map(|e| TopologyNode { id: tile_target_id(e), granularity: WFC_3D_GRANULARITY_TILE.into(), parent: None }));
    ordered.extend(snapshot.rules.iter().map(|e| TopologyNode { id: rule_target_id(e), granularity: WFC_3D_GRANULARITY_RULE.into(), parent: None }));
    InteractionTopology { domains: [(WFC_3D_INTERACTION_DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}
//#endregion 🔖️Targets

//#region ⚙️Solver
fn heuristic_label(locale: Locale, heuristic: Wfc3dHeuristic) -> &'static str {
    match heuristic {
        Wfc3dHeuristic::WeightedEntropy => text(locale, "Weighted entropy", "Gewichtete Entropie"),
        Wfc3dHeuristic::Mrv => text(locale, "Fewest options first", "Wenigste Optionen zuerst"),
        Wfc3dHeuristic::Scanline => text(locale, "Scanline", "Zeilenweise"),
    }
}

fn restart_label(locale: Locale, kind: Wfc3dRestartKind) -> &'static str {
    match kind {
        Wfc3dRestartKind::Never => text(locale, "Never", "Nie"),
        Wfc3dRestartKind::Fixed => text(locale, "Fixed", "Fest"),
        Wfc3dRestartKind::Geometric => text(locale, "Geometric", "Geometrisch"),
        Wfc3dRestartKind::Luby => text(locale, "Luby", "Luby"),
    }
}

/// ⚙️ The read-only solver settings plus one button row that opens the `change-solver` command form; the settings are authored only through that command.
pub fn solver_rows(solver: &Wfc3dSolver, locale: Locale) -> UiAssemblyResult<semio_plugin::UiFixedList<semio_plugin::BuiltNode>> {
    let row = |key: &str, en: &'static str, de: &'static str, value: String| semio_plugin::tree_item_desc(format!("{WFC_3D_TREE_SOLVER}.{key}"), ui_label(text(locale, en, de))?, Some(value));
    let unlimited = text(locale, "unlimited", "unbegrenzt");
    let restart = match (solver.restart.base, solver.restart.factor) {
        (Some(base), Some(factor)) => format!("{} ({base}, ×{factor})", restart_label(locale, solver.restart.kind)),
        (Some(base), None) => format!("{} ({base})", restart_label(locale, solver.restart.kind)),
        _ => restart_label(locale, solver.restart.kind).to_owned(),
    };
    let open = semio_plugin::tree_item_with_action(format!("{WFC_3D_TREE_SOLVER}.change"), ui_label(text(locale, "Change solver…", "Solver ändern …"))?, None, semio_plugin::ActionFactory::new(WFC_3D_CONTROLLER_ID).action(WFC_3D_SOLVER_COMMAND, None)?);
    semio_plugin::ui_node_list(vec![
        row("heuristic", "Heuristic", "Heuristik", heuristic_label(locale, solver.heuristic).to_owned()),
        row("max-backtracks", "Max backtracks", "Max. Rückschritte", solver.max_backtracks.map_or_else(|| unlimited.to_owned(), |budget| budget.to_string())),
        row("restart", "Restart", "Neustart", restart),
        row("max-attempts", "Max attempts", "Max. Versuche", solver.max_attempts.to_string()),
        open,
    ])
}
//#endregion ⚙️Solver

//#region 🔖️Render
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc wfc3d artifact tree text admission failed"))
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
pub fn render(snapshot: &Wfc3dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_3D_BODY_ARTIFACT);
    PanelTreeBuilder::new(WFC_3D_TREE_NAMESPACE)?
        .window_section_or_placeholder(&windows, WFC_3D_TREE_SLOTS, Some(ui_label(text(locale, "Slots", "Slots"))?), true, &snapshot.slots, |e| pick_item(slot_target_id(e), e.id.clone(), Some(format!("({}, {}, {}) {} × {} × {}", e.x, e.y, e.z, e.width, e.height, e.depth)), "box-select", WFC_3D_GRANULARITY_SLOT), ui_label(text(locale, "No slots yet.", "Noch keine Slots."))?)?
        .window_section(&windows, WFC_3D_TREE_EDGES, Some(ui_label(text(locale, "Edges", "Kanten"))?), true, &snapshot.edges, |e| pick_item(edge_target_id(e), format!("{} → {}", e.from_slot_id, e.to_slot_id), Some(e.relation.clone()), "spline", WFC_3D_GRANULARITY_EDGE))?
        .window_section(&windows, WFC_3D_TREE_TILES, Some(ui_label(text(locale, "Tiles", "Kacheln"))?), true, &snapshot.tiles, |e| pick_item(tile_target_id(e), e.label.clone().unwrap_or_else(|| e.id.clone()), Some(format!("{} {}", text(locale, "Weight", "Gewicht"), e.weight)), "box", WFC_3D_GRANULARITY_TILE))?
        .window_section(&windows, WFC_3D_TREE_RULES, Some(ui_label(text(locale, "Rules", "Regeln"))?), true, &snapshot.rules, |e| pick_item(rule_target_id(e), format!("{} → {}", e.tile_a_id, e.tile_b_id), Some(format!("{} · {}", e.relation.clone().unwrap_or_default(), if e.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") })), "link", WFC_3D_GRANULARITY_RULE))?
        .section(WFC_3D_TREE_SOLVER, Some(ui_label(text(locale, "Solver", "Solver"))?), false, solver_rows(&snapshot.solver, locale)?)?
        .interaction_domain(WFC_3D_CONTROLLER_ID, WFC_3D_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
