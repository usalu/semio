//! 👉️ selection reaches the render as [`Puzzle2dInteractionSnapshot`] (resolved once per render by
//! 🔍️ Puzzle 2d play app panel — the field inspector for whatever is selected. The live `vortex`
//! `Puzzle2dPlayApp::render_with_request_context`), so this panel shows the first selected node,
//! edge or handle's real fields; an empty selection falls back to the document summary.
//!
//! 🩹️ The two mutating rows dispatch `setSelectionFlag` with an explicit `{flag, value}` over the live
//! selection — the same arg shape the context menu sends.

use semio_s_artifact_puzzle_2d_records::editor::puzzle2d::config::PUZZLE2D_PLAY_BODY_PROPERTIES;
use semio_s_artifact_puzzle_2d_records::editor::puzzle2d::terminology::Puzzle2dLabels;
use {semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::board_snapshot_edges, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::board_snapshot_nodes, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::snapshot_target_regions, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::puzzle_extension_id, semio_s_artifact_puzzle_2d_interaction::editor::puzzle2d::interaction::ui_label, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::Puzzle2dInteractionSnapshot, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::Puzzle2dScene, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::PUZZLE2D_BOARD_SNAPSHOT_SCHEMA, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::PUZZLE2D_PLAY_CONTROLLER_ID};
use semio_plugin::plugin_app_close_prelude::{ActionBinding, Component, NumberStepperProps, Trigger};
use semio_plugin::plugin_app_close_prelude::Buildable;

use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::plugin_app_close_prelude::HasChildren;


use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::ui_node_list;
use semio_plugin::ActionFactory;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiListBuilder;
use semio_plugin::UiMapBuilder;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract as ui;
use semio_framework_pack_json::Value;

//#region 🔖️Constants
const ROOT: &str = "puzzle2d-play-inspector";
/// 🧾️ The windowed section listing the live selection's ids, ahead of the entity's own fields — a
/// whole-board selection publishes its full `total` and materialises only the host's slice.
pub const IDS_SECTION: &str = "puzzle2d-play-inspector.ids";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(PUZZLE2D_PLAY_BODY_PROPERTIES.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Rows
fn error(scope: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.inspection.fields", scope)
}

fn push(fields: &mut UiFixedList<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    fields.try_push(node?).map_err(|_| error("puzzle2d inspector field admission failed"))
}

fn read_only(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<()> {
    push(fields, tree_item_desc(format!("{ROOT}.{id}"), ui_label(label)?, Some(value.to_string())))
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).map(|field| match field {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }).unwrap_or_default()
}

fn number(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_f64).map(|number| format!("{number:.2}")).unwrap_or_default()
}

/// 🩹️ One EDITABLE numeric field, bound to `patchInspectorNodes {field, ids, value}` — the exact
/// verb `🎮️commands/🩹️patch-inspector` accepts, addressed at this one entity so the row never relies
/// on the command's own selection fallback. `uniform: true` — one entity's own scalar, never a
/// multi-selection aggregate (a `false` renders as MIXED with a blank box).
///
/// 🔑️ `UiMapBuilder::push` admits keys in STRICTLY ASCENDING order only — `field`, `ids`, `value`.
fn stepper_row(fields: &mut UiFixedList<BuiltNode>, row_id: &str, label: &str, entity_id: &str, field: &str, value: f64, step: f64) -> UiAssemblyResult<()> {
    let mut ids = UiListBuilder::try_new().ok_or_else(|| error("puzzle2d inspector action list admission failed"))?;
    ids.push(text_value(entity_id)?).map_err(|_| error("puzzle2d inspector action list item admission failed"))?;
    let mut args = UiMapBuilder::try_new().ok_or_else(|| error("puzzle2d inspector action map admission failed"))?;
    for (key, item) in [("field", text_value(field)?), ("ids", UiValue::List(ids.finish()))] {
        args.push(key.to_owned(), item).map_err(|_| error("puzzle2d inspector action map entry admission failed"))?;
    }
    let (action, args) = ActionFactory::new(PUZZLE2D_PLAY_CONTROLLER_ID).action("patchInspectorNodes", Some(UiValue::Map(args.finish())))?;
    let id = format!("{ROOT}.{row_id}");
    let mut control = BuiltNode::try_new(format!("{id}.control"), Component::NumberStepper(NumberStepperProps { value, step, uniform: true, ..Default::default() })).map_err(|_| error("puzzle2d inspector number stepper admission failed"))?;
    control.bindings.try_push(ActionBinding { trigger: Trigger::Change, action, args, capability: None }).map_err(|_| error("puzzle2d inspector number stepper binding admission failed"))?;
    let node = ui::field(ui_label(label)?)
        .try_id(&id)
        .map_err(|_| error("puzzle2d inspector field id admission failed"))?
        .try_child(control)
        .map_err(|_| error("puzzle2d inspector field child admission failed"))?
        .try_build()
        .map_err(|_| error("puzzle2d inspector field admission failed"));
    push(fields, node)
}

