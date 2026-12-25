//! 📄️ WFC 2D slot-graph artifact panel — the artifact tree: slots, edges, tiles, rules.

use crate::protocol::{DomainTopology, InteractionTopology};
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dTile, Wfc2dTileMedia};
use crate::Wfc2dSnapshot;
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
pub const WFC_2D_BODY_ARTIFACT: &str = "wfc.wfc2d.artifact";
pub const WFC_2D_CONTROLLER_ID: &str = "s.wfc.wfc2d@1/*#editor";
/// 🕹️ The ONE selection domain every window, the tree and the inspector share: every target carries its `kind:` prefix, which the graph scene's interaction domain names too.
pub const WFC_2D_SLOT_DOMAIN: &str = "slot";
pub const WFC_2D_ENTITY_PREFIXES: [&str; 3] = ["edge:", "tile:", "rule:"];
pub const WFC_2D_SLOT_PREFIX: &str = "slot:";
pub const WFC_2D_TREE_NAMESPACE: &str = "wfc-wfc2d-artifact";
pub const WFC_2D_GRANULARITY_SLOT: &str = "node";
pub const WFC_2D_TREE_SLOTS: &str = "wfc-wfc2d-artifact.slots";
pub const WFC_2D_GRANULARITY_EDGE: &str = "edge";
pub const WFC_2D_TREE_EDGES: &str = "wfc-wfc2d-artifact.edges";
pub const WFC_2D_GRANULARITY_TILE: &str = "tile";
pub const WFC_2D_TREE_TILES: &str = "wfc-wfc2d-artifact.tiles";
pub const WFC_2D_GRANULARITY_RULE: &str = "rule";
pub const WFC_2D_TREE_RULES: &str = "wfc-wfc2d-artifact.rules";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_2D_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

/// 🕹️ Every entity of the artifact in one flat, non-transitive domain.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: WFC_2D_SLOT_DOMAIN.into(),
        label: LocalizedLabel::native("Slot graph", "Slot-Graph"),
        granularities: vec![
            GranularityDefinition { id: WFC_2D_GRANULARITY_SLOT.into(), label: LocalizedLabel::native("Slot", "Slot"), icon_id: "square-dashed".into() },
            GranularityDefinition { id: WFC_2D_GRANULARITY_EDGE.into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "spline".into() },
            GranularityDefinition { id: WFC_2D_GRANULARITY_TILE.into(), label: LocalizedLabel::native("Tile", "Kachel"), icon_id: "grid-2x2".into() },
            GranularityDefinition { id: WFC_2D_GRANULARITY_RULE.into(), label: LocalizedLabel::native("Rule", "Regel"), icon_id: "link".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: false },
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

/// 🎨️ What a tile looks like, in words.
pub fn media_text(locale: Locale, media: &Wfc2dTileMedia) -> &'static str {
    match media {
        Wfc2dTileMedia::Empty => text(locale, "no look", "ohne Aussehen"),
        Wfc2dTileMedia::Bitmap(_) => text(locale, "bitmap", "Bitmap"),
        Wfc2dTileMedia::Vector(_) => text(locale, "vector", "Vektor"),
        Wfc2dTileMedia::Image(_) => text(locale, "image", "Bild"),
    }
}

pub fn slot_target_id(e: &Wfc2dSlot) -> String {
    format!("{WFC_2D_SLOT_PREFIX}{}", e.id)
}

/// 🎯️ Selection targets as the editor reads them: a slot id is bare, every other entity keeps its `kind:` prefix.
pub fn editor_ids(targets: &[String]) -> Vec<String> {
    targets.iter().map(|target| target.strip_prefix(WFC_2D_SLOT_PREFIX).unwrap_or(target).to_string()).collect()
}

/// 🎯️ The selection target of one editor id, the inverse of [`editor_ids`].
pub fn target_of(id: &str) -> String {
    match WFC_2D_ENTITY_PREFIXES.iter().any(|prefix| id.starts_with(prefix)) {
        true => id.to_string(),
        false => format!("{WFC_2D_SLOT_PREFIX}{id}"),
    }
}

