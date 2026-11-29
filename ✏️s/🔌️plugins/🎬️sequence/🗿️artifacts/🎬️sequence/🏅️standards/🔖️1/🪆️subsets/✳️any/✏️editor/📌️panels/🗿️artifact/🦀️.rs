//! 📄️ Sequence play app panel — the document tree: steps (with control-flow slot nesting) and edges.

use crate::editor::sequence::terminology::SequenceLabels;
use crate::editor::sequence::host::{control_slots, is_control_kind};
use crate::editor::sequence::editor_vocabulary::SEQUENCE_INTERACTION_STEPS;
use crate::editor::sequence::editor_vocabulary::{ui_label, ui_value_map, ui_value_text, SEQUENCE_INTERACTION_GRANULARITY, SEQUENCE_PLAY_APP_ID};
use crate::{SequenceHostSnapshot, SequenceStep};
use semio_plugin::plugin_app_close_prelude::RowActionPlacement;
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_window_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiFixedList;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const SEQUENCE_PLAY_BODY_ARTIFACT: &str = "sequence.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(SEQUENCE_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Helpers
/// 🗣️ Localizes a control-flow slot name ("then"/"else"/"body") for tree display; unknown slot names
/// fall back to the raw id as genuine runtime data (never authored UI copy).
fn slot_label<'a>(slot_name: &'a str, labels: &SequenceLabels) -> &'a str {
    match slot_name {
        "then" => labels.slot_then.as_str(),
        "else" => labels.slot_else.as_str(),
        "body" => labels.slot_body.as_str(),
        other => other,
    }
}

/// 🕹️ Item ids are the SAME canonical raw step ids `SequencePlayApp::interaction_topology` declares for the "steps"
/// domain (and the main node-graph canvas's own `NodeGraphNodeRecord.id`) — the framework stamps this tree's
/// selection/hover presence from that domain and clicks are translated into `interactionSelect` generically.
///
/// 🌲️ A control step's collapse is the tree's own disclosure (`default_open`). Because `collapsed` is also a document
/// field the canvas honours, `setStepCollapsed` stays reachable as the control row's per-entity row action on the
/// row's ONE target, which names the step and activates nothing.
///
/// 🪟️ Only the control-flow SLOT rows are windowed ([`tree_window_item`]): a slot holds an unbounded number of child
/// steps at every depth, while a control step's own children are the closed set of the one or two slots
/// [`control_slots`] declares.
fn build_step_tree_item(step: &SequenceStep, host_snapshot: &SequenceHostSnapshot, labels: &SequenceLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut builder = ui::tree_item(ui_label(format!("{} ({})", step.id, step.kind))?)
        .try_id(&step.id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence step id admission failed"))?
        .description(UiText::try_from_str(&step.kind).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "sequence step kind admission failed"))?)
        .granularity(UiText::try_from_str(SEQUENCE_INTERACTION_GRANULARITY).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "sequence step granularity admission failed"))?);
    if is_control_kind(&step.kind) {
        let mut children = UiFixedList::<BuiltNode>::default();
        for slot_name in control_slots(&step.kind) {
            let slot_id = format!("sequence-play-document.slot.{}.{}", step.id, slot_name);
            let nested: Vec<&SequenceStep> = host_snapshot.steps.iter().filter(|entry| entry.slot.as_ref().is_some_and(|slot| slot.owner == step.id && slot.name == *slot_name)).collect();
            let slot_item = ui::tree_item(ui_label(slot_label(slot_name, labels))?)
                .try_id(&slot_id)
                .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence slot id admission failed"))?
                .description(UiText::try_from_string(format!("{} {}", step.id, labels.slot.as_str())).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence slot description admission failed"))?)
                .icon(UiText::try_from_str("folder").ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "sequence slot icon admission failed"))?)
                .dimmed(step.collapsed);
            let slot = tree_window_item(windows, slot_item, &slot_id, true, &nested, |entry| build_step_tree_item(entry, host_snapshot, labels, windows))?;
            children.try_push(slot).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence slot list admission failed"))?;
        }
        let toggle = row_action(if step.collapsed { "chevron-right" } else { "chevron-down" }, if step.collapsed { labels.expand.as_str() } else { labels.collapse.as_str() }, "setStepCollapsed", RowActionPlacement::Row)?;
        builder = builder
            .target(row_target(SEQUENCE_PLAY_APP_ID, Some(ui_value_map([("id", ui_value_text(&step.id)?)])?), None)?)
            .try_row_action(toggle)
            .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence collapse row action admission failed"))?
            .default_open(!step.collapsed)
            .try_children(children).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence control children admission failed"))?;
    }
    builder.try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "sequence step row admission failed"))
}
//#endregion 🔖️Helpers

//#region 🔖️Render
pub fn render(host_snapshot: &SequenceHostSnapshot, labels: &SequenceLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let root_steps: Vec<&SequenceStep> = host_snapshot.steps.iter().filter(|step| step.slot.is_none()).collect();
    PanelTreeBuilder::new("sequence-play-document")?
        .window_section_or_placeholder(
            windows,
            "sequence-play-document.steps",
            Some(ui_label(labels.steps.as_str())?),
            true,
            &root_steps,
            |step| build_step_tree_item(step, host_snapshot, labels, windows),
            labels.none.as_str(),
        )?
        .window_section_or_placeholder(
            windows,
            "sequence-play-document.edges",
            Some(ui_label(labels.flow_edges.as_str())?),
            false,
            &host_snapshot.edges,
            |edge| tree_item_desc(format!("sequence-play-document.edge.{}", edge.id), format!("{} → {}", edge.from, edge.to), Some(edge.id.clone())),
            labels.none.as_str(),
        )?
        .interaction_domain(SEQUENCE_PLAY_APP_ID, SEQUENCE_INTERACTION_STEPS)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
