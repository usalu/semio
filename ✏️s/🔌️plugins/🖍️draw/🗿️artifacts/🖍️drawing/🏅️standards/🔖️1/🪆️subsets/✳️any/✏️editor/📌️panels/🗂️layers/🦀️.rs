//! 🗂️ Drawing play app panel — the layer tree (constitutional: was `ui`'s `Panels` region, layers half).
//!
//! 🪟️ The tree is VIRTUALISED, never paged: the section and every nesting level (a `Group`'s children,
//! a `Boolean`'s operands) is a window container that stamps the FULL `total` of its logical child list
//! and materialises only the slice the host asked for (`TreeWindows::for_body`, threaded in from the
//! editor's `render_drawing_body`). There is no `+N` row and no truncation — a closed group costs one
//! stamped `total` and nothing else.
//!
//! 🕹️ The whole tree is bound to the `"strokes"` interaction domain, so a layer row declares only its
//! `granularity` and dispatches through the ONE tree-level `interactionSelect` binding
//! `PanelTreeBuilder::interaction_domain` stamps — never a per-row action or argument map
//! (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).

use crate::terminology::{layer_display_name, DrawingPlayLabels};
use crate::{drawing_play_action, ui_value_list, ui_value_map, ui_value_text, DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, DRAWING_PLAY_CONTROLLER_ID};
use semio_s_artifact_draw_drawing_model::{drawing_play_boolean_child_row_id, find_drawing_layer, layer_base};
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::plugin_app_close_prelude::Trigger;
use semio_plugin::tree_item;
use semio_plugin::tree_window_indexed_item;
use semio_plugin::Buildable;
use semio_plugin::BuiltNode;
use semio_plugin::HasBase;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use std::collections::HashSet;

pub const DRAWING_PLAY_BODY_LAYERS: &str = "drawing.play.layers";
pub const DRAWING_LAYER_KIND_DRAG_MIME: &str = "application/x-semio-drawing-layer-kind";

/// 🔎️ The prefix of the panel setting that holds the layer search text.
pub const FIND: &str = "find:";

/// ↕️ The drag MIME every layer row carries its reorder payload under.
pub const DRAWING_LAYER_REORDER_MIME: &str = semio_ui_contract::TREE_ROW_REORDER_MIME;

/// ↕️ The drag payload one layer row carries: the tree owns the drop edge and dispatches `moveLayer` with `{layerId, targetId, dropPosition}`.
pub fn layer_reorder_payload(layer_id: &(impl std::fmt::Display + ?Sized)) -> String {
    semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({ "layerId": layer_id.to_string() }))
}

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: semio_ui_locale::LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(DRAWING_PLAY_BODY_LAYERS.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ Admits one short drawing tree key — an icon key or an interaction granularity id.
fn ui_key(value: &(impl std::fmt::Display + ?Sized), stage: &'static str) -> UiAssemblyResult<UiText> {
    UiText::try_format(format_args!("{value}")).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", stage))
}

fn layer_icon(layer: &DrawingLayerNode) -> &str {
    match layer {
        DrawingLayerNode::Group(_) => "folder",
        DrawingLayerNode::Boolean(_) => "combine",
        DrawingLayerNode::Trace(_) => "scan-line",
        DrawingLayerNode::Path(_) => "pen-tool",
        DrawingLayerNode::Shape(body) => {
            let kind = &body.shape_kind;
            if kind.eq_str("ellipse") || kind.eq_str("circle") { "circle" } else if kind.eq_str("line") { "minus" } else if kind.eq_str("polygon") { "hexagon" } else { "square" }
        }
        DrawingLayerNode::Text(_) => "type",
        DrawingLayerNode::Image(_) => "image",
    }
}

/// 🌳️ One row of the layer tree's single logical roster: the document's top-level layers, or the one
/// empty-state hint. ONE windowed section over the whole roster, so the host scrolls a thousand-layer
/// document without the panel ever truncating it. Creation is never a row here: the catalogue panel
/// drags kinds in and the whole-artifact `addLayer` verb adds them from the palette.
pub enum LayersRow<'a> {
    Empty,
    Layer(&'a DrawingLayerNode),
}

pub fn layers_rows<'a>(document: &'a DrawingSnapshot) -> Vec<LayersRow<'a>> {
    if document.layers.is_empty() {
        vec![LayersRow::Empty]
    } else {
        document.layers.iter().map(LayersRow::Layer).collect()
    }
}

