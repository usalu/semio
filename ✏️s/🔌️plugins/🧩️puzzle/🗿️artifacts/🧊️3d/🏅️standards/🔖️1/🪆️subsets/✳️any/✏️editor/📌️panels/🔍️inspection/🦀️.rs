//! 🌳️ 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `Puzzle3dPlayApp::render_with_request_context`
//! 🔍️ Puzzle 3d play app panel — the field inspector for whatever is selected. 🕹️ ticket
//! resolves the live `vortex` domain once per render and hands the selection here as a
//! [`Puzzle3dInteractionSnapshot`], so this panel switches on the granularity the user actually
//! picked at (object / vortex / attraction / target volume / reference) and renders THAT entity's real
//! fields. An empty selection falls back to the document summary.
//!
//! 🪟️ The selected-id list is a windowed section of its own ([`IDS_SECTION`]): it stamps the full
//! selection size and materialises only the host's requested row window, so a wide selection scrolls
//! instead of ending in a dead `+N` that no cursor ever advanced.
//!
//! 🩹️ Every mutating row dispatches `patchInspector` with an explicit `{entity, ids, field, value}` —
//! the same arg shape `🎮️commands/🩹️patch-inspector/🦀️.rs` accepts — so the panel never relies on that
//! command's own selection fallback.

use semio_s_artifact_puzzle_3d_editor_terminology::Puzzle3dLabels;
use {semio_s_artifact_puzzle_3d_editor_snapshot::object_scale_json, semio_s_artifact_puzzle_3d_model::puzzle3d_vortex_full_id, semio_s_artifact_puzzle_3d_editor_snapshot::target_volume_scale_json, semio_s_artifact_puzzle_3d_editor_session::ui_label, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dAttraction, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dSceneSnapshot, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dInteractionSnapshot, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dObject, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dReference, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dScene, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dTargetVolume, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dVortex, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_GRANULARITY_ATTRACTION, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_GRANULARITY_OBJECT, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_GRANULARITY_REFERENCE, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_GRANULARITY_TARGET_VOLUME, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_GRANULARITY_VORTEX, semio_s_artifact_puzzle_3d_editor_snapshot::PUZZLE3D_PLAY_CONTROLLER_ID};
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
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const BODY_KEY: &str = "puzzle.3d.play.inspector";
const ROOT: &str = "puzzle3d-play-inspector";
/// 🪟️ The windowed section the selected ids are listed in — the node key the host reports its
/// open/scroll window for.
pub const IDS_SECTION: &str = "puzzle3d-play-inspector.ids";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BODY_KEY.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Rows
fn error(scope: &'static str) -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.inspection.fields", scope)
}

fn push(fields: &mut UiFixedList<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    fields.try_push(node?).map_err(|_| error("puzzle3d inspector field admission failed"))
}

/// 🧾️ One read-only `label` / `value` row.
fn read_only(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<()> {
    push(fields, tree_item_desc(format!("{ROOT}.{id}"), ui_label(label)?, Some(value.to_string())))
}

fn vec3(value: [f64; 3]) -> String {
    format!("{}, {}, {}", value[0], value[1], value[2])
}

fn vec4(value: [f64; 4]) -> String {
    format!("{}, {}, {}, {}", value[0], value[1], value[2], value[3])
}

fn representation_selected(object: &Puzzle3dObject, id: &str, url: &str) -> bool {
    object.representation_id.as_deref() == Some(id) && object.mesh_url.as_deref() == Some(url)
}

fn text_value(value: &str) -> UiAssemblyResult<UiValue> {
    semio_plugin::UiText::try_from_str(value).map(UiValue::Text).ok_or_else(|| error("puzzle3d inspector action text admission failed"))
}

/// 🪙️ The flag row's `ids` argument list. The process-wide argument arena, not a row quota, is the
/// ceiling here: ids are admitted until the fixed list refuses one, and a shorter list still flips
/// every id it names. There is no page cursor to reconcile it with any more — the row window the ids
/// SECTION shows is host-owned and independent of what one action argument can carry.
fn id_list_value(ids: &[String]) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| error("puzzle3d inspector action list admission failed"))?;
    for id in ids {
        if builder.push(text_value(id)?).is_err() {
            break;
        }
    }
    Ok(UiValue::List(builder.finish()))
}