pub fn edge_target_id(e: &Wfc2dSlotEdge) -> String {
    format!("edge:{}", e.id)
}

pub fn tile_target_id(e: &Wfc2dTile) -> String {
    format!("tile:{}", e.id)
}

pub fn rule_target_id(e: &Wfc2dRule) -> String {
    format!("rule:{}", e.id)
}

/// 🧭️ The addressable ids of the `artifact` domain, in tree order — the framework validates every selection write against them.
pub fn interaction_topology(snapshot: &Wfc2dSnapshot) -> InteractionTopology {
    let mut ordered = Vec::new();
    ordered.extend(snapshot.slots.iter().map(|e| TopologyNode { id: slot_target_id(e), granularity: WFC_2D_GRANULARITY_SLOT.into(), parent: None }));
    ordered.extend(snapshot.edges.iter().map(|e| TopologyNode { id: edge_target_id(e), granularity: WFC_2D_GRANULARITY_EDGE.into(), parent: None }));
    ordered.extend(snapshot.tiles.iter().map(|e| TopologyNode { id: tile_target_id(e), granularity: WFC_2D_GRANULARITY_TILE.into(), parent: None }));
    ordered.extend(snapshot.rules.iter().map(|e| TopologyNode { id: rule_target_id(e), granularity: WFC_2D_GRANULARITY_RULE.into(), parent: None }));
    InteractionTopology { domains: [(WFC_2D_SLOT_DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}
//#endregion 🔖️Targets

//#region 🔖️Render
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc wfc2d artifact tree text admission failed"))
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
pub fn render(snapshot: &Wfc2dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_2D_BODY_ARTIFACT);
    let tile_name = |id: &str| snapshot.tiles.iter().find(|tile| tile.id == id).and_then(|tile| tile.label.clone()).unwrap_or_else(|| id.to_string());
    PanelTreeBuilder::new(WFC_2D_TREE_NAMESPACE)?
        .window_section_or_placeholder(&windows, WFC_2D_TREE_SLOTS, Some(ui_label(text(locale, "Slots", "Slots"))?), true, &snapshot.slots, |e| pick_item(slot_target_id(e), e.id.clone(), Some(format!("({}, {}) {} × {}", e.x, e.y, e.width, e.height)), "square-dashed", WFC_2D_GRANULARITY_SLOT), ui_label(text(locale, "No slots yet.", "Noch keine Slots."))?)?
        .window_section(&windows, WFC_2D_TREE_EDGES, Some(ui_label(text(locale, "Edges", "Kanten"))?), true, &snapshot.edges, |e| pick_item(edge_target_id(e), format!("{} → {}", e.from_slot_id, e.to_slot_id), Some(e.relation.clone()), "spline", WFC_2D_GRANULARITY_EDGE))?
        .window_section(&windows, WFC_2D_TREE_TILES, Some(ui_label(text(locale, "Tiles", "Kacheln"))?), true, &snapshot.tiles, |e| pick_item(tile_target_id(e), e.label.clone().unwrap_or_else(|| e.id.clone()), Some(format!("{} {} · {}", text(locale, "Weight", "Gewicht"), e.weight, media_text(locale, &e.media))), "grid-2x2", WFC_2D_GRANULARITY_TILE))?
        .window_section(&windows, WFC_2D_TREE_RULES, Some(ui_label(text(locale, "Rules", "Regeln"))?), true, &snapshot.rules, |e| pick_item(rule_target_id(e), format!("{} → {}", tile_name(&e.tile_a_id), tile_name(&e.tile_b_id)), Some(e.relation.iter().map(String::as_str).chain([if e.allowed { text(locale, "Allowed", "Erlaubt") } else { text(locale, "Forbidden", "Verboten") }]).collect::<Vec<_>>().join(" · ")), "link", WFC_2D_GRANULARITY_RULE))?
        .interaction_domain(WFC_2D_CONTROLLER_ID, WFC_2D_SLOT_DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
