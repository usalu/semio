//! 🌳️ The artifact tab every stdio editor declares: a Workbench tab whose body is only the artifact's entity tree, bound to one interaction domain.

use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, PanelGroup, PanelTabDefinition, PanelTabKind, SelectionMethod, SelectionMode, SelectionSpec};
use semio_plugin::{FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_locale::LocalizedLabel;

/// 🪪️ The body key the artifact tab renders; the editor's `render` answers it with the artifact tree kit.
pub const ARTIFACT_TREE_BODY_KEY: &str = "s.stdio.artifact-tree";
/// 🕹️ The interaction domain whose selection and hover the artifact tree stamps.
pub const ARTIFACT_TREE_DOMAIN: &str = "artifact-tree";
/// 🎯️ The one granularity every artifact tree row is a pick target of.
pub const ARTIFACT_TREE_GRANULARITY: &str = "entity";

/// 🗂️ The artifact tab: framework-identified, Workbench-grouped, one body.
pub fn artifact_tree_tab() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(ARTIFACT_TREE_BODY_KEY.into()),
        children: Vec::new(),
    }
}

/// 🧭️ The interaction domain of the artifact tree: rows are entities, the hierarchy is the rendered tree, picking selects.
pub fn artifact_tree_interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: ARTIFACT_TREE_DOMAIN.into(),
        label: LocalizedLabel::native("Artifact", "Artefakt"),
        granularities: vec![GranularityDefinition { id: ARTIFACT_TREE_GRANULARITY.into(), label: LocalizedLabel::native("Entity", "Entität"), icon_id: "circle".into() }],
        hierarchy: HierarchyProvider::UiTree,
        hover: HoverSpec::default(),
        selection: SelectionSpec {
            modes: vec![SelectionMode::Multiple, SelectionMode::Single],
            methods: vec![SelectionMethod::Pick],
            merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
            transitive: false,
            broadcast: true,
        },
    }
}

/// 🧰️ Declares the artifact tab and its interaction domain on an editor manifest.
pub fn artifact_tree_with(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    builder.panel_tab_def(artifact_tree_tab()).interaction(artifact_tree_interaction())
}