/// 🎬️ One `editSelection` dispatch a row or the tree binds: the operation, the layers it addresses and the text it starts from.
fn edit_binding(operation: &str, ids: &[&str], value: &str) -> UiAssemblyResult<(semio_plugin::ActionId, semio_plugin::UiValue)> {
    let ids = ids.iter().map(|id| ui_value_text(id)).collect::<UiAssemblyResult<Vec<_>>>()?;
    let args = ui_value_map([("operation", ui_value_text(operation)?), ("ids", ui_value_list(ids)?), ("value", ui_value_text(value)?)])?;
    Ok((drawing_play_action("editSelection", None)?.0, args))
}

/// 🔎️ The layers a search for `query` keeps: every layer whose shown name contains it, the groups around a match and
/// everything inside a matching group. `None` without a search.
pub fn matching_layers(document: &DrawingSnapshot, labels: &DrawingPlayLabels, query: &str) -> Option<HashSet<String>> {
    fn visit(document: &DrawingSnapshot, layer: &DrawingLayerNode, labels: &DrawingPlayLabels, needle: &str, inside: bool, kept: &mut HashSet<String>) -> bool {
        let named = |layer: &DrawingLayerNode| layer_display_name(layer, labels).to_lowercase().contains(needle);
        let matched = inside || named(layer);
        let mut below = false;
        if let DrawingLayerNode::Group(group) = layer {
            for child in group.children.iter() { below |= visit(document, child, labels, needle, matched, kept); }
        }
        if let DrawingLayerNode::Boolean(boolean) = layer {
            for child in boolean.children.iter() {
                if matched || find_drawing_layer(document, child).is_some_and(named) {
                    below = true;
                    kept.insert(drawing_play_boolean_child_row_id(&boolean.base.id, child).to_string());
                }
            }
        }
        if matched || below { kept.insert(layer_base(layer).id.to_string_owner()); }
        matched || below
    }
    let needle = query.trim().to_lowercase();
    if needle.is_empty() { return None; }
    let mut kept = HashSet::new();
    for layer in document.layers.iter() { visit(document, layer, labels, &needle, false, &mut kept); }
    Some(kept)
}

/// 👁️ The eye and lock toggles of one layer row, both on the row's one target so a drag across rows joins their ids.
fn flag_buttons(mut item: semio_ui_contract::TreeItemBuilder, labels: &DrawingPlayLabels, base: &semio_s_artifact_draw_drawing_model::DrawingLayerBase) -> UiAssemblyResult<semio_ui_contract::TreeItemBuilder> {
    let failed = || PluginAssemblyError::new("ui.layer.flags", "fixed layer flag button admission failed");
    let (action, _) = drawing_play_action("toggleLayerVisible", None)?;
    let semio_plugin::UiValue::Map(args) = ui_value_map([("ids", ui_value_list([ui_value_text(&base.id)?])?)])? else { return Err(failed()) };
    let buttons = [
        (if base.visible { "eye" } else { "eye-off" }, labels.layer_hidden.as_str(), "toggleLayerVisible", !base.visible),
        (if base.locked { "lock" } else { "lock-open" }, labels.layer_locked.as_str(), "toggleLayerLocked", base.locked),
    ];
    for (icon, label, verb, pressed) in buttons {
        let button = semio_ui_contract::RowAction {
            icon: ui_key(icon, "fixed layer flag icon admission failed")?,
            label: Some(semio_ui_contract::Label(ui_key(label, "fixed layer flag label admission failed")?)),
            verb: ui_key(verb, "fixed layer flag verb admission failed")?,
            placement: semio_ui_contract::RowActionPlacement::Row,
            disabled: false,
            reason: None,
            pressed: Some(pressed),
        };
        item = item.try_row_action(button).map_err(|_| failed())?;
    }
    Ok(item.target(semio_ui_contract::RowTarget { scope: action.scope.clone(), version: action.version, args: Some(args), activation: None }))
}

