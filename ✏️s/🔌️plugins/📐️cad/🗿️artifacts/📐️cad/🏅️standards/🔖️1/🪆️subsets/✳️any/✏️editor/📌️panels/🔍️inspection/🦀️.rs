//! 🔍️ CAD play app panel — the inspection panel: the field groups for whatever is selected
//! (object multi-selection, a primitive slot, a reference overlay, a node), or a schema summary.

use semio_s_artifact_cad_cad_picking as picking;
use semio_s_artifact_cad_cad_modes::annotations::{annotation_caption, annotation_kind_label};
use semio_s_artifact_cad_cad_interaction::{parameters, value_title};
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::object_name, editor::cad::terminology::typology_label, editor::cad::terminology::node_name, editor::cad::terminology::layer_name, editor::cad::terminology::material_name, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_pane_suffix, ui_label, ui_value_map, ui_value_text, CadPlayView};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{CadLayer, CAD_MATERIALS};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::Trigger;
use semio_plugin::UiText;
use semio_ui_contract as ui;
use semio_s_artifact_cad_cad_inferences::object_scale_json;
use semio_s_artifact_cad_cad_model::{snapshot::CadNode, snapshot::CadPaneId};
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const CAD_PLAY_BODY_PROPERTIES: &str = "cad.play.properties";
/// 🪟️ The windowed section the selected object ids are listed in — the node key the host reports its
/// open/scroll window for.
pub const IDS_SECTION: &str = "cad-play-inspector.ids";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(CAD_PLAY_BODY_PROPERTIES.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render

const ROOT: &str = "cad-play-inspector";

fn push(fields: &mut UiFixedList<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    fields.try_push(node?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "cad inspector field admission failed"))
}

/// 🧾️ One read-only `label` / `value` row.
fn read_only(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<()> {
    push(fields, read_only_row(id, label, value))
}

/// 🧾️ The bare `label` / `value` row node, for the windowed sections that collect their entries
/// first and materialise only the slice the host asked for.
fn read_only_row(id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), ui_label(label)?, Some(value.to_string()))
}

fn vec3(value: [f64; 3]) -> String {
    format!("{}, {}, {}", value[0], value[1], value[2])
}

fn vec4(value: [f64; 4]) -> String {
    format!("{}, {}, {}, {}", value[0], value[1], value[2], value[3])
}

/// 🎨️ What a colour input shows while nothing sets a colour.
const UNSET_COLOR: &str = "#8da0af";
/// 🚫️ The picker value that clears an assignment.
const NONE: &str = "none";

fn control_error() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "cad inspector control admission failed")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(control_error)
}

/// 🔗️ `builder` dispatching `action` with `args` when its value changes; the host merges that value under `value`.
fn bound<B: HasBase>(builder: B, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<B> {
    let (action, args) = semio_s_artifact_cad_cad_kit::cad_action(action, Some(ui_value_map(args)?))?;
    match args {
        Some(args) => builder.try_on_with(Trigger::Change, action, args).map_err(|_| control_error()),
        None => builder.try_on(Trigger::Change, action).map_err(|_| control_error()),
    }
}

/// 🧾️ One labelled row holding `control`, which takes the row label as its accessible name.
fn control_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, mut control: BuiltNode) -> UiAssemblyResult<()> {
    let label = ui_label(label)?;
    control.accessibility.label = Some(label.clone());
    let row = ui::tree_item(label).try_id(format!("{ROOT}.{id}")).map_err(|_| control_error())?.try_child(control).map_err(|_| control_error())?.try_build().map_err(|_| control_error());
    push(fields, row)
}

fn input_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, kind: InputKind, value: &str, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let control = ui::input(kind).value(text(value)?).commit(text("blur")?).try_id(format!("{ROOT}.{id}.input")).map_err(|_| control_error())?;
    let control = bound(control, action, args)?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, label, control)
}

fn select_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: &str, options: Vec<(String, String)>, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let mut control = ui::select(text(value)?).try_id(format!("{ROOT}.{id}.select")).map_err(|_| control_error())?;
    for (option, option_label) in options {
        control = control.try_item(text(&option)?, ui_label(option_label)?).map_err(|_| control_error())?;
    }
    let control = bound(control, action, args)?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, label, control)
}

