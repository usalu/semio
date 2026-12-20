//! 🔍️ Flow play app panel — the active selection's inspector.

use crate::editor::flow::terminology::FlowPlayLabels;
use crate::schema::widget_id;
use semio_framework_artifact_flow_flow::{widget_display_meta, FlowSnapshotSource};
use semio_ui_contract::Label;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

/// 🏷️ Converts inspector chrome titles into the panel builder's `Label`.
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.inspection", error))
}

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_INSPECTOR: &str = "flow.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(FLOW_PLAY_BODY_INSPECTOR.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔍️ Inspects selected widgets from the live graph source.
pub fn render(source: &dyn FlowSnapshotSource, selection: &[String], labels: &FlowPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let widgets: Vec<_> = selection.iter().filter_map(|id| source.widgets().iter().find(|widget| widget_id(widget) == id.as_str())).collect();
    PanelTreeBuilder::new("flow-play-inspector")?
        .window_section_or_placeholder(
            windows,
            "flow-play-inspector",
            Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?),
            true,
            &widgets,
            |widget| {
                let id = widget_id(widget);
                let (name, _, _) = widget_display_meta(widget, &flow::flow_neuron_kind_infos_ref());
                let label = if name.is_empty() { id.to_string() } else { format!("{name} ({id})") };
                semio_plugin::tree_item(&format!("flow-play-inspector.node.{id}"), label)
            },
            ui_label(labels.no_selection.as_str())?,
        )?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
