//! 📄️ Lowpoly play app panel — the document tree: object groups, mesh objects and, per object, its vertex/edge/face
//! component groups. Groups nest; objects and groups rename in place, move by drag and drop and carry visibility and lock icons.
//!
//! 🪟️ All THREE nesting levels are **virtualised**, not built eagerly. The `meshes` section windows the
//! objects, each object row windows its three component groups, and each group row windows one leaf per
//! raw mesh element id. A real lowpoly mesh has hundreds of vertices per object; building one row each
//! used to overflow the fixed child list and fail the whole panel with `ui.fixed-capacity`. Only the
//! entry ids are materialised eagerly (a `Vec<u32>` per group) — the row closure runs once per row the
//! host's window actually asks for. Picks cost zero argument arena: the tree carries ONE
//! `interactionSelect` binding and each row names only its granularity.

use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, document_target_row_id, flagged_objects, resolve_active_object_id, LowpolyView, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN, HIDDEN_OBJECTS_PARAM, LOCKED_OBJECTS_PARAM};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, ui_label, ui_value_list, ui_value_map, ui_value_number, ui_value_text, lowpoly_controller_id};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyGroup, LowpolyObject};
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
use semio_plugin::UiText;
use semio_plugin::UiFixedMap;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_BODY_ARTIFACT: &str = "lowpoly.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(LOWPOLY_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Rows
fn admission(reason: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", reason)
}

fn ui_key(value: &str, reason: &'static str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| admission(reason))
}

/// 🕹️ One pick row of the "mesh" domain: keyed by the RAW target id the domain itself uses
/// (`document_object_row_id`/`document_target_row_id`) and carrying only its granularity — the
/// activation a click needs is the ONE tree-level `interactionSelect` binding
/// `PanelTreeBuilder::interaction_domain` stamps, so the per-row `mesh_select_action` argument map
/// (a domain id, a merge and a JSON target list, per row) is gone.
fn pick_item(id: &str, label: impl AsRef<str>, icon: &str, granularity: &str) -> UiAssemblyResult<ui::TreeItemBuilder> {
    Ok(ui::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| admission("lowpoly row id admission failed"))?
        .icon(ui_key(icon, "lowpoly row icon admission failed")?)
        .granularity(ui_key(granularity, "lowpoly row granularity admission failed")?))
}

/// 🧩️ One object's component group: the mesh granularity it picks at, and the raw element ids a window
/// indexes into. Only the ids are materialised here — a row is built per element the host asks for.
struct ComponentGroup {
    mode: &'static str,
    label: LabelText,
    icon: &'static str,
    ids: Vec<u32>,
}

fn component_groups(object: &LowpolyObject, doc: &LowpolyDocument, labels: &LowpolyLabels) -> [ComponentGroup; 3] {
    let mesh = doc.object_index(&object.id).ok().and_then(|index| doc.mesh_at(index));
    let ids = |count: usize| (0..count as u32).collect::<Vec<u32>>();
    [
        ComponentGroup { mode: "vertex", label: labels.vertices, icon: "circle", ids: ids(mesh.map_or(0, |entry| entry.vertex_count())) },
        ComponentGroup { mode: "edge", label: labels.edges, icon: "minus", ids: ids(mesh.map_or(0, |entry| entry.edge_count())) },
        ComponentGroup { mode: "face", label: labels.faces, icon: "square", ids: ids(mesh.map_or(0, |entry| entry.face_count())) },
    ]
}

/// 🔁️ A face row keeps its own `flipFaces` menu action on the row's ONE target `{faceIds}` — a row action is not a pick,
/// so it survives the domain migration untouched.
fn with_flip_normal(item: ui::TreeItemBuilder, id: u32, labels: &LowpolyLabels) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let face_ids = ui_value_list([ui_value_number(f64::from(id))])?;
    let target = row_target(lowpoly_controller_id(), Some(ui_value_map([("faceIds", face_ids)])?), None)?;
    item.target(target).try_row_action(row_action("flip-vertical", labels.flip_normal.as_str(), "flipFaces", RowActionPlacement::Menu)?).map_err(|_| admission("lowpoly face row action admission failed"))
}

fn element_row(object_id: &str, group: &ComponentGroup, id: u32, labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let row_id = document_target_row_id(object_id, group.mode, id);
    let item = pick_item(&row_id, format!("{} {id}", group.label.as_str()), group.icon, group.mode)?;
    let item = if group.mode == "face" { with_flip_normal(item, id, labels)? } else { item };
    item.try_build().map_err(|_| admission("lowpoly component row admission failed"))
}