fn action_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let action = semio_s_artifact_cad_cad_kit::cad_action(action, Some(ui_value_map(args)?))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, None, action))
}

fn material_options(labels: &CadLabels) -> Vec<(String, String)> {
    std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(CAD_MATERIALS.iter().map(|material| (material.id.to_string(), material_name(material, labels).to_string()))).collect()
}

/// 🎨️ The layer, node, colour and material pickers of the selected objects, showing what the first one records and, for the colour, what it is shown in; each edit reaches every selected object through `patchSelection`.
fn object_styling_fields(envelope: &CadPlayView, labels: &CadLabels, object: &CadObject) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let field = |name: &str| -> UiAssemblyResult<Vec<(&'static str, UiValue)>> { Ok(vec![("field", ui_value_text(name)?)]) };
    let unassigned = || (NONE.to_string(), labels.unassigned.as_str().to_string());
    let layers = std::iter::once(unassigned()).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
    select_row(&mut fields, "object.layer", labels.layer.as_str(), object.styling.layer.as_deref().unwrap_or(NONE), layers, "patchSelection", field("layer")?)?;
    let nodes = std::iter::once(unassigned()).chain(envelope.document.nodes.iter().map(|node| (node.id.clone(), node_name(node, labels)))).collect();
    select_row(&mut fields, "object.node", labels.node.as_str(), object.styling.node.as_deref().unwrap_or(NONE), nodes, "patchSelection", field("node")?)?;
    let shown = cad_presented_objects(std::slice::from_ref(object), &envelope.document.layers).pop().and_then(|shown| shown.styling.color);
    input_row(&mut fields, "object.color", labels.color.as_str(), InputKind::Color, shown.as_deref().unwrap_or(UNSET_COLOR), "patchSelection", field("color")?)?;
    if object.styling.color.is_some() {
        action_row(&mut fields, "object.color.inherit", labels.inherit_color.as_str(), "patchSelection", vec![("field", ui_value_text("color")?), ("value", ui_value_text(NONE)?)])?;
    }
    select_row(&mut fields, "object.material", labels.material.as_str(), object.styling.material.as_deref().unwrap_or(NONE), material_options(labels), "patchSelection", field("material")?)?;
    Ok(fields)
}

/// 🗂️ The layer picked in the artifact panel (`CadPlayRuntime::selected_node_ids` names it): its name, colour, material, flags and place in the layer order.
fn selected_layer_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let layer: &CadLayer = envelope.document.layers.iter().find(|layer| &layer.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("layerId", ui_value_text(&layer.id)?)) };
        input_row(&mut fields, "layer.name", labels.name.as_str(), InputKind::Text, &layer_name(layer, labels), "renameLayer", vec![id()?])?;
        input_row(&mut fields, "layer.color", labels.color.as_str(), InputKind::Color, layer.color.as_deref().unwrap_or(UNSET_COLOR), "setLayerColor", vec![id()?])?;
        if layer.color.is_some() {
            action_row(&mut fields, "layer.color.clear", labels.inherit_color.as_str(), "setLayerColor", vec![id()?, ("value", ui_value_text(NONE)?)])?;
        }
        select_row(&mut fields, "layer.material", labels.material.as_str(), layer.material.as_deref().unwrap_or(NONE), material_options(labels), "setLayerMaterial", vec![id()?])?;
        action_row(&mut fields, "layer.hidden", if layer.hidden { labels.show.as_str() } else { labels.hide.as_str() }, "setLayerHidden", vec![("hidden", semio_s_artifact_cad_cad_kit::ui_value_bool(!layer.hidden)), id()?])?;
        action_row(&mut fields, "layer.locked", if layer.locked { labels.unlock.as_str() } else { labels.lock.as_str() }, "setLayerLocked", vec![id()?, ("locked", semio_s_artifact_cad_cad_kit::ui_value_bool(!layer.locked))])?;
        action_row(&mut fields, "layer.up", labels.move_up.as_str(), "moveLayer", vec![id()?, ("offset", UiValue::Number(-1.0))])?;
        action_row(&mut fields, "layer.down", labels.move_down.as_str(), "moveLayer", vec![id()?, ("offset", UiValue::Number(1.0))])?;
        action_row(&mut fields, "layer.assign", labels.assign_selection.as_str(), "patchSelection", vec![("field", ui_value_text("layer")?), ("value", ui_value_text(&layer.id)?)])?;
        action_row(&mut fields, "layer.delete", labels.delete.as_str(), "deleteLayer", vec![id()?])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.layer"), Some(ui_label(labels.layer.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🔎️ Every selected object across the four panes, with the pane it lives in — the `"cad"` domain's
