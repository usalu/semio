//! 🛍️ Puzzle 2D kind catalogue. Node rows place a node by activation or drag.
//! Handle and edge rows display the document's available kinds.
//!
//! 🪟️ All three sections are windowed: each publishes its full `total` and materialises only the
//! host's slice (see `📌️panels/🗿️artifact` for the windowing law).

use semio_s_artifact_puzzle_2d_records::editor::puzzle2d::terminology::Puzzle2dLabels;
use {semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::inferred_kind_entries, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::kind_catalog_entries, semio_s_artifact_puzzle_2d_interaction::editor::puzzle2d::interaction::ui_label, semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::PUZZLE2D_PLAY_CONTROLLER_ID};
use semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::{puzzle2d_node_kind_field, puzzle2d_node_kind_rows};
use semio_s_artifact_puzzle_2d_interaction::editor::puzzle2d::interaction::puzzle2d_catalog_handle_row_key;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action_draggable;
use semio_plugin::ActionFactory;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiMapBuilder;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;

//#region 🔖️Constants
pub const PUZZLE2D_PLAY_BODY_CATALOGUE: &str = "puzzle2d.play.catalogue";
pub const ROOT: &str = "puzzle2d-play-kinds";
pub const NODES_SECTION: &str = "puzzle2d-play-kinds.nodes";
pub const HANDLES_SECTION: &str = "puzzle2d-play-kinds.handles";
pub const EDGES_SECTION: &str = "puzzle2d-play-kinds.edges";

/// 🖱️ MIME key `DeclarativeTreePanel` (framework/renderer/react/ui-interpreter.tsx)? reads to auto-wire catalogue drag sources.
const PUZZLE2D_CATALOGUE_DRAG_MIME: &str = "application/x-semio-catalogue-item";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(PUZZLE2D_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn catalog_kind_label(entry: &Value) -> String {
    ["label", "name", "id"].iter().find_map(|field| entry.get(*field).and_then(Value::as_str).filter(|value| !value.is_empty())).unwrap_or("kind").into()
}

fn puzzle2d_catalog_item_drag_data(slice: &str, kind_id: &str, entry: &Value) -> Value {
    let mut payload = json!({ "kindId": kind_id, "catalogSlice": slice });
    if let Some(obj) = payload.as_object_mut() {
        for field in ["shape", "radius", "width", "height", "iconKind"] {
            if let Some(value) = puzzle2d_node_kind_field(entry, field) {
                obj.insert(field, value.clone());
            }
        }
    }
    semio_framework_pack_json::object([(PUZZLE2D_CATALOGUE_DRAG_MIME.to_string(), Value::String(payload.to_string()))])
}

fn add_node_args(kind_id: &str) -> semio_plugin::UiAssemblyResult<UiValue> {
    let kind = UiText::try_from_str(kind_id).map(UiValue::Text).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "puzzle2d catalogue kind admission failed"))?;
    let mut args = UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "puzzle2d catalogue action map admission failed"))?;
    args.push("kind".into(), kind).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "puzzle2d catalogue action entry admission failed"))?;
    Ok(UiValue::Map(args.finish()))
}

fn kind_catalog_item(section_id: &str, slice: &str, entry: &Value) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let kind_id = entry.get("id").and_then(Value::as_str).ok_or_else(|| PluginAssemblyError::new("ui.catalogue", "puzzle2d catalogue kind id is required"))?;
    let catalog_id = entry.get("catalogId").and_then(Value::as_str);
    let id = if slice == "handles" {
        format!("{section_id}.{}", puzzle2d_catalog_handle_row_key(catalog_id, kind_id))
    } else {
        format!("{section_id}.{kind_id}")
    };
    let label = ui_label(catalog_kind_label(entry))?;
    if slice != "nodes" {
        return tree_item_desc(id, label, Some(kind_id.into()));
    }
    let action = ActionFactory::new(PUZZLE2D_PLAY_CONTROLLER_ID).action("addNode", Some(add_node_args(kind_id)?))?;
    let drag_data = puzzle2d_catalog_item_drag_data(slice, kind_id, entry);
    let drag_data = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&drag_data));
    tree_item_with_action_draggable(id, label, Some(kind_id.into()), action, &drag_data)
}

pub fn render_snapshot(snapshot: &Value, labels: &Puzzle2dLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let node_entries = puzzle2d_node_kind_rows(snapshot);
    let inferred_handles = inferred_kind_entries(snapshot, "handles");
    let inferred_edges = inferred_kind_entries(snapshot, "edges");
    let handle_entries = kind_catalog_entries(snapshot, "handles").unwrap_or(inferred_handles.as_slice());
    let edge_entries = kind_catalog_entries(snapshot, "edges").unwrap_or(inferred_edges.as_slice());
    PanelTreeBuilder::new(ROOT)?
        .window_section_or_placeholder(windows, NODES_SECTION, Some(ui_label(labels.nodes.as_str())?), true, &node_entries, |entry| kind_catalog_item(NODES_SECTION, "nodes", entry), ui_label(labels.none.as_str())?)?
        .window_section_or_placeholder(windows, HANDLES_SECTION, Some(ui_label(labels.handles.as_str())?), false, handle_entries, |entry| kind_catalog_item(HANDLES_SECTION, "handles", entry), ui_label(labels.none.as_str())?)?
        .window_section_or_placeholder(windows, EDGES_SECTION, Some(ui_label(labels.edges.as_str())?), false, edge_entries, |entry| kind_catalog_item(EDGES_SECTION, "edges", entry), ui_label(labels.none.as_str())?)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
