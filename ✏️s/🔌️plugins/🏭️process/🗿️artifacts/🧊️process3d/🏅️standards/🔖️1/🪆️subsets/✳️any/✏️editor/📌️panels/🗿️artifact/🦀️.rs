//! 📄️ Process 3d play app panel — the document tree: stock + ordered process steps.

use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_measure_icon, editor::process3d::terminology::Process3dLabels};
use semio_s_artifact_process_process3d_kit::{process3d_step_drag_payload, PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN, PROCESS_3D_PLAY_CONTROLLER_ID, TREE_ROW_REORDER_MIME};
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessStep};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::RowActionPlacement;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_BODY_ARTIFACT: &str = "process.play.artifact";
pub const PROCESS_3D_PLAY_DOCUMENT_STOCK: &str = "process3d-play-document.stock";
pub const PROCESS_3D_PLAY_DOCUMENT_STEPS: &str = "process3d-play-document.steps";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(PROCESS_3D_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn document_error(scope: &'static str) -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.document", scope)
}

fn ui_text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(|| document_error("text"))
}

/// 🪵️ The stock row — the composition identity, always the document's first target.
fn stock_row(snapshot: &Process3dSnapshot) -> UiAssemblyResult<BuiltNode> {
    let mut item = tree_item(&snapshot.stock_id, semio_s_artifact_process_process3d_kit::ui_label(&snapshot.stock_label)?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = Some(ui_text("box")?);
        props.granularity = Some(ui_text(PROCESS3D_GRANULARITY_OBJECT)?);
    }
    Ok(item)
}

/// 🎞️ One step row: ONE target `{enabled, id}` — `enabled` states the INVERSE of the step's current state, so the eye's
/// `setStepEnabled` sets a value and never flips one, and the menu's `removeStep` reads `id` alone — and its verbs stay ROW
/// ACTIONS naming only a verb, while selection is the tree's: the row declares its granularity and the tree carries the
/// single `interactionSelect` binding both it and the canvas pick through.
fn step_row(index: usize, step: &ProcessStep, cursor: usize, labels: &Process3dLabels, drop: Option<(&str, &semio_plugin::ActionId)>) -> UiAssemblyResult<BuiltNode> {
    let mut item = tree_item(&step.id, semio_s_artifact_process_process3d_kit::ui_label(&step.label)?)?;
    let args = semio_s_artifact_process_process3d_kit::ui_value_map([("enabled", semio_s_artifact_process_process3d_kit::ui_value_bool(!step.enabled)), ("id", semio_s_artifact_process_process3d_kit::ui_value_text(&step.id)?)])?;
    let target = row_target(PROCESS_3D_PLAY_CONTROLLER_ID, Some(args), None)?;
    let mut row_actions = semio_plugin::UiFixedList::default();
    row_actions.try_push(row_action(if step.enabled { "eye" } else { "eye-off" }, labels.enabled.as_str(), "setStepEnabled", RowActionPlacement::Row)?.pressed(step.enabled)).map_err(|_| document_error("row-actions"))?;
    row_actions.try_push(row_action("trash", labels.remove.as_str(), "removeStep", RowActionPlacement::Menu)?).map_err(|_| document_error("row-actions"))?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.description = if index >= cursor { Some(ui_text("pending")?) } else { None };
        props.icon = Some(ui_text(process3d_measure_icon(&step.measure))?);
        props.dimmed = Some(!step.enabled);
        props.granularity = Some(ui_text(PROCESS3D_GRANULARITY_OBJECT)?);
        props.row_actions = row_actions;
        props.target = Some(target);
        if let Some((document_id, action)) = drop {
            let mut data = semio_plugin::UiFixedMap::default();
            data.try_insert(ui_text(TREE_ROW_REORDER_MIME)?, ui_text(&process3d_step_drag_payload(document_id, &step.id))?).map_err(|_| document_error("step-drag-data"))?;
            props.draggable = Some(true);
            props.drag_data = Some(data);
            item.bindings.try_push(semio_plugin::ActionBinding { trigger: semio_plugin::Trigger::Drop, action: action.clone(), args: None, capability: None }).map_err(|_| document_error("step-drop-action"))?;
        }
    }
    Ok(item)
}

/// 📄️ Renders the document tree: `snapshot.stock_id`/`stock_label` (composition identity, always
/// authoritative) plus the ordered step timeline read straight off `snapshot.step_payloads` — the
/// snapshot's own inline, authoritative record of the process steps since ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 4 (`stock_solid`/`steps` stay composed-child
/// HANDLES with no resolvable content; the payloads are what's real, see `Process3dSnapshot`'s doc
/// comment).
///
/// 🪟️ Both sections are WINDOWED: each states its full `total` and materialises only the rows the
/// host's viewport asked for, so a hundred-step timeline scrolls rather than rendering unbounded
/// (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
///
/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): item ids (`snapshot.stock_id`, each
/// step id) are the SAME canonical targets the framework-owned `"geometry"` interaction domain
/// selects — the tree binds `.interaction_domain` and each row declares its `granularity`, so a click
/// becomes an `interactionSelect` with no per-row argument map (mirrors `🧱️block`'s `📌️panels/🗿️artifact`).
pub fn render(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>, labels: &Process3dLabels, windows: &TreeWindows<'_>, document_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let cursor = resolved_up_to.unwrap_or(snapshot.step_payloads.len()).min(snapshot.step_payloads.len());
    let stock = [()];
    let steps: Vec<(usize, &ProcessStep)> = snapshot.step_payloads.iter().enumerate().collect();
    let drop_action = document_id.map(|_| semio_s_artifact_process_process3d_kit::process3d_action("dropStep", None)).transpose()?.map(|(action, _)| action);
    let tree = PanelTreeBuilder::new("process3d-play-document")?
        .window_section(windows, PROCESS_3D_PLAY_DOCUMENT_STOCK, Some(semio_s_artifact_process_process3d_kit::ui_label(labels.stock.as_str())?), true, &stock, |_| stock_row(snapshot))?
        .window_section(windows, PROCESS_3D_PLAY_DOCUMENT_STEPS, Some(semio_s_artifact_process_process3d_kit::ui_label(labels.steps.as_str())?), true, &steps, |(index, step)| step_row(*index, step, cursor, labels, document_id.zip(drop_action.as_ref())))?
        .interaction_domain(PROCESS_3D_PLAY_CONTROLLER_ID, PROCESS3D_INTERACTION_DOMAIN)?;
    match drop_action {
        Some(action) => tree.drop_action(action).build(),
        None => tree.build(),
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