/// object ids are unique across panes, so the first pane owning an id is its home.
pub(crate) fn selected_objects(envelope: &CadPlayView) -> Vec<(CadPaneId, CadObject)> {
    let mut selected = Vec::new();
    for pane in CadPaneId::all() {
        let objects = &envelope.panes.pane(pane).objects;
        for id in &envelope.interaction.ids {
            if let Some(object) = objects.iter().find(|object| &object.id == id) {
                selected.push((pane, object.clone()));
            }
        }
    }
    selected
}

/// 🎛️ One number row per parameter of a parametric object, each edit one reshaping of it.
fn parameter_fields(envelope: &CadPlayView, pane: CadPaneId, object: &CadObject) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let computed = object.solid_handle.as_ref().is_some_and(|handle| envelope.panes.pane(pane).geometry(pane).is_some_and(|geometry| geometry.owned_breps.contains_key(handle)));
    let Some((terminology, locale)) = envelope.axes else { return Ok(fields) };
    for (key, value) in parameters(object, envelope.shapes.get(&object.id).map(String::as_str), computed) {
        let name = value_title(&format!("set.{key}"), terminology, locale);
        input_row(&mut fields, &format!("object.shape.{key}"), &name, InputKind::Number, &value.to_string(), "patchSelection", vec![("field", ui_value_text(&format!("shape.{key}"))?)])?;
    }
    Ok(fields)
}

/// 🔍️ The selected object's field group (the first selected object carries the fields, the ids row
/// lists every selected id), or `None` when the `"cad"` selection resolves to no object in this
/// document.
fn selected_object_section(envelope: &CadPlayView, labels: &CadLabels, windows: &TreeWindows<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    let selected = selected_objects(envelope);
    let (pane, object) = selected.first()?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let ids: Vec<String> = selected.iter().map(|(_, selected)| selected.id.clone()).collect();
        let mut fields = UiFixedList::default();
        read_only(&mut fields, "object.label", labels.label.as_str(), object_name(object, envelope.axes))?;
        read_only(&mut fields, "object.typology", labels.typology.as_str(), typology_label(&object.typology, labels))?;
        read_only(&mut fields, "object.pane", labels.slot.as_str(), cad_pane_suffix(*pane))?;
        read_only(&mut fields, "object.origin", labels.position.as_str(), vec3(object.origin))?;
        read_only(&mut fields, "object.orientation", labels.rotation.as_str(), vec4(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])))?;
        read_only(&mut fields, "object.scale", labels.scale.as_str(), vec3(object_scale_json(object)))?;
        read_only(&mut fields, "object.primitives", labels.primitive.as_str(), object.primitives.iter().map(|primitive| format!("{} ({})", primitive.slot, primitive.kind)).collect::<Vec<_>>().join(", "))?;
        read_only(&mut fields, "object.hidden", labels.hidden.as_str(), !object.visible)?;
        read_only(&mut fields, "object.locked", labels.locked.as_str(), object.locked)?;
        let title = if selected.len() == 1 { labels.object.as_str().to_string() } else { format!("{} {}", selected.len(), labels.objects.as_str()) };
        let shape = parameter_fields(envelope, *pane, object)?;
        let mut panel = PanelTreeBuilder::new(ROOT)?
            .window_section(windows, IDS_SECTION, Some(ui_label(labels.id.as_str())?), true, &ids, |id| read_only_row(&format!("ids.{id}"), labels.id.as_str(), id))?
            .section(format!("{ROOT}.object"), Some(ui_label(&title)?), true, fields)?
            .section(format!("{ROOT}.styling"), Some(ui_label(labels.layer.as_str())?), true, object_styling_fields(envelope, labels, object)?)?;
        if !shape.is_empty() {
            panel = panel.section(format!("{ROOT}.parameters"), Some(ui_label(typology_label(&object.typology, labels))?), true, shape)?;
        }
        panel.build()
    };
    Some(build())
}