fn group_row(object_id: &str, group: &ComponentGroup, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("lowpoly-document.{object_id}.{}.group", group.mode);
    let item = ui::tree_item(ui_label(group.label.as_str())?)
        .try_id(&id)
        .map_err(|_| admission("lowpoly component group id admission failed"))?
        .icon(ui_key(group.icon, "lowpoly component group icon admission failed")?)
        .description(UiText::try_from_string(group.ids.len().to_string()).map_err(|_| admission("lowpoly component count admission failed"))?);
    tree_window_item(windows, item, &id, false, &group.ids, |element| element_row(object_id, group, *element, labels))
}

/// 🚩️ Visibility, lock and the flag icons of one row, read off the objects the row stands for.
struct RowFlags {
    hidden: bool,
    locked: bool,
}

fn row_flags(view: LowpolyView<'_>, ids: &[String]) -> RowFlags {
    let all = |key: &str| {
        let flagged = flagged_objects(view.config, key);
        !ids.is_empty() && ids.iter().all(|id| flagged.contains(id))
    };
    RowFlags { hidden: all(HIDDEN_OBJECTS_PARAM), locked: all(LOCKED_OBJECTS_PARAM) }
}

/// 🧰️ The row's own actions: visibility and lock as row icons, the rest in the row menu; all of them fire on the row's one target.
fn with_row_actions(item: ui::TreeItemBuilder, key: &'static str, id: &str, flags: &RowFlags, menu: &[(&str, &str, &str)], labels: &LowpolyLabels) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let target = row_target(lowpoly_controller_id(), Some(ui_value_map([(key, ui_value_text(id)?)])?), None)?;
    let mut item = item.target(target).dimmed(flags.hidden);
    let shown = [
        (if flags.hidden { "eye-off" } else { "eye" }, if flags.hidden { labels.show_object } else { labels.hide_object }, "toggleObjectHidden"),
        (if flags.locked { "lock" } else { "unlock" }, if flags.locked { labels.unlock_object } else { labels.lock_object }, "toggleObjectLocked"),
    ];
    for (icon, label, verb) in shown {
        item = item.try_row_action(row_action(icon, label.as_str(), verb, RowActionPlacement::Row)?).map_err(|_| admission("lowpoly object row action admission failed"))?;
    }
    for (icon, label, verb) in menu {
        item = item.try_row_action(row_action(icon, label, verb, RowActionPlacement::Menu)?).map_err(|_| admission("lowpoly object row menu admission failed"))?;
    }
    Ok(item)
}

/// 🫳️ Makes a row a drag source and drop target of the object tree; a group row also takes rows inside.
fn draggable(item: ui::TreeItemBuilder, id: &str, nest: bool) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let mut data = UiFixedMap::default();
    let payload = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("objectId".into(), semio_framework_pack_json::Value::String(id.into()))]));
    data.try_push(ui_key(ui::TREE_ROW_REORDER_MIME, "lowpoly drag type admission failed")?, ui_key(&payload, "lowpoly drag payload admission failed")?).map_err(|_| admission("lowpoly drag data admission failed"))?;
    if nest {
        data.try_push(ui_key(ui::TREE_ROW_NEST_MIME, "lowpoly drag type admission failed")?, ui_key("", "lowpoly drag payload admission failed")?).map_err(|_| admission("lowpoly drag data admission failed"))?;
    }
    Ok(item.draggable(true).drag_data(data))
}

/// ✏️ The tree's inline rename: a `commit` binding whose `value` the host replaces with the typed name.
fn renamable(item: ui::TreeItemBuilder, verb: &str, args: semio_plugin::UiValue) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let (action, args) = lowpoly_action(verb, Some(args))?;
    item.try_on_with(ui::Trigger::Commit, action, args.ok_or_else(|| admission("lowpoly rename admission failed"))?).map_err(|_| admission("lowpoly rename admission failed"))
}

fn object_row(view: LowpolyView<'_>, object: &LowpolyObject, doc: &LowpolyDocument, active_id: &str, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let row_id = document_object_row_id(&object.id);
    let flags = row_flags(view, std::slice::from_ref(&object.id));
    let item = pick_item(&row_id, object.name.clone(), "box", MESH_GRANULARITY_OBJECT)?;
    let menu = [
        ("arrow-up", labels.move_up.as_str(), "moveObjectOrder"),
        ("copy", labels.layer_duplicate.as_str(), "duplicateObject"),
        ("folder", labels.group_objects.as_str(), "groupObjects"),
        ("maximize-2", labels.isolate.as_str(), "isolateSelection"),
        ("eye", labels.show_all.as_str(), "showAllObjects"),
    ];
    let item = with_row_actions(item, "objectId", &object.id, &flags, &menu, labels)?;
    let item = draggable(item, &object.id, false)?;
    let item = renamable(item, "patchObject", ui_value_map([("objectId", ui_value_text(&object.id)?), ("field", ui_value_text("name")?), ("value", ui_value_text(&object.name)?)])?)?;
    let groups = component_groups(object, doc, labels);
    tree_window_item(windows, item, &row_id, object.id == active_id, &groups, |group| group_row(&object.id, group, labels, windows))
}