/// 🩹️ One `patchInspector` toggle row — flips a boolean `field` (`hidden`/`locked`) on every id in
/// `ids`, the two fields that command accepts for any entity.
fn flag_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, labels: &Puzzle3dLabels, entity: &str, ids: &[String], field: &str, pressed: bool) -> UiAssemblyResult<()> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| error("puzzle3d inspector action map admission failed"))?;
    for (key, value) in [("entity", text_value(entity)?), ("field", text_value(field)?), ("ids", id_list_value(ids)?), ("value", UiValue::Bool(!pressed))] {
        builder.push(key.to_owned(), value).map_err(|_| error("puzzle3d inspector action map entry admission failed"))?;
    }
    let action = ActionFactory::new(PUZZLE3D_PLAY_CONTROLLER_ID).action("patchInspector", Some(UiValue::Map(builder.finish())))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, Some(if pressed { labels.yes.as_str() } else { labels.no.as_str() }.to_owned()), action))
}
//#endregion 🔖️Rows

//#region 🔖️Sections
fn object_fields(object: &Puzzle3dObject, ids: &[String], labels: &Puzzle3dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "object.id", labels.id.as_str(), &object.id)?;
    read_only(&mut fields, "object.label", labels.label.as_str(), object.label.as_deref().unwrap_or_default())?;
    read_only(&mut fields, "object.kind", labels.kind.as_str(), object.object_kind.as_deref().unwrap_or_default())?;
    read_only(&mut fields, "object.origin", labels.origin.as_str(), vec3(object.origin))?;
    read_only(&mut fields, "object.orientation", labels.orientation.as_str(), vec4(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])))?;
    read_only(&mut fields, "object.scale", labels.scale.as_str(), vec3(object_scale_json(object)))?;
    read_only(&mut fields, "object.mesh-url", labels.mesh_url.as_str(), object.mesh_url.as_deref().unwrap_or_default())?;
    read_only(&mut fields, "object.vortices", labels.vortices.as_str(), object.vortices.len())?;
    flag_row(&mut fields, "object.hidden", labels.hidden.as_str(), labels, PUZZLE3D_GRANULARITY_OBJECT, ids, "hidden", object.hidden)?;
    flag_row(&mut fields, "object.locked", labels.locked.as_str(), labels, PUZZLE3D_GRANULARITY_OBJECT, ids, "locked", object.locked)?;
    Ok(fields)
}

fn vortex_fields(object: &Puzzle3dObject, vortex: &Puzzle3dVortex, labels: &Puzzle3dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "vortex.full-id", labels.full_id.as_str(), puzzle3d_vortex_full_id(&object.id, &vortex.id))?;
    read_only(&mut fields, "vortex.object", labels.object.as_str(), &object.id)?;
    read_only(&mut fields, "vortex.kind", labels.vortex_kind.as_str(), vortex.vortex_kind.as_deref().unwrap_or_default())?;
    read_only(&mut fields, "vortex.position", labels.position.as_str(), vec3(vortex.position))?;
    read_only(&mut fields, "vortex.direction", labels.direction.as_str(), vec3(vortex.direction.unwrap_or([0.0, 0.0, -1.0])))?;
    read_only(&mut fields, "vortex.radius", labels.radius.as_str(), vortex.radius.unwrap_or(0.36))?;
    Ok(fields)
}

fn attraction_fields(attraction: &Puzzle3dAttraction, labels: &Puzzle3dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "attraction.id", labels.id.as_str(), &attraction.id)?;
    read_only(&mut fields, "attraction.attracting", labels.attracting.as_str(), &attraction.attracting)?;
    read_only(&mut fields, "attraction.attracted", labels.attracted.as_str(), &attraction.attracted)?;
    read_only(&mut fields, "attraction.gap", labels.gap.as_str(), attraction.gap)?;
    read_only(&mut fields, "attraction.shift", labels.shift.as_str(), attraction.shift)?;
    read_only(&mut fields, "attraction.rise", labels.rise.as_str(), attraction.rise)?;
    read_only(&mut fields, "attraction.rotation", labels.rotation_deg.as_str(), attraction.rotation)?;
    read_only(&mut fields, "attraction.turn", labels.turn_deg.as_str(), attraction.turn)?;
    read_only(&mut fields, "attraction.tilt", labels.tilt_deg.as_str(), attraction.tilt)?;
    Ok(fields)
}

fn target_volume_fields(volume: &Puzzle3dTargetVolume, ids: &[String], labels: &Puzzle3dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "target-volume.id", labels.id.as_str(), &volume.id)?;
    read_only(&mut fields, "target-volume.origin", labels.origin.as_str(), vec3(volume.origin))?;
    read_only(&mut fields, "target-volume.orientation", labels.orientation.as_str(), vec4(volume.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])))?;
    read_only(&mut fields, "target-volume.scale", labels.scale.as_str(), vec3(target_volume_scale_json(volume)))?;
    flag_row(&mut fields, "target-volume.hidden", labels.hidden.as_str(), labels, PUZZLE3D_GRANULARITY_TARGET_VOLUME, ids, "hidden", volume.hidden)?;
    flag_row(&mut fields, "target-volume.locked", labels.locked.as_str(), labels, PUZZLE3D_GRANULARITY_TARGET_VOLUME, ids, "locked", volume.locked)?;
    Ok(fields)
}