fn stepper_value(entity: &Value, key: &str, fallback: f64) -> f64 {
    entity.get(key).and_then(Value::as_f64).filter(|value| value.is_finite()).unwrap_or(fallback)
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn text_value(value: &str) -> UiAssemblyResult<UiValue> {
    UiText::try_from_str(value).map(UiValue::Text).ok_or_else(|| error("puzzle2d inspector action text admission failed"))
}

/// ✅️ The localized yes/no reading of a flag row.
fn flag_text(labels: &Puzzle2dLabels, pressed: bool) -> &str {
    if pressed { labels.yes.as_str() } else { labels.no.as_str() }
}

/// 🩹️ One `setSelectionFlag` toggle row over the live selection.
fn flag_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, labels: &Puzzle2dLabels, flag_name: &str, pressed: bool) -> UiAssemblyResult<()> {
    let mut builder = UiMapBuilder::try_new().ok_or_else(|| error("puzzle2d inspector action map admission failed"))?;
    builder.push("flag".to_owned(), text_value(flag_name)?).map_err(|_| error("puzzle2d inspector action map entry admission failed"))?;
    builder.push("value".to_owned(), UiValue::Bool(!pressed)).map_err(|_| error("puzzle2d inspector action map entry admission failed"))?;
    let action = ActionFactory::new(PUZZLE2D_PLAY_CONTROLLER_ID).action("setSelectionFlag", Some(UiValue::Map(builder.finish())))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, Some(flag_text(labels, pressed).to_owned()), action))
}

//#region 🎯️TargetRegionFields
// 🤝️ Slice 2F owns everything in this region, kept whole so slice 2C's inspector work never anchors
// on the same lines.
/// 🎯️ One `setTargetRegionFlag` toggle row over the addressed region — a region's flags are a
/// different collection from a node's, so this never reuses [`flag_row`]'s `setSelectionFlag`.
fn region_flag_row(fields: &mut UiFixedList<BuiltNode>, row_id: &str, label: &str, labels: &Puzzle2dLabels, region_id: &str, flag_name: &str, pressed: bool) -> UiAssemblyResult<()> {
    let mut builder = UiMapBuilder::try_new().ok_or_else(|| error("puzzle2d inspector region action map admission failed"))?;
    builder.push("flag".to_owned(), text_value(flag_name)?).map_err(|_| error("puzzle2d inspector region action map entry admission failed"))?;
    builder.push("id".to_owned(), text_value(region_id)?).map_err(|_| error("puzzle2d inspector region action map entry admission failed"))?;
    builder.push("value".to_owned(), UiValue::Bool(!pressed)).map_err(|_| error("puzzle2d inspector region action map entry admission failed"))?;
    let action = ActionFactory::new(PUZZLE2D_PLAY_CONTROLLER_ID).action("setTargetRegionFlag", Some(UiValue::Map(builder.finish())))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{row_id}"), ui_label(label)?, Some(flag_text(labels, pressed).to_owned()), action))
}