/// 🕹️ No per-row selection `action` and no argument map: the tree carries the ONE `interactionSelect`
/// binding `.interaction_domain(...)?` stamps and this row declares only its `granularity`, keyed by
/// the layer's own id, the identity `drawing_interaction_topology` knows — never declare a select action here
/// (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
///
/// 🪟️ Recursive: a `Group` nests layer rows and a `Boolean` nests operand rows, and BOTH are windowed
/// containers of their own at every depth, so an expanded group costs the first paint one slice.
fn layer_tree_item(windows: &TreeWindows<'_>, doc: &DrawingSnapshot, labels: &DrawingPlayLabels, kept: Option<&HashSet<String>>, layer: &DrawingLayerNode) -> UiAssemblyResult<BuiltNode> {
    let base = layer_base(layer);
    let row_id = base.id.to_string();
    let description = match layer {
        DrawingLayerNode::Boolean(boolean) => boolean.operation.clone(),
        _ => base.blend_mode.clone(),
    };
    let mut drag_data = semio_plugin::UiFixedMap::default();
    let drag_key = ui_key(DRAWING_LAYER_REORDER_MIME, "fixed drag key admission failed")?;
    let drag_value = ui_key(&layer_reorder_payload(&base.id), "fixed drag value admission failed")?;
    drag_data.try_insert(drag_key, drag_value).map_err(|_| PluginAssemblyError::new("ui.layer.drag-data", "fixed drag-data admission failed"))?;
    if matches!(layer, DrawingLayerNode::Group(_)) {
        drag_data.try_insert(ui_key(semio_ui_contract::TREE_ROW_NEST_MIME, "fixed drag key admission failed")?, ui_key("", "fixed drag value admission failed")?).map_err(|_| PluginAssemblyError::new("ui.layer.drag-data", "fixed drag-data admission failed"))?;
    }
    let label = semio_ui_contract::Label(ui_key(&layer_display_name(layer, labels), "fixed layer label admission failed")?);
    let item = semio_ui_contract::tree_item(label)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.layer.id", "fixed layer id admission failed"))?
        .description(ui_key(&description, "fixed layer description admission failed")?)
        .icon(ui_key(layer_icon(layer), "fixed layer icon admission failed")?)
        .granularity(ui_key(DRAWING_INTERACTION_GRANULARITY, "fixed layer granularity admission failed")?)
        .draggable(true)
        .drag_data(drag_data)
        .dimmed(!base.visible);
    let item = flag_buttons(item, labels, base)?;
    let (action, args) = edit_binding("renameLayer", &[row_id.as_str()], &base.name.to_string())?;
    let item = item.try_on_with(Trigger::Commit, action, args).map_err(|_| PluginAssemblyError::new("ui.layer.rename", "fixed layer rename binding admission failed"))?;
    match layer {
        DrawingLayerNode::Group(group) => {
            let shown = group.children.iter().enumerate().filter(|(_, child)| kept.is_none_or(|kept| kept.contains(&layer_base(child).id.to_string_owner()))).map(|(index, _)| index).collect::<Vec<_>>();
            tree_window_indexed_item(windows, item, &row_id, true, shown.len(), |index| layer_tree_item(windows, doc, labels, kept, &group.children[shown[index]]))
        }
        DrawingLayerNode::Boolean(boolean) => {
            let shown = boolean.children.iter().enumerate().filter(|(_, child)| kept.is_none_or(|kept| kept.contains(&drawing_play_boolean_child_row_id(&boolean.base.id, child)))).map(|(index, _)| index).collect::<Vec<_>>();
            tree_window_indexed_item(windows, item, &row_id, kept.is_some(), shown.len(), |index| boolean_child_item(doc, labels, &boolean.base.id, &boolean.children[shown[index]]))
        }
        _ => item.default_open(false).try_build().map_err(|_| PluginAssemblyError::new("ui.layer.build", "fixed layer admission failed")),
    }
}

