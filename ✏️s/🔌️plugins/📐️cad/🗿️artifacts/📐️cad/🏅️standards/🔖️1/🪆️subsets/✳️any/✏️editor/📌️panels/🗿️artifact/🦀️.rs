//! 📄️ CAD play app panel — the document tree: every pane's objects (with their primitive children)
//! and reference overlays, plus the scene's nodes.

use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_modes::annotations::{annotation_caption, annotation_kind_label, entry_layer};
use semio_s_artifact_cad_cad_model::snapshot::{CadAnnotation, CadConstructionPlane};
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::object_name, editor::cad::terminology::typology_label, editor::cad::terminology::node_name, editor::cad::terminology::layer_name, editor::cad::terminology::material_name, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_tree_item_static, ui_label, ui_value_bool, ui_value_list, ui_value_map, ui_value_text, CadPlayRuntime, CadPlayView, CAD_INTERACTION_DOMAIN, CAD_PLAY_CONTROLLER_ID};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadGeometry, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{cad_material, CadLayer};
use semio_s_artifact_cad_cad_inferences::{CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC};
use semio_s_artifact_cad_cad_model::{snapshot::CadNode, snapshot::CadPaneId, snapshot::CadReference, snapshot::CadSnapshot};
use semio_plugin::plugin_app_close_prelude::{BuiltNode, RowActionPlacement};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_window_indexed_item;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

#[path = "🧊️topology/🦀️.rs"]
mod topology;

//#region 🔖️Constants
pub const CAD_PLAY_BODY_ARTIFACT: &str = "cad.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(CAD_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ Admits one short CAD contract string — an icon key or an interaction granularity id.
fn ui_key(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad tree key admission failed"))
}