fn reference_fields(reference: &Puzzle3dReference, ids: &[String], labels: &Puzzle3dLabels) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    read_only(&mut fields, "reference.id", labels.id.as_str(), &reference.id)?;
    read_only(&mut fields, "reference.source-url", labels.source_url.as_str(), &reference.source.url)?;
    read_only(&mut fields, "reference.media-kind", labels.media_kind.as_str(), reference.source.media_kind.as_deref().unwrap_or_default())?;
    read_only(&mut fields, "reference.origin", labels.origin.as_str(), vec3(reference.origin))?;
    read_only(&mut fields, "reference.width-world", labels.width.as_str(), reference.width_world)?;
    flag_row(&mut fields, "reference.hidden", labels.hidden.as_str(), labels, PUZZLE3D_GRANULARITY_REFERENCE, ids, "hidden", reference.hidden)?;
    flag_row(&mut fields, "reference.locked", labels.locked.as_str(), labels, PUZZLE3D_GRANULARITY_REFERENCE, ids, "locked", reference.locked)?;
    Ok(fields)
}

/// 🪟️ One entity's inspector body: the windowed selected-id section (only when the selection names
/// ids at all) followed by that entity's own field group.
fn entity_tree(id: &str, label: &str, ids: &[String], fields: UiAssemblyResult<UiFixedList<BuiltNode>>, windows: &TreeWindows<'_>, labels: &Puzzle3dLabels) -> UiAssemblyResult<BuiltNode> {
    let fields = fields?;
    let mut builder = PanelTreeBuilder::new(ROOT)?;
    if !ids.is_empty() {
        builder = builder.window_section(windows, IDS_SECTION, Some(ui_label(labels.id.as_str())?), true, ids, |id: &String| tree_item_desc(format!("{IDS_SECTION}.{id}"), ui_label(labels.id.as_str())?, Some(id.clone())))?;
    }
    builder.section(format!("{ROOT}.{id}"), Some(ui_label(label)?), true, fields)?.build()
}

fn object_tree(scene: &Puzzle3dSceneSnapshot, object: &Puzzle3dObject, ids: &[String], windows: &TreeWindows<'_>, labels: &Puzzle3dLabels) -> UiAssemblyResult<BuiltNode> {
    let mut builder = PanelTreeBuilder::new(ROOT)?;
    if !ids.is_empty() {
        builder = builder.window_section(windows, IDS_SECTION, Some(ui_label(labels.id.as_str())?), true, ids, |id: &String| tree_item_desc(format!("{IDS_SECTION}.{id}"), ui_label(labels.id.as_str())?, Some(id.clone())))?;
    }
    builder = builder.section(format!("{ROOT}.object"), Some(ui_label(labels.object.as_str())?), true, object_fields(object, ids, labels)?)?;
    let kinds = semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_catalog_entries(scene, "objects");
    let mut matching = kinds.iter().filter(|kind| object.object_kind.as_deref().filter(|id| !id.is_empty()).is_some_and(|id| kind.get("id").and_then(|value| value.as_str()) == Some(id)));
    if let Some(kind) = matching.next().filter(|_| matching.next().is_none()) {
        let rows = kind.get("representations").and_then(|value| value.as_array()).unwrap_or(&[]);
        builder = builder.window_indexed_section(windows, &format!("{ROOT}.representations"), Some(ui_label(labels.representations.as_str())?), true, rows.len(), |index| {
            let row = &rows[index];
            let id = row.get("id").and_then(|value| value.as_str()).unwrap_or("");
            let url = row.get("url").and_then(|value| value.as_str()).unwrap_or("");
            let name = row.get("name").and_then(|value| value.as_str()).filter(|name| !name.is_empty()).unwrap_or(id);
            let key = format!("{ROOT}.representations.{index}.{id}");
            if id.is_empty() || url.is_empty() { return tree_item_desc(key, ui_label(name)?, None); }
            let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| error("puzzle3d representation action admission failed"))?;
            for (key, value) in [("entity", text_value("object")?), ("field", text_value("representation")?), ("ids", id_list_value(std::slice::from_ref(&object.id))?), ("value", text_value(id)?)] {
                args.push(key.to_owned(), value).map_err(|_| error("puzzle3d representation action entry admission failed"))?;
            }
            let action = ActionFactory::new(PUZZLE3D_PLAY_CONTROLLER_ID).action("patchInspector", Some(UiValue::Map(args.finish())))?;
            let selected = representation_selected(object, id, url);
            let description = Some(if selected { labels.yes.as_str() } else { labels.no.as_str() }.to_owned());
            tree_item_with_action(key, ui_label(name)?, description, action)
        })?;
    }
    builder.build()
}