/// 🌿️ One row of the object outline.
enum OutlineRow<'a> {
    Group(&'a LowpolyGroup),
    Object(&'a LowpolyObject),
}

/// 🌳️ The rows of `ids` in order; ids that name nothing are skipped, `above` keeps a group from appearing inside itself.
fn outline_rows<'a>(view: LowpolyView<'a>, ids: &[String], above: &[&str]) -> Vec<OutlineRow<'a>> {
    ids.iter()
        .filter_map(|id| match view.snapshot.group(id) {
            Some(group) => (!above.contains(&group.id.as_str())).then_some(OutlineRow::Group(group)),
            None => view.snapshot.objects.iter().find(|object| &object.id == id).map(OutlineRow::Object),
        })
        .collect()
}

/// 🌱️ The top level: every group that is in no group, then every object that is in no group, both in document order.
fn top_rows(view: LowpolyView<'_>) -> Vec<OutlineRow<'_>> {
    let free = |id: &str| view.snapshot.group_of(id).is_none();
    view.snapshot.groups.iter().filter(|group| free(&group.id)).map(OutlineRow::Group).chain(view.snapshot.objects.iter().filter(|object| free(&object.id)).map(OutlineRow::Object)).collect()
}

/// 📁️ One group row: activating it selects its members, so view and tree always show one selection.
fn object_group_row<'a>(view: LowpolyView<'a>, group: &'a LowpolyGroup, above: &[&'a str], doc: &LowpolyDocument, active_id: &str, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let row_id = document_object_row_id(&group.id);
    let members = view.snapshot.objects_under(&group.id);
    let item = ui::tree_item(ui_label(&group.name)?)
        .try_id(&row_id)
        .map_err(|_| admission("lowpoly group row id admission failed"))?
        .icon(ui_key("folder", "lowpoly group row icon admission failed")?)
        .description(UiText::try_from_string(members.len().to_string()).map_err(|_| admission("lowpoly group count admission failed"))?);
    let menu = [
        ("mouse-pointer", labels.select_group.as_str(), "selectGroup"),
        ("x", labels.ungroup.as_str(), "ungroupObjects"),
        ("arrow-up", labels.move_up.as_str(), "moveObjectOrder"),
    ];
    let item = with_row_actions(item, "id", &group.id, &row_flags(view, &members), &menu, labels)?;
    let item = draggable(item, &group.id, true)?;
    let (action, args) = lowpoly_action("selectGroup", Some(ui_value_map([("groupId", ui_value_text(&group.id)?)])?))?;
    let item = item.try_on_with(ui::Trigger::Activate, action, args.ok_or_else(|| admission("lowpoly group select admission failed"))?).map_err(|_| admission("lowpoly group select admission failed"))?;
    let item = renamable(item, "renameGroup", ui_value_map([("groupId", ui_value_text(&group.id)?), ("value", ui_value_text(&group.name)?)])?)?;
    let mut inside = above.to_vec();
    inside.push(group.id.as_str());
    let rows = outline_rows(view, &group.members, &inside);
    tree_window_item(windows, item, &row_id, true, &rows, |row| outline_row(view, row, &inside, doc, active_id, labels, windows))
}

fn outline_row<'a>(view: LowpolyView<'a>, row: &OutlineRow<'a>, above: &[&'a str], doc: &LowpolyDocument, active_id: &str, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    match row {
        OutlineRow::Group(group) => object_group_row(view, group, above, doc, active_id, labels, windows),
        OutlineRow::Object(object) => object_row(view, object, doc, active_id, labels, windows),
    }
}
//#endregion 🔖️Rows

//#region 🔖️Render
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `.interaction_domain` binds this tree
/// to the "mesh" domain — the framework OVERWRITES every row's `presence.selected`/`.hovered` from the
/// live `InteractionState` right after render, so this app never calls `.selected()?`/`.highlighted()?`
/// again (dead code the wrapper would silently discard anyway).
pub fn render(view: LowpolyView<'_>, doc: &LowpolyDocument, labels: &LowpolyLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let active_id = resolve_active_object_id(view.snapshot, view.config);
    let rows = top_rows(view);
    PanelTreeBuilder::new("lowpoly-play-document")?
        .window_section(windows, "lowpoly-play-document.meshes", Some(ui_label(labels.meshes.as_str())?), true, &rows, |row| outline_row(view, row, &[], doc, &active_id, labels, windows))?
        .interaction_domain(lowpoly_controller_id(), MESH_INTERACTION_DOMAIN)?
        .drop_action(lowpoly_action("moveObjectOrder", None)?.0)
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
