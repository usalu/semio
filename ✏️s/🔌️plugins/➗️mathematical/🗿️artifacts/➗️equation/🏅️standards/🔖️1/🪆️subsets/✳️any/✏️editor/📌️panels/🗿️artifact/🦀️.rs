//! 📄️ Equation play app panel — the artifact tree: the graph's nodes and edges and the geometry's points, selectable.
//!
//! 🪟️ Every section is windowed through [`TreeWindows`]; rows carry a `granularity` and no binding of their
//! own, the tree root owns the single `interactionSelect` binding [`PanelTreeBuilder::interaction_domain`] stamps.

use crate::{EquationGeometry, EquationGraph};
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const MATH_PLAY_BODY_ARTIFACT: &str = "equation.play.artifact";
pub const MATH_PLAY_CONTROLLER_ID: &str = "s.mathematical.equation@1/*#editor";
pub const MATH_PLAY_INTERACTION_DOMAIN: &str = "equation";
pub const MATH_PLAY_ARTIFACT_ROOT: &str = "equation-play-artifact";
pub const MATH_PLAY_ARTIFACT_NODES: &str = "equation-play-artifact.nodes";
pub const MATH_PLAY_ARTIFACT_EDGES: &str = "equation-play-artifact.edges";
pub const MATH_PLAY_ARTIFACT_POINTS: &str = "equation-play-artifact.points";
pub const MATH_PLAY_GRANULARITY_NODE: &str = "node";
pub const MATH_PLAY_GRANULARITY_EDGE: &str = "edge";
pub const MATH_PLAY_GRANULARITY_POINT: &str = "point";
//#endregion 🔖️Constants

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete label set of the equation artifact panel.
    pub struct EquationArtifactLabels {
        nodes: native_en "Nodes", native_de "Knoten", reuse_en "Nodes", reuse_de "Knoten";
        edges: native_en "Edges", native_de "Kanten", reuse_en "Edges", reuse_de "Kanten";
        points: native_en "Points", native_de "Punkte", reuse_en "Points", reuse_de "Punkte";
        empty: native_en "(none)", native_de "(keine)", reuse_en "(none)", reuse_de "(keine)";
    }
}

/// 🗣️ Resolves the active label set from the canonical shared view state.
pub fn labels(view_state: &semio_plugin::ViewModel) -> &'static EquationArtifactLabels {
    semio_plugin::resolve_labels::<EquationArtifactLabels>(view_state)
}
//#endregion 🔖️Labels

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(MATH_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Interaction
/// 🕹️ The interaction domain of the equation: nodes and points are roots, every edge a child of its source node.
pub fn interaction_definition() -> semio_plugin::InteractionDefinition {
    use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
    semio_plugin::InteractionDefinition {
        id: MATH_PLAY_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Equation", "Gleichung"),
        granularities: vec![
            GranularityDefinition { id: MATH_PLAY_GRANULARITY_NODE.into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "box".into() },
            GranularityDefinition { id: MATH_PLAY_GRANULARITY_EDGE.into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "git-commit-horizontal".into() },
            GranularityDefinition { id: MATH_PLAY_GRANULARITY_POINT.into(), label: LocalizedLabel::native("Point", "Punkt"), icon_id: "circle-dot".into() },
        ],
        hierarchy: HierarchyProvider::Topology,
        hover: HoverSpec { transitive: true, ..HoverSpec::default() },
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
    }
}

/// 🌳️ The `equation` domain topology of a document, registered with the exact ids [`render`] keys its rows by.
pub fn interaction_topology(graph: &EquationGraph, geometry: &EquationGeometry) -> semio_plugin::InteractionTopology {
    use semio_plugin::TopologyNode;
    let nodes = graph.nodes.iter().map(|node| TopologyNode { id: node.id.clone(), granularity: MATH_PLAY_GRANULARITY_NODE.into(), parent: None });
    let edges = graph.edges.iter().map(|edge| TopologyNode { id: edge.id.clone(), granularity: MATH_PLAY_GRANULARITY_EDGE.into(), parent: Some(edge.source.clone()) });
    let points = (0..geometry.points.len()).map(|index| TopologyNode { id: point_id(index), granularity: MATH_PLAY_GRANULARITY_POINT.into(), parent: None });
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(MATH_PLAY_INTERACTION_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered: nodes.chain(edges).chain(points).collect() })]) }
}
//#endregion 🔖️Interaction

//#region 🔖️Render
/// 🕹️ The id of the `index`th geometry point — points are unkeyed in the document, so the position names them.
pub fn point_id(index: usize) -> String {
    format!("point-{index}")
}

fn ui_label(value: &str) -> UiAssemblyResult<semio_plugin::UiLabel> {
    semio_plugin::app::ui_label(value, "equation-artifact.label")
}

fn pick_item(id: &str, label: &str, description: Option<String>, granularity: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, label, description)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.granularity = Some(semio_plugin::UiText::try_from_str(granularity).ok_or_else(|| semio_plugin::ui_assembly_error("equation-artifact.granularity"))?);
    }
    Ok(node)
}

pub fn render(graph: &EquationGraph, geometry: &EquationGeometry, labels: &EquationArtifactLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let points: Vec<(String, String)> = geometry.points.iter().enumerate().map(|(index, point)| (point_id(index), format!("({}, {})", point.x, point.y))).collect();
    PanelTreeBuilder::new(MATH_PLAY_ARTIFACT_ROOT)?
        .window_section_or_placeholder(windows, MATH_PLAY_ARTIFACT_NODES, Some(ui_label(labels.nodes.as_str())?), true, &graph.nodes, |node| pick_item(&node.id, if node.label.is_empty() { &node.id } else { &node.label }, Some(node.id.clone()), MATH_PLAY_GRANULARITY_NODE), labels.empty.as_str())?
        .window_section_or_placeholder(windows, MATH_PLAY_ARTIFACT_EDGES, Some(ui_label(labels.edges.as_str())?), false, &graph.edges, |edge| pick_item(&edge.id, &format!("{} → {}", edge.source, edge.target), Some(edge.id.clone()), MATH_PLAY_GRANULARITY_EDGE), labels.empty.as_str())?
        .window_section_or_placeholder(windows, MATH_PLAY_ARTIFACT_POINTS, Some(ui_label(labels.points.as_str())?), false, &points, |(id, label)| pick_item(id, label, None, MATH_PLAY_GRANULARITY_POINT), labels.empty.as_str())?
        .interaction_domain(MATH_PLAY_CONTROLLER_ID, MATH_PLAY_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render