fn boolean_child_item(doc: &DrawingSnapshot, labels: &DrawingPlayLabels, boolean_id: &semio_framework_value::paged::PagedUtf8<{usize::MAX}>, child_id: &semio_framework_value::paged::PagedUtf8<{usize::MAX}>) -> UiAssemblyResult<BuiltNode> {
    let row_id = drawing_play_boolean_child_row_id(boolean_id, child_id).to_string();
    let failed = |_| PluginAssemblyError::new("ui.layer.operand", "fixed operand row admission failed");
    let Some(child) = find_drawing_layer(doc, child_id) else {
        let label = semio_ui_contract::Label(ui_key(&format!("{child_id} (missing)"), "fixed child label admission failed")?);
        return semio_ui_contract::tree_item(label).try_id(&row_id).map_err(failed)?.icon(ui_key("alert-circle", "fixed layer icon admission failed")?).draggable(false).try_build().map_err(|_| PluginAssemblyError::new("ui.layer.operand", "fixed operand row admission failed"));
    };
    let base = layer_base(child);
    let label = semio_ui_contract::Label(ui_key(&layer_display_name(child, labels), "fixed child label admission failed")?);
    let item = semio_ui_contract::tree_item(label)
        .try_id(&row_id)
        .map_err(failed)?
        .description(ui_key(&semio_s_artifact_draw_drawing_model::layer_kind_label(child), "fixed layer description admission failed")?)
        .icon(ui_key(layer_icon(child), "fixed layer icon admission failed")?)
        .draggable(false);
    let item = flag_buttons(item, labels, base)?;
    let (action, args) = edit_binding("renameLayer", &[&base.id.to_string()], &base.name.to_string())?;
    let item = item.try_on_with(Trigger::Commit, action, args).map_err(|_| PluginAssemblyError::new("ui.layer.rename", "fixed layer rename binding admission failed"))?;
    item.try_build().map_err(|_| PluginAssemblyError::new("ui.layer.operand", "fixed operand row admission failed"))
}

fn empty_row(labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let mut empty = tree_item("drawing-play-layers.empty", labels.empty_state.as_str())?;
    if let semio_plugin::Component::TreeItem(props) = &mut empty.component {
        props.icon = Some(ui_key("pen-tool", "fixed layer icon admission failed")?);
    }
    Ok(empty)
}

/// 🗂️ The layer tree of `document`, narrowed to the matches of the search `query`.
pub fn render(document: &DrawingSnapshot, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>, query: &str) -> UiAssemblyResult<BuiltNode> {
    let kept = matching_layers(document, labels, query);
    let mut rows = layers_rows(document);
    if let Some(kept) = &kept { rows.retain(|row| matches!(row, LayersRow::Layer(layer) if kept.contains(&layer_base(layer).id.to_string_owner()))); }
    let (search, search_args) = edit_binding("searchLayers", &[], query)?;
    let section = semio_ui_contract::Label::try_from(labels.artifact_section.as_str()).map_err(|_| PluginAssemblyError::new("ui.layer.section-label", "fixed layer section label admission failed"))?;
    PanelTreeBuilder::new("drawing-play-layers")?
        .search_field(labels.find_layers.as_str(), query, search, search_args)?
        .window_section(windows, "drawing-play-layers", Some(section), true, &rows, |row| match row {
            LayersRow::Empty => empty_row(labels),
            LayersRow::Layer(layer) => layer_tree_item(windows, document, labels, kept.as_ref(), layer),
        })?
        .interaction_domain(DRAWING_PLAY_CONTROLLER_ID, DRAWING_INTERACTION_DOMAIN)?
        .drop_action(drawing_play_action("dropOnLayerTree", None)?.0)
        .build()
}
//#endregion 🔖️Render

#[cfg(test)]
#[path="🧪️tests/🏋️bench/🦀️.rs"]
mod panel_bench;