/// 🌳️ One object's row. Its id is the object's RAW id — the tree is bound to the `"cad"` domain, so
/// the framework marks the selected/hovered rows from the domain state by that id (a composite
/// `cad-object:…` id would never match). Primitive children keep their composite ids: they are not
/// domain targets at `object` granularity, and they are windowed like any other child list.
///
/// 🪙️ The row authors NO argument map at all: `PanelTreeBuilder::interaction_domain` stamps the one
/// tree-level `interactionSelect` binding and `granularity` makes this row a pick target of it, so a
/// pane of objects costs zero `UiValue` arena credit (the per-row pick map is what pushed a
/// 24-object document past the one-page argument arena before 2026-09-17).
pub fn object_tree_item(windows: &TreeWindows<'_>, id_suffix: &str, object: &CadObject, geometry: Option<&CadGeometry>, labels: &CadLabels, axes: Option<(semio_ui_locale::Terminology, semio_ui_locale::Locale)>) -> UiAssemblyResult<BuiltNode> {
    let mut item = ui::tree_item(ui_label(&object_name(object, axes))?)
        .try_id(object.id.clone())
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad object row id admission failed"))?
        .icon(ui_key("box")?)
        .granularity(ui_key(edit::CAD_WORLD_PICK_GRANULARITY)?)
        .dimmed(!object.visible)
        .draggable(!object.locked);
    if !object.typology.is_empty() {
        item = item.description(UiText::try_from_string(typology_label(&object.typology, labels).to_string()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad object description admission failed"))?);
    }
    let topology = topology::snapshot(object, geometry).zip(axes.map(|(_, locale)| locale));
    tree_window_indexed_item(windows, item, &object.id, false, object.primitives.len() + usize::from(topology.is_some()), |index| {
        if let Some((brep, locale)) = topology {
            if index == 0 { return topology::branch(windows, object, geometry, brep, locale); }
        }
        let primitive = &object.primitives[index - usize::from(topology.is_some())];
        cad_tree_item_static(format!("cad-primitive:{id_suffix}:{}:{}", object.id, primitive.primitive_id), format!("{}: {}", primitive.slot, primitive.primitive_id), Some("hexagon"))
    })
}

/// 🖼️ One reference overlay row. Its ONE target names the reference and the flag states its two inline toggles ASK FOR —
/// always the inverse of the row's current ones — and activates `setReferenceSelection`; the toggles name only their
/// set-verbs (`setReferenceHidden`, `setReferenceLocked`), so a stale view sets a value and never flips one.
///
/// 🔑️ `UiMapBuilder::push` admits keys in strictly ascending order only — `hidden`, `locked`, `modelDefinitionId`,
/// `referenceId`.
pub fn reference_tree_item(model_definition_id: &str, reference: &CadReference, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("hidden", ui_value_bool(!reference.hidden)), ("locked", ui_value_bool(!reference.locked)), ("modelDefinitionId", ui_value_text(model_definition_id)?), ("referenceId", ui_value_text(&reference.id)?)])?;
    let admission = |_| PluginAssemblyError::new("ui.fixed-capacity", "cad reference row action admission failed");
    ui::tree_item(ui_label(&reference.id)?)
        .try_id(format!("cad-reference:{model_definition_id}:{}", reference.id))
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad reference row id admission failed"))?
        .icon(ui_key("image")?)
        .description(UiText::try_from_str(&reference.source_url).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad reference description admission failed"))?)
        .dimmed(reference.hidden)
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setReferenceSelection"))?)
        .try_row_action(row_action(if reference.hidden { "eye" } else { "eye-off" }, if reference.hidden { labels.show } else { labels.hide }.as_str(), "setReferenceHidden", RowActionPlacement::Row)?)
        .map_err(|(_, error)| admission(error))?
        .try_row_action(row_action(if reference.locked { "unlock" } else { "lock" }, if reference.locked { labels.unlock } else { labels.lock }.as_str(), "setReferenceLocked", RowActionPlacement::Row)?)
        .map_err(|(_, error)| admission(error))?
        .try_build()
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad reference row admission failed"))
}

/// 🌳️ One scene-node row. The `cad` domain covers objects, vertices, edges and faces but not graph nodes, so the row only
/// names its entity and selects it through the one `setNodeSelection` activation — a view-only verb.
pub fn node_tree_item(node: &CadNode, members: usize, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad node row admission failed");
    let args = ui_value_map([("nodeIds", ui_value_list([ui_value_text(&node.id)?])?)])?;
    ui::tree_item(ui_label(&node_name(node, labels))?)
        .try_id(format!("cad-node:{}", node.id))
        .map_err(|_| admission())?
        .icon(ui_key("git-branch")?)
        .description(UiText::try_from_string(format!("{members} {}", labels.objects.as_str())).map_err(|_| admission())?)
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setNodeSelection"))?)
        .try_build()
        .map_err(|_| admission())
}

/// 🗂️ The layer of an annotation or plane row, with its colour.
fn layer_note(layer: Option<&CadLayer>, labels: &CadLabels) -> String {
    layer.map_or_else(String::new, |layer| format!("{}{}", layer_name(layer, labels), layer.color.as_deref().map(|color| format!(" · {color}")).unwrap_or_default()))
}

/// 🌍️ One world plane: activating it makes the focused view draw on it.
pub fn world_plane_tree_item(id: &str, name: &str, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad world plane row admission failed");
    let args = ui_value_map([("planeId", ui_value_text(id)?)])?;
    ui::tree_item(ui_label(name)?)
        .try_id(format!("cad-plane:{id}"))
        .map_err(|_| admission())?
        .icon(ui_key("square")?)
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setConstructionPlane"))?)
        .try_row_action(row_action("crosshair", labels.plane_activate.as_str(), "setConstructionPlane", RowActionPlacement::Row)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🗒️ One persisted dimension or note: activating it selects it for the inspection panel and the viewport.
///
/// 🔑️ Keys in strictly ascending order: `annotationId`, `nodeIds`.
pub fn annotation_tree_item(envelope: &CadPlayView, annotation: &CadAnnotation, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad annotation row admission failed");
    let args = ui_value_map([("annotationId", ui_value_text(&annotation.id)?), ("nodeIds", ui_value_list([ui_value_text(&annotation.id)?])?)])?;
    let locale = envelope.axes.map_or(semio_ui_locale::Locale::En, |(_, locale)| locale);
    let layer = entry_layer(&envelope.document.layers, &annotation.layer);
    ui::tree_item(ui_label(&format!("{}: {}", annotation_kind_label(&annotation.kind, labels), annotation_caption(envelope, annotation, locale)))?)
        .try_id(format!("cad-annotation:{}", annotation.id))
        .map_err(|_| admission())?
        .icon(ui_key("ruler")?)
        .description(UiText::try_from_string(layer_note(layer, labels)).map_err(|_| admission())?)
        .dimmed(layer.is_some_and(|layer| layer.hidden))
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setNodeSelection"))?)
        .try_row_action(row_action("trash-2", labels.remove_entry.as_str(), "deleteAnnotation", RowActionPlacement::Row)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 📐️ One named construction plane.
///
/// 🔑️ Keys in strictly ascending order: `nodeIds`, `planeId`.
pub fn construction_plane_tree_item(plane: &CadConstructionPlane, layers: &[CadLayer], labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let layer = entry_layer(layers, &plane.layer);
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad construction plane row admission failed");
    let args = ui_value_map([("nodeIds", ui_value_list([ui_value_text(&plane.id)?])?), ("planeId", ui_value_text(&plane.id)?)])?;
    ui::tree_item(ui_label(&plane.label)?)
        .try_id(format!("cad-plane:{}", plane.id))
        .map_err(|_| admission())?
        .icon(ui_key("square")?)
        .description(UiText::try_from_string(layer_note(layer, labels)).map_err(|_| admission())?)
        .dimmed(layer.is_some_and(|layer| layer.hidden))
        .try_row_action(row_action("crosshair", labels.plane_activate.as_str(), "setConstructionPlane", RowActionPlacement::Row)?)
        .map_err(|_| admission())?
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setNodeSelection"))?)
        .try_row_action(row_action("trash-2", labels.remove_entry.as_str(), "deleteConstructionPlane", RowActionPlacement::Row)?)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

/// 🗂️ One layer row, in layer order. Its ONE target names the layer, the flag states its toggles ASK FOR and the
/// assignment its "move here" action makes; activating it selects the layer for the inspection panel.
///
/// 🔑️ Keys in strictly ascending order: `field`, `hidden`, `layerId`, `locked`, `nodeIds`, `value`.
pub fn layer_tree_item(layer: &CadLayer, members: usize, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text("layer")?), ("hidden", ui_value_bool(!layer.hidden)), ("layerId", ui_value_text(&layer.id)?), ("locked", ui_value_bool(!layer.locked)), ("nodeIds", ui_value_list([ui_value_text(&layer.id)?])?), ("value", ui_value_text(&layer.id)?)])?;
    let admission = |_| PluginAssemblyError::new("ui.fixed-capacity", "cad layer row action admission failed");
    let material = layer.material.as_deref().and_then(cad_material).map(|material| format!(" · {}", material_name(material, labels))).unwrap_or_default();
    let color = layer.color.as_deref().map(|color| format!(" · {color}")).unwrap_or_default();
    ui::tree_item(ui_label(layer_name(layer, labels))?)
        .try_id(format!("cad-layer:{}", layer.id))
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad layer row id admission failed"))?
        .icon(ui_key("layers")?)
        .description(UiText::try_from_string(format!("{members} {}{color}{material}", labels.objects.as_str())).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad layer description admission failed"))?)
        .dimmed(layer.hidden)
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setNodeSelection"))?)
        .try_row_action(row_action(if layer.hidden { "eye" } else { "eye-off" }, if layer.hidden { labels.show } else { labels.hide }.as_str(), "setLayerHidden", RowActionPlacement::Row)?)
        .map_err(|(_, error)| admission(error))?
        .try_row_action(row_action(if layer.locked { "unlock" } else { "lock" }, if layer.locked { labels.unlock } else { labels.lock }.as_str(), "setLayerLocked", RowActionPlacement::Row)?)
        .map_err(|(_, error)| admission(error))?
        .try_row_action(row_action("plus", labels.assign_selection.as_str(), "patchSelection", RowActionPlacement::Row)?)
        .map_err(|(_, error)| admission(error))?
        .try_build()
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad layer row admission failed"))
}

/// 🗂️ The `document.references_by_model_definition_id` lookup repeated once per pane in `build_document_tree`.
pub fn references_for<'a>(document: &'a CadSnapshot, model_definition_id: &str) -> &'a [CadReference] {
    document.references_by_model_definition_id.get(model_definition_id).map_or(&[][..], |rows| rows.as_slice())
}

/// 🕹️ Resolves app-owned Artifact selection. The tree's framework-owned CAD domain marks object rows separately.
pub fn document_tree_selected_ids(document: &CadSnapshot, runtime: &CadPlayRuntime) -> UiAssemblyResult<Option<UiFixedList<String>>> {
    if let (Some(model_definition_id), Some(reference_id)) = (runtime.selected_reference_model_definition_id.as_deref(), runtime.selected_reference_id.as_deref()) {
        let mut ids = UiFixedList::default();
        ids.try_push(format!("cad-reference:{model_definition_id}:{reference_id}")).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad selected id admission failed"))?;
        return Ok(Some(ids));
    }
    let selected = runtime.selected_node_ids.first();
    let entry = selected.and_then(|id| document.annotations.iter().find(|row| &row.id == id).map(|row| format!("cad-annotation:{}", row.id)).or_else(|| document.construction_planes.iter().find(|row| &row.id == id).map(|row| format!("cad-plane:{}", row.id))));
    if let Some(entry) = entry {
        let mut ids = UiFixedList::default();
        ids.try_push(entry).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad selected id admission failed"))?;
        return Ok(Some(ids));
    }
    if let Some(layer) = runtime.selected_node_ids.first().and_then(|id| document.layers.iter().find(|layer| &layer.id == id)) {
        let mut ids = UiFixedList::default();
        ids.try_push(format!("cad-layer:{}", layer.id)).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad selected id admission failed"))?;
        return Ok(Some(ids));
    }
    Ok(None)
}

pub fn document_tree_highlighted_ids(document: &CadSnapshot, runtime: &CadPlayRuntime) -> UiAssemblyResult<Option<UiFixedList<String>>> {
    let Some(hovered) = runtime.hovered_reference_id.as_deref() else {
        return Ok(None);
    };
    for pane in CadPaneId::all() {
        let model_definition_id = pane.model_definition_id();
        if document.references_by_model_definition_id.get(model_definition_id).is_some_and(|rows| rows.iter().any(|row| row.id == hovered)) {
            let mut ids = UiFixedList::default();
            ids.try_push(format!("cad-reference:{model_definition_id}:{hovered}")).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad highlighted id admission failed"))?;
            return Ok(Some(ids));
        }
    }
    Ok(None)
}

/// 🌳️ One pane's object section: namespaced by `id_suffix`, always expanded, windowed against the
/// host's own open/scroll state so the section reports its full `total` and materialises only the
/// rows on screen.
pub(crate) fn document_pane_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, label: LabelText, id_suffix: &str, objects: &[CadObject], geometry: Option<&CadGeometry>, labels: &CadLabels, axes: Option<(semio_ui_locale::Terminology, semio_ui_locale::Locale)>) -> UiAssemblyResult<PanelTreeBuilder> {
    builder.window_section_or_placeholder(windows, &format!("cad-play-document.{id_suffix}"), Some(ui_label(label.as_str())?), true, objects, |object| object_tree_item(windows, id_suffix, object, geometry, labels, axes), ui_label(labels.none_placeholder.as_str())?)
}

/// 🌳️ One pane's references section: collapsed by default, "(none)"-placeholder when empty.
pub fn artifact_references_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, document: &CadSnapshot, model_definition_id: &str, labels: &CadLabels) -> UiAssemblyResult<PanelTreeBuilder> {
    builder.window_section_or_placeholder(
        windows,
        &format!("cad-play-document.references.{model_definition_id}"),
        Some(ui_label(labels.references.as_str())?),
        false,
        references_for(document, model_definition_id),
        |reference| reference_tree_item(model_definition_id, reference, labels),
        ui_label(labels.none_placeholder.as_str())?,
    )
}