/// 🈳️ The document summary — what an empty (or unresolvable) selection shows.
fn summary(scene_snapshot: &Puzzle3dSceneSnapshot, labels: &Puzzle3dLabels) -> UiAssemblyResult<BuiltNode> {
    let rows = ui_node_list([
        tree_item_desc(format!("{ROOT}.schema"), ui_label(labels.schema.as_str())?, Some(scene_snapshot.schema.clone())),
        tree_item_desc(format!("{ROOT}.domain"), ui_label(labels.domain.as_str())?, Some(scene_snapshot.domain.clone())),
        tree_item_desc(format!("{ROOT}.objects"), ui_label(labels.objects.as_str())?, Some(scene_snapshot.objects.len().to_string())),
    ])?;
    PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.empty"), Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, rows)?.build()
}

/// 🔍️ The selected entity's own field group, or `None` when the selection resolves to nothing in this
/// document (a just-deleted id, or a granularity with no inspectable body such as `kind`).
fn selected_section(scene_snapshot: &Puzzle3dSceneSnapshot, interaction: &Puzzle3dInteractionSnapshot, windows: &TreeWindows<'_>, labels: &Puzzle3dLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    match interaction.granularity.as_str() {
        PUZZLE3D_GRANULARITY_OBJECT => {
            let ids = interaction.selected_object_ids();
            scene_snapshot.objects.iter().find(|object| Some(&object.id) == ids.first()).map(|object| object_tree(scene_snapshot, object, ids, windows, labels))
        }
        PUZZLE3D_GRANULARITY_VORTEX => interaction.selected_vortex_ids().first().and_then(|full_id| {
            scene_snapshot
                .objects
                .iter()
                .find_map(|object| object.vortices.iter().find(|vortex| &puzzle3d_vortex_full_id(&object.id, &vortex.id) == full_id).map(|vortex| (object, vortex)))
                .map(|(object, vortex)| entity_tree("vortex", labels.vortex.as_str(), &[], vortex_fields(object, vortex, labels), windows, labels))
        }),
        PUZZLE3D_GRANULARITY_ATTRACTION => {
            let id = interaction.selected_attraction_ids().first();
            id.and_then(|id| scene_snapshot.attractions.iter().find(|attraction| &attraction.id == id))
                .map(|attraction| entity_tree("attraction", labels.attraction.as_str(), &[], attraction_fields(attraction, labels), windows, labels))
        }
        PUZZLE3D_GRANULARITY_TARGET_VOLUME => {
            let ids = interaction.selected_target_volume_ids();
            scene_snapshot
                .target_volumes
                .iter()
                .find(|volume| Some(&volume.id) == ids.first())
                .map(|volume| entity_tree("target-volume", labels.target_volume.as_str(), ids, target_volume_fields(volume, ids, labels), windows, labels))
        }
        PUZZLE3D_GRANULARITY_REFERENCE => {
            let ids = interaction.selected_reference_ids();
            scene_snapshot
                .references
                .iter()
                .find(|reference| Some(&reference.id) == ids.first())
                .map(|reference| entity_tree("reference", labels.reference.as_str(), ids, reference_fields(reference, ids, labels), windows, labels))
        }
        _ => None,
    }
    .or_else(|| {
        let ids = &interaction.selected;
        scene_snapshot.objects.iter().find(|object| ids.iter().any(|id| id == &object.id)).map(|object| object_tree(scene_snapshot, object, ids, windows, labels))
    })
    .or_else(|| {
        let ids = &interaction.selected;
        scene_snapshot
            .objects
            .iter()
            .find(|object| object.vortices.iter().any(|vortex| ids.iter().any(|id| id == &vortex.id || id == &puzzle3d_vortex_full_id(&object.id, &vortex.id))))
            .map(|object| object_tree(scene_snapshot, object, std::slice::from_ref(&object.id), windows, labels))
    })
}
//#endregion 🔖️Sections

//#region 🔖️Render
pub fn render(envelope: &Puzzle3dScene, interaction: &Puzzle3dInteractionSnapshot, term_labels: &Puzzle3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    match selected_section(&envelope.scene_snapshot, interaction, windows, term_labels) {
        Some(section) => section,
        None => summary(&envelope.scene_snapshot, term_labels),
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