/// 🔍️ The selected object's fields when the `"cad"` domain selects one, else the document summary
/// (schema, active utility, object count across the four panes).
/// 🩹️ One `patchCadPlayReference` row — a bounded edit (a boolean `value` or a numeric `delta`) on
/// one field of the selected reference, dispatched through the real `ChangeReference*`/
/// `MoveReference` mutation path.
fn reference_patch_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, model_definition_id: &str, reference_id: &str, field: &str, value: Option<bool>, delta: Option<f64>) -> UiAssemblyResult<()> {
    let mut entries: Vec<(&'static str, UiValue)> = Vec::new();
    if let Some(delta) = delta {
        entries.push(("delta", UiValue::Number(delta)));
    }
    entries.push(("field", ui_value_text(field)?));
    entries.push(("modelDefinitionId", ui_value_text(model_definition_id)?));
    entries.push(("referenceId", ui_value_text(reference_id)?));
    if let Some(value) = value {
        entries.push(("value", ui_value_text(if value { "true" } else { "false" })?));
    }
    let action = semio_s_artifact_cad_cad_kit::cad_action("patchCadPlayReference", Some(ui_value_map(entries)?))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, None, action))
}

/// 🖼️ The app-owned reference-overlay selection (`CadPlayRuntime::selected_reference_*`): the
/// reference's fields plus bounded edit rows.
fn selected_reference_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let model_definition_id = envelope.runtime.selected_reference_model_definition_id.as_deref()?;
    let reference_id = envelope.runtime.selected_reference_id.as_deref()?;
    let reference = envelope.document.references_by_model_definition_id.get(model_definition_id)?.iter().find(|reference| reference.id == reference_id)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        read_only(&mut fields, "reference.id", labels.id.as_str(), &reference.id)?;
        read_only(&mut fields, "reference.source", labels.source.as_str(), &reference.source_url)?;
        read_only(&mut fields, "reference.pane", labels.slot.as_str(), model_definition_id)?;
        read_only(&mut fields, "reference.width", labels.width_world.as_str(), reference.width_world)?;
        read_only(&mut fields, "reference.origin", labels.position.as_str(), vec3(reference.origin))?;
        reference_patch_row(&mut fields, "reference.hidden", if reference.hidden { labels.show.as_str() } else { labels.hide.as_str() }, model_definition_id, reference_id, "hidden", Some(!reference.hidden), None)?;
        reference_patch_row(&mut fields, "reference.locked", if reference.locked { labels.unlock.as_str() } else { labels.lock.as_str() }, model_definition_id, reference_id, "locked", Some(!reference.locked), None)?;
        reference_patch_row(&mut fields, "reference.width.grow", &format!("{} +1", labels.width_world.as_str()), model_definition_id, reference_id, "widthWorld", None, Some(1.0))?;
        reference_patch_row(&mut fields, "reference.width.shrink", &format!("{} −1", labels.width_world.as_str()), model_definition_id, reference_id, "widthWorld", None, Some(-1.0))?;
        for (axis, sign, delta) in [("x", "+", 1.0), ("x", "−", -1.0), ("y", "+", 1.0), ("y", "−", -1.0)] {
            reference_patch_row(&mut fields, &format!("reference.origin.{axis}.{}", if delta > 0.0 { "plus" } else { "minus" }), &format!("{} {} {sign}1", labels.position.as_str(), axis.to_ascii_uppercase()), model_definition_id, reference_id, &format!("origin.{axis}"), None, Some(delta))?;
        }
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.reference"), Some(ui_label(labels.reference.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🗒️ The selected dimension or note: its text (empty shows the measured value), where it stands and its deletion.
fn selected_annotation_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let annotation = envelope.document.annotations.iter().find(|row| &row.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("annotationId", ui_value_text(&annotation.id)?)) };
        let locale = envelope.axes.map_or(semio_ui_locale::Locale::En, |(_, locale)| locale);
        read_only(&mut fields, "annotation.measured", labels.annotation_measured.as_str(), annotation_caption(envelope, &semio_s_artifact_cad_cad_model::snapshot::CadAnnotation { text: String::new(), ..annotation.clone() }, locale))?;
        input_row(&mut fields, "annotation.text", labels.annotation_text.as_str(), InputKind::Text, &annotation.text, "patchAnnotation", vec![id()?, ("field", ui_value_text("text")?)])?;
        for (axis, field, label) in [(0, "offset.x", labels.annotation_offset_x), (1, "offset.y", labels.annotation_offset_y), (2, "offset.z", labels.annotation_offset_z)] {
            input_row(&mut fields, &format!("annotation.{field}"), label.as_str(), InputKind::Number, &annotation.offset[axis].to_string(), "patchAnnotation", vec![id()?, ("field", ui_value_text(field)?)])?;
        }
        let layers = std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
        select_row(&mut fields, "annotation.layer", labels.layer.as_str(), if annotation.layer.is_empty() { NONE } else { &annotation.layer }, layers, "patchAnnotation", vec![id()?, ("field", ui_value_text("layer")?)])?;
        action_row(&mut fields, "annotation.delete", labels.remove_entry.as_str(), "deleteAnnotation", vec![id()?])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.annotation"), Some(ui_label(annotation_kind_label(&annotation.kind, labels))?), true, fields)?.build()
    };
    Some(build())
}