/// 🌳️ The document tree. Each pane lists the objects its composed `s.stdio.semio@v1/model` child holds now — the same
/// composed panes the world scenes read (`envelope.panes`, design §20.15); a pane without a handle lists nothing rather
/// than a fabricated placeholder.
pub fn build_document_tree(envelope: &CadPlayView, labels: &CadLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let document = &envelope.document;
    let shown = CadPaneId::all().map(|pane| cad_presented_objects(&envelope.panes.pane(pane).objects, &document.layers));
    let panes = &shown;
    let objects_of = move |wanted: CadPaneId| -> &[CadObject] { panes[wanted.index()].as_slice() };

    let mut builder = PanelTreeBuilder::new("cad-play-document")?.interaction_domain(CAD_PLAY_CONTROLLER_ID, CAD_INTERACTION_DOMAIN)?;
    builder = document_pane_section(builder, windows, labels.pane_shape, "shape", objects_of(CadPaneId::Shape), envelope.panes.pane(CadPaneId::Shape).geometry(CadPaneId::Shape), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_SHAPE, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_building, "building", objects_of(CadPaneId::Building), envelope.panes.pane(CadPaneId::Building).geometry(CadPaneId::Building), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_BUILDING, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_energy, "energy", objects_of(CadPaneId::Energy), envelope.panes.pane(CadPaneId::Energy).geometry(CadPaneId::Energy), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_ENERGY, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_structure_classic, "structure-classic", objects_of(CadPaneId::StructureClassic), envelope.panes.pane(CadPaneId::StructureClassic).geometry(CadPaneId::StructureClassic), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC, labels)?;
    if !document.layers.is_empty() {
        let members = |layer: &CadLayer| shown.iter().flatten().filter(|object| object.styling.layer.as_ref() == Some(&layer.id)).count();
        builder = builder.window_section(windows, "cad-play-document.layers", Some(ui_label(labels.layers.as_str())?), true, &document.layers, |layer| layer_tree_item(layer, members(layer), labels))?;
    }
    if !document.annotations.is_empty() {
        builder = builder.window_section(windows, "cad-play-document.annotations", Some(ui_label(labels.annotations.as_str())?), true, &document.annotations, |annotation| annotation_tree_item(envelope, annotation, labels))?;
    }
    let worlds = [("world.xy", labels.plane_world_xy), ("world.xz", labels.plane_world_xz), ("world.yz", labels.plane_world_yz)];
    builder = builder.window_section(windows, "cad-play-document.world-planes", Some(ui_label(labels.construction_planes.as_str())?), false, &worlds, |(id, name)| world_plane_tree_item(id, name.as_str(), labels))?;
    if !document.construction_planes.is_empty() {
        builder = builder.window_section(windows, "cad-play-document.planes", Some(ui_label(labels.construction_planes.as_str())?), true, &document.construction_planes, |plane| construction_plane_tree_item(plane, &document.layers, labels))?;
    }
    builder = builder.window_section(windows, "cad-play-document.nodes", Some(ui_label(labels.nodes.as_str())?), true, &document.nodes, |node| node_tree_item(node, shown.iter().flatten().filter(|object| object.styling.node.as_ref() == Some(&node.id)).count(), labels))?;
    if let Some(ids) = document_tree_highlighted_ids(document, &envelope.runtime)? {
        builder = builder.highlighted(ids)?;
    }
    let mut tree = builder.build()?;
    if let Some(ids) = document_tree_selected_ids(document, &envelope.runtime)? {
        for row in tree.children.iter_mut().flat_map(|section| section.children.iter_mut()) {
            if ids.iter().any(|id| id == row.key.as_str()) {
                if let ui::Component::TreeItem(props) = &mut row.component {
                    props.selected = Some(true);
                }
            }
        }
    }
    Ok(tree)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