/// 🎯️ The fields of one fill-constraining rectangle: its id and label, its minimum corner, its
/// extent, and the two flags — the flat twin of puzzle3d's `target_volume_fields`.
fn target_region_fields(region: &Value, labels: &Puzzle2dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let id = text(region, "id");
    read_only(&mut fields, "target-region.id", labels.id.as_str(), &id)?;
    read_only(&mut fields, "target-region.label", labels.text.as_str(), region.get("label").and_then(Value::as_str).unwrap_or(labels.none.as_str()))?;
    read_only(&mut fields, "target-region.x", labels.x.as_str(), number(region, "x"))?;
    read_only(&mut fields, "target-region.y", labels.y.as_str(), number(region, "y"))?;
    read_only(&mut fields, "target-region.width", labels.width.as_str(), number(region, "width"))?;
    read_only(&mut fields, "target-region.height", labels.height.as_str(), number(region, "height"))?;
    region_flag_row(&mut fields, "target-region.hidden", labels.hidden.as_str(), labels, &id, "hidden", flag(region, "hidden"))?;
    region_flag_row(&mut fields, "target-region.locked", labels.locked.as_str(), labels, &id, "locked", flag(region, "locked"))?;
    Ok(fields)
}
//#endregion 🎯️TargetRegionFields

/// 🪟️ The selection's id list as its own windowed section — keyed by raw id, never truncated: the
/// section stamps `total` over the whole selection and the host streams the rest as it scrolls.
fn ids_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, ids: &[String], labels: &Puzzle2dLabels) -> UiAssemblyResult<PanelTreeBuilder> {
    if ids.len() <= 1 {
        return Ok(builder);
    }
    builder.window_section(windows, IDS_SECTION, Some(ui_label(labels.selected.as_str())?), true, ids, |id| tree_item_desc(id, ui_label(labels.id.as_str())?, Some(id.clone())))
}
//#endregion 🔖️Rows

//#region 🔖️Sections
fn node_fields(node: &Value, labels: &Puzzle2dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let id = node.get("id").and_then(Value::as_str).unwrap_or_default();
    read_only(&mut fields, "node.id", labels.id.as_str(), text(node, "id"))?;
    read_only(&mut fields, "node.text", labels.text.as_str(), text(node, "text"))?;
    read_only(&mut fields, "node.kind", labels.node_kind.as_str(), text(node, "nodeKind"))?;
    read_only(&mut fields, "node.shape", labels.shape.as_str(), text(node, "shape"))?;
    stepper_row(&mut fields, "node.x", labels.x.as_str(), id, "x", stepper_value(node, "x", 0.0), 1.0)?;
    stepper_row(&mut fields, "node.y", labels.y.as_str(), id, "y", stepper_value(node, "y", 0.0), 1.0)?;
    if node.get("shape").and_then(Value::as_str) == Some("rectangle") {
        stepper_row(&mut fields, "node.width", labels.width.as_str(), id, "width", stepper_value(node, "width", 48.0), 1.0)?;
        stepper_row(&mut fields, "node.height", labels.height.as_str(), id, "height", stepper_value(node, "height", 48.0), 1.0)?;
    } else {
        stepper_row(&mut fields, "node.radius", labels.radius.as_str(), id, "radius", stepper_value(node, "radius", 24.0), 1.0)?;
    }
    read_only(&mut fields, "node.handles", labels.handles.as_str(), node.get("handles").and_then(Value::as_array).map_or(0, Vec::len))?;
    flag_row(&mut fields, "node.hidden", labels.hidden.as_str(), labels, "hidden", semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::puzzle2d_entity_hidden(node))?;
    flag_row(&mut fields, "node.locked", labels.locked.as_str(), labels, "locked", flag(node, "locked"))?;
    Ok(fields)
}

fn edge_fields(edge: &Value, labels: &Puzzle2dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "edge.id", labels.id.as_str(), text(edge, "id"))?;
    read_only(&mut fields, "edge.kind", labels.edge_kind.as_str(), text(edge, "edgeKind"))?;
    read_only(&mut fields, "edge.source", labels.source.as_str(), text(edge, "source"))?;
    read_only(&mut fields, "edge.target", labels.target.as_str(), text(edge, "target"))?;
    flag_row(&mut fields, "edge.hidden", labels.hidden.as_str(), labels, "hidden", semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::puzzle2d_entity_hidden(edge))?;
    flag_row(&mut fields, "edge.locked", labels.locked.as_str(), labels, "locked", flag(edge, "locked"))?;
    Ok(fields)
}