/// 📐️ The selected construction plane: its name, origin and deletion.
fn selected_plane_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let plane = envelope.document.construction_planes.iter().find(|row| &row.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("planeId", ui_value_text(&plane.id)?)) };
        input_row(&mut fields, "plane.label", labels.plane_label.as_str(), InputKind::Text, &plane.label, "renameConstructionPlane", vec![id()?])?;
        read_only(&mut fields, "plane.origin", labels.plane_origin.as_str(), vec3(plane.origin))?;
        let layers = std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
        select_row(&mut fields, "plane.layer", labels.layer.as_str(), if plane.layer.is_empty() { NONE } else { &plane.layer }, layers, "renameConstructionPlane", vec![("field", ui_value_text("layer")?), id()?])?;
        action_row(&mut fields, "plane.delete", labels.remove_entry.as_str(), "deleteConstructionPlane", vec![id()?])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.plane"), Some(ui_label(labels.construction_plane.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🌿️ The document-tree node selection (`CadPlayRuntime::selected_node_ids`): read-only rows.
fn selected_node_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let node: &CadNode = envelope.document.nodes.iter().find(|node| &node.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        read_only(&mut fields, "node.id", labels.id.as_str(), &node.id)?;
        read_only(&mut fields, "node.label", labels.label.as_str(), &node_name(node, labels))?;
        let members: Vec<String> = CadPaneId::all().into_iter().flat_map(|pane| envelope.panes.pane(pane).objects.iter().filter(|object| object.styling.node.as_ref() == Some(&node.id)).map(|object| object_name(object, envelope.axes))).collect();
        read_only(&mut fields, "node.members", labels.members.as_str(), members.join(", "))?;
        action_row(&mut fields, "node.assign", labels.assign_selection.as_str(), "patchSelection", vec![("field", ui_value_text("node")?), ("value", ui_value_text(&node.id)?)])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.node"), Some(ui_label(labels.node.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🧲️ What the pick engine offers on one pane, at the visibility its model definition defaults to:
/// the typology object rows, the kernel primitive targets behind them, and the per-typology row
/// counts — React's `ModelStatsPane`/`SelectionPropertiesPane` summary, derived once here so both
/// renderers read the same numbers.
pub(crate) struct PaneGeometryCensus {
    pub objects: usize,
    pub primitives: usize,
    pub by_typology: Vec<(String, usize)>,
}

pub(crate) fn pane_geometry_census(envelope: &CadPlayView, pane: CadPaneId) -> PaneGeometryCensus {
    let model_definition_id = pane.model_definition_id();
    let composed = envelope.panes.pane(pane);
    let (objects, geometry) = (composed.objects.as_slice(), composed.geometry(pane));
    if objects.is_empty() && geometry.is_none() {
        return PaneGeometryCensus { objects: 0, primitives: 0, by_typology: Vec::new() };
    }
    let targets = picking::create_spatial_pick_targets(objects, geometry, Some(model_definition_id));
    let targets = picking::filter_spatial_pick_targets_for_active_view(targets, Some(model_definition_id));
    let visibility = picking::spatial_scene_kind_toggles_for_model_definition(Some(model_definition_id), &picking::default_spatial_primitive_toggles());
    let targets = picking::filter_spatial_pick_targets_for_visibility(targets, visibility);
    let mut by_typology: Vec<(String, usize)> = Vec::new();
    for typology_id in semio_s_artifact_cad_cad_typology::model_definition_typology_ids(Some(model_definition_id)) {
        let count = objects.iter().filter(|object| object.typology == typology_id).count();
        if count > 0 {
            by_typology.push((typology_id, count));
        }
    }
    PaneGeometryCensus { objects: targets.iter().filter(|target| picking::pick_target_primitive_kind(target).is_none()).count(), primitives: targets.iter().filter(|target| picking::pick_target_primitive_kind(target).is_some()).count(), by_typology }
}

/// 🧲️ Appends the per-pane pick census under the summary rows — the counts React's `ModelStatsPane`
/// shows, derived from the shared pick engine so both renderers report the same numbers.
fn push_geometry_census(fields: &mut UiFixedList<BuiltNode>, envelope: &CadPlayView, labels: &CadLabels) -> UiAssemblyResult<()> {
    for pane in CadPaneId::all() {
        let census = pane_geometry_census(envelope, pane);
        if census.objects == 0 && census.primitives == 0 {
            continue;
        }
        let suffix = cad_pane_suffix(pane);
        read_only(fields, &format!("geometry.{suffix}.objects"), labels.objects.as_str(), format!("{} · {suffix}", census.objects))?;
        read_only(fields, &format!("geometry.{suffix}.primitives"), labels.primitive.as_str(), format!("{} · {suffix}", census.primitives))?;
        for (typology_id, count) in census.by_typology {
            read_only(fields, &format!("geometry.{suffix}.typology.{typology_id}"), typology_label(&typology_id, labels), count)?;
        }
    }
    Ok(())
}

pub fn build_properties_panel(envelope: &CadPlayView, labels: &CadLabels, active_utility: Option<&str>, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    if let Some(section) = selected_object_section(envelope, labels, windows).or_else(|| selected_reference_section(envelope, labels)).or_else(|| selected_annotation_section(envelope, labels)).or_else(|| selected_plane_section(envelope, labels)).or_else(|| selected_layer_section(envelope, labels)).or_else(|| selected_node_section(envelope, labels)) {
        return section;
    }
    let objects = CadPaneId::all().into_iter().map(|pane| envelope.panes.pane(pane).objects.len()).sum::<usize>();
    let mut rows = UiFixedList::default();
    push(&mut rows, tree_item("cad-play-inspector.empty", ui_label(labels.select_to_edit.as_str())?))?;
    push(&mut rows, tree_item("cad-play-inspector.schema", ui_label(format!("{}: {}", labels.schema.as_str(), envelope.document.schema))?))?;
    push(&mut rows, tree_item("cad-play-inspector.utility", ui_label(format!("{}: {}", labels.utility.as_str(), active_utility.unwrap_or(labels.none_placeholder.as_str())))?))?;
    push(&mut rows, tree_item("cad-play-inspector.objects", ui_label(format!("{}: {objects}", labels.objects.as_str()))?))?;
    push_geometry_census(&mut rows, envelope, labels)?;
    let mut layer_rows = UiFixedList::default();
    action_row(&mut layer_rows, "layers.add", labels.add_layer.as_str(), "addLayer", Vec::new())?;
    PanelTreeBuilder::new("cad-play-inspector")?
        .section("cad-play-inspector.summary", Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, rows)?
        .section("cad-play-inspector.layers", Some(ui_label(labels.layers.as_str())?), true, layer_rows)?
        .build()
}

//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
