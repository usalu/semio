//! 📄️ Playground panel — the artifact tree: the document's one `schema` text as its structural entities, one selectable row per line.
//!
//! 🪟️ The line section is windowed through [`TreeWindows`]; rows carry a `granularity` and no binding of their
//! own, the tree root owns the single `interactionSelect` binding [`PanelTreeBuilder::interaction_domain`] stamps.

use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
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
pub const PLAYGROUND_BODY_ARTIFACT: &str = "playground.artifact";
pub const PLAYGROUND_CONTROLLER_ID: &str = "s.demonstrator.playground@1/*#editor";
pub const PLAYGROUND_INTERACTION_DOMAIN: &str = "lines";
pub const PLAYGROUND_GRANULARITY_LINE: &str = "line";
pub const PLAYGROUND_ARTIFACT_ROOT: &str = "playground-artifact";
pub const PLAYGROUND_ARTIFACT_LINES: &str = "playground-artifact.lines";
pub const PLAYGROUND_LINE_LABEL_CHARS: usize = 64;
//#endregion 🔖️Constants

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete label set of the playground artifact panel.
    pub struct PlaygroundArtifactLabels {
        lines: native_en "Lines", native_de "Zeilen", reuse_en "Lines", reuse_de "Zeilen";
        blank: native_en "(blank line)", native_de "(leere Zeile)", reuse_en "(blank line)", reuse_de "(leere Zeile)";
        empty: native_en "(empty document)", native_de "(leeres Dokument)", reuse_en "(empty document)", reuse_de "(leeres Dokument)";
    }
}

/// 🗣️ Resolves the active label set from the canonical shared view state.
pub fn labels(view_state: &semio_plugin::ViewModel) -> &'static PlaygroundArtifactLabels {
    semio_plugin::resolve_labels::<PlaygroundArtifactLabels>(view_state)
}
//#endregion 🔖️Labels

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(PLAYGROUND_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Interaction
/// 🕹️ The id of the `index`th line — the document is one text blob, so the line position names its structural entity.
pub fn line_id(index: usize) -> String {
    format!("line-{index}")
}

/// 🕹️ The interaction domain of the playground: every line is a root entity.
pub fn interaction_definition() -> semio_plugin::InteractionDefinition {
    use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
    semio_plugin::InteractionDefinition {
        id: PLAYGROUND_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Lines", "Zeilen"),
        granularities: vec![GranularityDefinition { id: PLAYGROUND_GRANULARITY_LINE.into(), label: LocalizedLabel::native("Line", "Zeile"), icon_id: "text".into() }],
        hierarchy: HierarchyProvider::Topology,
        hover: HoverSpec { transitive: false, ..HoverSpec::default() },
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
    }
}

/// 🌳️ The `lines` domain topology of a document, registered with the exact ids [`render`] keys its rows by.
pub fn interaction_topology(document: &PlaygroundSnapshot) -> semio_plugin::InteractionTopology {
    let ordered = (0..document.schema.lines().count()).map(|index| semio_plugin::TopologyNode { id: line_id(index), granularity: PLAYGROUND_GRANULARITY_LINE.into(), parent: None }).collect();
    semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(PLAYGROUND_INTERACTION_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })]) }
}
//#endregion 🔖️Interaction

//#region 🔖️Render
fn ui_label(value: &str) -> UiAssemblyResult<semio_plugin::UiLabel> {
    semio_plugin::app::ui_label(value, "playground-artifact.label")
}

pub(crate) fn line_label(line: &str, labels: &PlaygroundArtifactLabels) -> String {
    let trimmed = line.trim();
    match trimmed.chars().count() {
        0 => labels.blank.as_str().to_string(),
        count if count > PLAYGROUND_LINE_LABEL_CHARS => trimmed.chars().take(PLAYGROUND_LINE_LABEL_CHARS - 1).chain(['…']).collect(),
        _ => trimmed.to_string(),
    }
}

fn line_item(id: &str, label: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, label, None)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.granularity = Some(semio_plugin::UiText::try_from_str(PLAYGROUND_GRANULARITY_LINE).ok_or_else(|| semio_plugin::ui_assembly_error("playground-artifact.granularity"))?);
    }
    Ok(node)
}

pub fn render(document: &PlaygroundSnapshot, labels: &PlaygroundArtifactLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let lines: Vec<(String, String)> = document.schema.lines().enumerate().map(|(index, line)| (line_id(index), line_label(line, labels))).collect();
    PanelTreeBuilder::new(PLAYGROUND_ARTIFACT_ROOT)?
        .window_section_or_placeholder(windows, PLAYGROUND_ARTIFACT_LINES, Some(ui_label(labels.lines.as_str())?), true, &lines, |(id, label)| line_item(id, label), labels.empty.as_str())?
        .interaction_domain(PLAYGROUND_CONTROLLER_ID, PLAYGROUND_INTERACTION_DOMAIN)?
        .build()
}
//#endregion 🔖️Render