fn handle_fields(snapshot: &Value, node: &Value, handle: &Value, labels: &Puzzle2dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let id = handle.get("id").and_then(Value::as_str).unwrap_or_default();
    read_only(&mut fields, "handle.id", labels.id.as_str(), text(handle, "id"))?;
    read_only(&mut fields, "handle.node", labels.node.as_str(), text(node, "id"))?;
    let kind = handle.get("handleKind").and_then(Value::as_str).unwrap_or_default();
    let owner = node.get("nodeKind").and_then(Value::as_str);
    let name = semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::puzzle2d_handle_kind_label(snapshot, owner, kind);
    let kind_name = if name == kind { text(handle, "handleKind") } else { format!("{name} ({kind})") };
    read_only(&mut fields, "handle.kind", labels.handle_kind.as_str(), kind_name)?;
    stepper_row(&mut fields, "handle.angle", labels.angle.as_str(), id, "angle", stepper_value(handle, "angle", 0.0), 0.1)?;
    stepper_row(&mut fields, "handle.radius", labels.radius.as_str(), id, "radius", stepper_value(handle, "radius", 0.0), 1.0)?;
    Ok(fields)
}

/// 🈳️ The document summary — what an empty (or unresolvable) selection shows.
fn summary(envelope: &Puzzle2dScene, labels: &Puzzle2dLabels) -> UiAssemblyResult<BuiltNode> {
    let rows = ui_node_list([
        tree_item_desc(format!("{ROOT}.schema"), ui_label(labels.schema.as_str())?, Some(PUZZLE2D_BOARD_SNAPSHOT_SCHEMA.into())),
        tree_item_desc(format!("{ROOT}.extension"), ui_label(labels.extension.as_str())?, Some(puzzle_extension_id().into())),
        tree_item_desc(format!("{ROOT}.nodes"), ui_label(labels.nodes.as_str())?, Some(board_snapshot_nodes(&envelope.board_snapshot).len().to_string())),
        tree_item_desc(format!("{ROOT}.edges"), ui_label(labels.edges.as_str())?, Some(board_snapshot_edges(&envelope.board_snapshot).len().to_string())),
    ])?;
    PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.summary"), Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, rows)?.build()
}

/// 🔍️ The first selected entity's field group: a node, an edge, or a handle nested under a node.
fn selected_section(snapshot: &Value, interaction: &Puzzle2dInteractionSnapshot, labels: &Puzzle2dLabels, windows: &TreeWindows<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    let ids = interaction.selected_ids();
    let section = |label: &str, id: &str, fields: UiAssemblyResult<UiFixedList<BuiltNode>>| -> UiAssemblyResult<BuiltNode> {
        ids_section(PanelTreeBuilder::new(ROOT)?, windows, ids, labels)?.section(format!("{ROOT}.{id}"), Some(ui_label(label)?), true, fields?)?.build()
    };
    let first = ids.first()?;
    let nodes = board_snapshot_nodes(snapshot);
    if let Some(node) = nodes.iter().find(|node| node.get("id").and_then(Value::as_str) == Some(first)) {
        return Some(section(labels.node.as_str(), "node", node_fields(node, labels)));
    }
    if let Some(edge) = board_snapshot_edges(snapshot).iter().find(|edge| edge.get("id").and_then(Value::as_str) == Some(first)) {
        return Some(section(labels.edge.as_str(), "edge", edge_fields(edge, labels)));
    }
    if let Some(region) = snapshot_target_regions(snapshot).iter().find(|region| region.get("id").and_then(Value::as_str) == Some(first)) {
        return Some(section(labels.target_region.as_str(), "target-region", target_region_fields(region, labels)));
    }
    nodes
        .iter()
        .find_map(|node| node.get("handles").and_then(Value::as_array).and_then(|handles| handles.iter().find(|handle| handle.get("id").and_then(Value::as_str) == Some(first))).map(|handle| (node, handle)))
        .map(|(node, handle)| section(labels.handle.as_str(), "handle", handle_fields(snapshot, node, handle, labels)))
}
//#endregion 🔖️Sections

//#region 🔖️Render
pub fn render(envelope: &Puzzle2dScene, labels: &Puzzle2dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    match selected_section(&envelope.board_snapshot, &envelope.interaction, labels, windows) {
        Some(section) => section,
        None => summary(envelope, labels),
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
