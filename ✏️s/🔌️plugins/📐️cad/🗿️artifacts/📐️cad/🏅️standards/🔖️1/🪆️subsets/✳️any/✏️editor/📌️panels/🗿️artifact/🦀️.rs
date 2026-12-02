//! 📄️ CAD play app panel — the document tree: every pane's objects (with their primitive children)
//! and reference overlays, plus the scene's nodes.

use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::object_name, editor::cad::terminology::typology_label, editor::cad::terminology::node_name, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_tree_item_static, ui_label, ui_value_bool, ui_value_list, ui_value_map, ui_value_text, CadPlayRuntime, CadPlayView, CAD_INTERACTION_DOMAIN, CAD_PLAY_CONTROLLER_ID};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_cad_cad_inferences::{CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC};
use semio_s_artifact_cad_cad_model::{snapshot::CadNode, snapshot::CadPaneId, snapshot::CadReference, snapshot::CadSnapshot};
use semio_plugin::plugin_app_close_prelude::{BuiltNode, RowActionPlacement};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_window_item;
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
pub fn object_tree_item(windows: &TreeWindows<'_>, id_suffix: &str, object: &CadObject, labels: &CadLabels, axes: Option<(semio_ui_locale::Terminology, semio_ui_locale::Locale)>) -> UiAssemblyResult<BuiltNode> {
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
    tree_window_item(windows, item, &object.id, false, &object.primitives, |primitive| {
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
pub fn node_tree_item(node: &CadNode, labels: &CadLabels) -> UiAssemblyResult<BuiltNode> {
    let admission = || PluginAssemblyError::new("ui.fixed-capacity", "cad node row admission failed");
    let args = ui_value_map([("nodeIds", ui_value_list([ui_value_text(&node.id)?])?)])?;
    ui::tree_item(ui_label(&node_name(node, labels))?)
        .try_id(format!("cad-node:{}", node.id))
        .map_err(|_| admission())?
        .icon(ui_key("git-branch")?)
        .target(row_target(CAD_PLAY_CONTROLLER_ID, Some(args), Some("setNodeSelection"))?)
        .try_build()
        .map_err(|_| admission())
}

/// 🗂️ The `document.references_by_model_definition_id` lookup repeated once per pane in `build_document_tree`.
pub fn references_for<'a>(document: &'a CadSnapshot, model_definition_id: &str) -> &'a [CadReference] {
    document.references_by_model_definition_id.get(model_definition_id).map_or(&[][..], |rows| rows.as_slice())
}

/// 🕹️ Only the app-owned reference-overlay selection is resolved here — mesh object selection is
/// the framework-owned `"cad"` domain the built tree is bound to (`PanelTreeBuilder::interaction_domain`),
/// which marks object rows by their raw ids itself.
pub fn document_tree_selected_ids(_document: &CadSnapshot, runtime: &CadPlayRuntime) -> UiAssemblyResult<Option<UiFixedList<String>>> {
    if let (Some(model_definition_id), Some(reference_id)) = (runtime.selected_reference_model_definition_id.as_deref(), runtime.selected_reference_id.as_deref()) {
        let mut ids = UiFixedList::default();
        ids.try_push(format!("cad-reference:{model_definition_id}:{reference_id}")).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad selected id admission failed"))?;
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
pub(crate) fn document_pane_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, label: LabelText, id_suffix: &str, objects: &[CadObject], labels: &CadLabels, axes: Option<(semio_ui_locale::Terminology, semio_ui_locale::Locale)>) -> UiAssemblyResult<PanelTreeBuilder> {
    builder.window_section(windows, &format!("cad-play-document.{id_suffix}"), Some(ui_label(label.as_str())?), true, objects, |object| object_tree_item(windows, id_suffix, object, labels, axes))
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
    let objects_of = |wanted: CadPaneId| -> &[CadObject] { envelope.panes.pane(wanted).objects.as_slice() };
    let document = &envelope.document;

    let mut builder = PanelTreeBuilder::new("cad-play-document")?.interaction_domain(CAD_PLAY_CONTROLLER_ID, CAD_INTERACTION_DOMAIN)?;
    builder = document_pane_section(builder, windows, labels.pane_shape, "shape", objects_of(CadPaneId::Shape), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_SHAPE, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_building, "building", objects_of(CadPaneId::Building), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_BUILDING, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_energy, "energy", objects_of(CadPaneId::Energy), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_ENERGY, labels)?;
    builder = document_pane_section(builder, windows, labels.pane_structure_classic, "structure-classic", objects_of(CadPaneId::StructureClassic), labels, envelope.axes)?;
    builder = artifact_references_section(builder, windows, document, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC, labels)?;
    builder = builder.window_section(windows, "cad-play-document.nodes", Some(ui_label(labels.nodes.as_str())?), true, &document.nodes, |node| node_tree_item(node, labels))?;
    if let Some(ids) = document_tree_selected_ids(document, &envelope.runtime)? {
        builder = builder.selected(ids)?;
    }
    if let Some(ids) = document_tree_highlighted_ids(document, &envelope.runtime)? {
        builder = builder.highlighted(ids)?;
    }
    builder.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
