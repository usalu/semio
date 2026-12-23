//! 🗑️ Lowpoly play app commands — whole-object and component removal, and object duplication.
//! `deleteSelection` (Delete/Backspace) removes what the mesh domain currently selects: whole objects at
//! object granularity (`DeleteObject` per object), else the selected faces / the faces along the selected
//! edges / the faces around the selected vertices of the active object (a mesh rebuild, the faces variant
//! every polygon modeller ships). `duplicateObject` (⌘D) copies the active object beside itself. Groups, hide, lock, isolate,
//! drag order and the clipboard live here too; [`refuse_locked`] is the one guard that keeps every edit off locked objects.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::mesh_edit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, parse_mesh_target_id, resolve_active_object_id, utility_params_value, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
pub use semio_s_artifact_lowpoly_lowpoly_view::{flagged_objects, HIDDEN_OBJECTS_PARAM, LOCKED_OBJECTS_PARAM};
use semio_s_artifact_lowpoly_lowpoly_config::SetUtilityParamsEdit;
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, LowpolyGroup, LowpolyPaintLayer, LowpolySelection, LowpolyTransform};
use semio_framework_3d::mesh::operations::{self, MeshSelection, Placement, TransformParams};
use semio_framework_3d::mesh::HalfedgeMesh;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolySnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use semio_s_artifact_lowpoly_lowpoly_mut_objects::{change_group_members::ChangeGroupMembers, create_group::CreateGroup, delete_group::DeleteGroup, rename_group::RenameGroup as RenameGroupLeaf, reorder_objects::ReorderObjects};
#[cfg(test)]
use serde::{Deserialize, Serialize};

#[path = "📋️clipboard/🦀️.rs"]
pub mod clipboard;

//#region 🔖️Objects
type Edit = Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault>;

/// 🔒️ Refuses an edit of any locked object among `ids`.
pub fn unlocked(config: &LowpolyConfig, ids: &[String]) -> Result<(), Fault> {
    let locked = flagged_objects(config, LOCKED_OBJECTS_PARAM);
    ids.iter().find(|id| locked.contains(id)).map_or(Ok(()), |id| Err(LowpolyFaultKind::ObjectLocked.fault(id.clone())))
}

/// 🛡️ The one guard over every emitted edit: no leaf may address a locked object. Reordering the object list is not an edit
/// of an object, and a new object is nobody's locked one.
pub fn refuse_locked(config: &LowpolyConfig, mutations: &[LowpolyMutation]) -> Result<(), Fault> {
    let locked = flagged_objects(config, LOCKED_OBJECTS_PARAM);
    if locked.is_empty() {
        return Ok(());
    }
    mutations
        .iter()
        .filter(|mutation| !matches!(mutation, LowpolyMutation::ReorderObjects(_)))
        .flat_map(|mutation| protocol::SemanticMutation::<LowpolySnapshot>::target(mutation))
        .find(|target| locked.contains(target))
        .map_or(Ok(()), |id| Err(LowpolyFaultKind::ObjectLocked.fault(id)))
}

/// 🎯️ Selects whole objects in the mesh domain, the one selection the tree and the view share.
pub fn select_objects(ids: &[String]) -> Effect {
    let targets: Vec<serde_json::Value> = ids.iter().map(|id| serde_json::json!({ "granularity": MESH_GRANULARITY_OBJECT, "id": document_object_row_id(id) })).collect();
    Effect::DispatchAction {
        req: RequestId(1_305),
        action: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::Value::Array(targets).to_string(), "merge": "replace", "method": "pick" })),
        delay_ms: 0,
    }
}

/// 🎯️ The object ids an object-list command addresses: a named group's objects; the selection, when the named object is part of
/// it or nothing is named; else the named or active object.
fn targeted(id: Option<&str>, snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Vec<String>, Fault> {
    if let Some(group) = id.and_then(|id| snapshot.group(id)) {
        let ids = snapshot.objects_under(&group.id);
        return if ids.is_empty() { Err(LowpolyFaultKind::ObjectNoneActive.fault("the group holds no object")) } else { Ok(ids) };
    }
    let selected: Vec<String> = snapshot.objects.iter().filter(|object| ctx.selected_object_ids().contains(&object.id)).map(|object| object.id.clone()).collect();
    match id {
        Some(id) if !selected.iter().any(|held| held == id) => Ok(vec![find(snapshot, id)?.id.clone()]),
        _ if !selected.is_empty() => Ok(selected),
        _ => Ok(vec![named(id, snapshot, config, ctx)?.id.clone()]),
    }
}

fn members_leaf(group: &str, members: Vec<String>) -> LowpolyMutation {
    LowpolyMutation::ChangeGroupMembers(ChangeGroupMembers { id: group.to_string(), members })
}

/// 🧹️ The leaves taking `removed` objects out of the groups that list them.
pub fn leave_groups(snapshot: &LowpolySnapshot, removed: &[String]) -> Vec<LowpolyMutation> {
    snapshot.groups.iter().filter(|group| group.members.iter().any(|member| removed.contains(member))).map(|group| members_leaf(&group.id, group.members.iter().filter(|member| !removed.contains(member)).cloned().collect())).collect()
}

/// ➕️ The leaf listing the new object `added` right after `after` in `after`'s group; none when `after` is in no group.
pub fn join_group(snapshot: &LowpolySnapshot, after: &str, added: &str) -> Option<LowpolyMutation> {
    let group = snapshot.group_of(after)?;
    let mut members = group.members.clone();
    members.insert(members.iter().position(|member| member == after)? + 1, added.to_string());
    Some(members_leaf(&group.id, members))
}

fn authoring_seed<'a>(doc: &'a ArtifactView<'_, LowpolySnapshot>) -> &'a str {
    doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str())
}

/// 🪪️ An id no object and no group holds, unique per author and operation like an object id.
pub fn new_group_id(seed: &str, snapshot: &LowpolySnapshot) -> String {
    let free = |id: &str| snapshot.group(id).is_none() && !snapshot.objects.iter().any(|object| object.id == id);
    let base = if seed.is_empty() { "grp".to_string() } else { store::content_id("grp", seed.as_bytes()) };
    std::iter::once(base.clone()).filter(|_| !seed.is_empty()).chain((1_u32..).map(|ordinal| format!("{base}-{ordinal}"))).find(|id| free(id)).unwrap_or(base)
}

fn set_flag(snapshot: &LowpolySnapshot, config: &LowpolyConfig, key: &str, ids: Vec<String>) -> LowpolyConfigMutation {
    let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
    let ids: Vec<&String> = ids.iter().filter(|held| snapshot.objects.iter().any(|object| &&object.id == held)).collect();
    params.insert(key.to_string(), serde_json::json!(ids));
    LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })
}

fn find<'a>(snapshot: &'a LowpolySnapshot, id: &str) -> Result<&'a LowpolyObject, Fault> {
    snapshot.objects.iter().find(|object| object.id == id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(id.to_string()))
}

/// 🎯️ The object a command names, else the selection's, else the active one.
fn named<'a>(id: Option<&str>, snapshot: &'a LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<&'a LowpolyObject, Fault> {
    let id = id.map(str::to_string).or_else(|| ctx.selection_object_id().filter(|id| snapshot.objects.iter().any(|object| object.id == *id)).map(str::to_string)).unwrap_or_else(|| resolve_active_object_id(snapshot, config));
    find(snapshot, &id)
}

/// 🎯️ The selected objects in document order, at least `minimum` of them.
fn selection_of<'a>(snapshot: &'a LowpolySnapshot, ctx: &LowpolyScratch, minimum: usize) -> Result<Vec<&'a LowpolyObject>, Fault> {
    let objects: Vec<&LowpolyObject> = snapshot.objects.iter().filter(|object| ctx.selected_object_ids().contains(&object.id)).collect();
    if objects.len() < minimum {
        return Err(LowpolyFaultKind::ObjectSelectionNeeded.fault(format!("{minimum} objects are needed, {} are selected", objects.len())));
    }
    Ok(objects)
}

fn placement(transform: &LowpolyTransform) -> Placement {
    Placement { position: transform.position, rotation: transform.rotation, scale: transform.scale }
}

fn refused(fault: operations::MeshFault) -> Fault {
    LowpolyFaultKind::of_mesh(fault).fault(fault.code())
}

/// 💾️ Installs a new mesh on one object as the mesh leaf of a step.
fn install(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &mut LowpolyScratch, object_id: &str, mesh: HalfedgeMesh) -> Edit {
    ctx.set_selection_object_id(Some(object_id.to_string()));
    ctx.set_current_selection(LowpolySelection::default());
    mesh_edit(snapshot, config, ctx, move |session| {
        *session.active_mesh_mut().map_err(|error| error.to_string())? = mesh;
        Ok(())
    })
}

/// 🧭️ The leaves turning `object`'s transform into `target`.
fn transform_leaves(object: &LowpolyObject, target: &LowpolyTransform) -> Vec<LowpolyMutation> {
    let id = object.id.clone();
    let mut leaves = Vec::new();
    if object.transform.position != target.position {
        leaves.push(LowpolyMutation::MoveObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::move_object::MoveObject { id: id.clone(), new_position: target.position }));
    }
    if object.transform.rotation != target.rotation {
        leaves.push(LowpolyMutation::RotateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::rotate_object::RotateObject { id: id.clone(), new_rotation: target.rotation }));
    }
    if object.transform.scale != target.scale {
        leaves.push(LowpolyMutation::ScaleObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::scale_object::ScaleObject { id, new_scale: target.scale }));
    }
    leaves
}

fn changed(leaves: Vec<LowpolyMutation>) -> Edit {
    if leaves.is_empty() {
        return Err(LowpolyFaultKind::NothingChanged.fault("the objects already are as asked"));
    }
    Ok(Emit::mutations(leaves))
}

fn axis_index(axis: Option<&str>) -> usize {
    match axis {
        Some("y") => 1,
        Some("z") => 2,
        _ => 0,
    }
}

//#endregion 🔖️Objects

//#region 🔖️Flags
macro_rules! toggle_flag {
    ($module:ident, $name:ident, $keyword:literal, $key:expr, $drops_selection:literal) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {
                pub object_id: Option<String>,
            }

            /// 🔁️ Sets the flag on every addressed object unless all carry it already; then clears it.
            pub fn handle(payload: &$name, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
                let targets = targeted(payload.object_id.as_deref(), doc.snapshot, cfg.snapshot, ctx)?;
                let mut ids = flagged_objects(cfg.snapshot, $key);
                let clears = targets.iter().all(|id| ids.contains(id));
                ids.retain(|held| !targets.contains(held));
                if !clears {
                    ids.extend(targets.iter().cloned());
                }
                let mut emit = Emit::config(vec![set_flag(doc.snapshot, cfg.snapshot, $key, ids)]);
                if $drops_selection && !clears && targets.iter().any(|id| ctx.selected_object_ids().contains(id)) {
                    emit.effects.push(select_objects(&ctx.selected_object_ids().iter().filter(|id| !targets.contains(id)).cloned().collect::<Vec<_>>()));
                }
                Ok(emit)
            }
        }
    };
}
toggle_flag!(toggle_object_hidden, ToggleObjectHidden, "toggle-object-hidden", HIDDEN_OBJECTS_PARAM, true);
toggle_flag!(toggle_object_locked, ToggleObjectLocked, "toggle-object-locked", LOCKED_OBJECTS_PARAM, false);

pub mod isolate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "isolate-selection")]
    pub struct IsolateSelection {}

    /// 🔦️ Hides every object that is not selected.
    pub fn handle(_payload: &IsolateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let kept = targeted(None, doc.snapshot, cfg.snapshot, ctx)?;
        let hidden = doc.snapshot.objects.iter().filter(|object| !kept.contains(&object.id)).map(|object| object.id.clone()).collect();
        Ok(Emit::config(vec![set_flag(doc.snapshot, cfg.snapshot, HIDDEN_OBJECTS_PARAM, hidden)]))
    }
}

pub mod show_all_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "show-all-objects")]
    pub struct ShowAllObjects {}

    /// 👁️ Unhides every object.
    pub fn handle(_payload: &ShowAllObjects, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Edit {
        if flagged_objects(cfg.snapshot, HIDDEN_OBJECTS_PARAM).is_empty() {
            return Err(LowpolyFaultKind::NothingChanged.fault("no object is hidden"));
        }
        Ok(Emit::config(vec![set_flag(doc.snapshot, cfg.snapshot, HIDDEN_OBJECTS_PARAM, Vec::new())]))
    }
}
//#endregion 🔖️Flags

//#region 🔖️Groups
/// 🧺️ The outermost groups whose every object is in `ids`, and the objects of `ids` no such group holds.
fn outermost(snapshot: &LowpolySnapshot, ids: &[String]) -> Vec<String> {
    let whole = |id: &str| {
        let objects = snapshot.objects_under(id);
        !objects.is_empty() && objects.iter().all(|object| ids.contains(object))
    };
    let mut items: Vec<String> = Vec::new();
    for id in ids {
        let mut item = id.as_str();
        while let Some(group) = snapshot.group_of(item).filter(|group| whole(&group.id)) {
            item = group.id.as_str();
        }
        if !items.iter().any(|held| held == item) {
            items.push(item.to_string());
        }
    }
    items
}

pub mod group_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "group-objects")]
    pub struct GroupObjects {
        pub name: Option<String>,
    }

    /// 🗂️ Puts the selected objects and groups into a new group, inside their common group when they share one.
    pub fn handle(payload: &GroupObjects, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let snapshot = doc.snapshot;
        let ids = targeted(None, snapshot, cfg.snapshot, ctx)?;
        let items = outermost(snapshot, &ids);
        let id = new_group_id(authoring_seed(doc), snapshot);
        let name = payload.name.clone().filter(|name| !name.trim().is_empty()).unwrap_or_else(|| format!("Group {}", snapshot.groups.len() + 1));
        let parent = snapshot.group_of(&items[0]).filter(|parent| items.iter().all(|item| parent.members.contains(item)));
        let mut leaves = leave_groups(snapshot, &items);
        leaves.push(LowpolyMutation::CreateGroup(CreateGroup { index: snapshot.groups.len(), group: LowpolyGroup { id: id.clone(), name, members: items.clone() } }));
        if let Some(parent) = parent {
            let at = parent.members.iter().position(|member| items.contains(member)).unwrap_or(0);
            let mut members: Vec<String> = parent.members.iter().filter(|member| !items.contains(member)).cloned().collect();
            members.insert(at.min(members.len()), id);
            leaves.push(members_leaf(&parent.id, members));
        }
        let mut emit = Emit::mutations(leaves);
        emit.effects.push(select_objects(&ids));
        Ok(emit)
    }
}

pub mod ungroup_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "ungroup-objects")]
    pub struct UngroupObjects {
        pub group_id: Option<String>,
    }

    /// 💨️ Dissolves the named group, else the outermost groups the selection covers; their members move to the parent.
    pub fn handle(payload: &UngroupObjects, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let snapshot = doc.snapshot;
        let dissolved: Vec<String> = match &payload.group_id {
            Some(id) => vec![snapshot.group(id).ok_or_else(|| LowpolyFaultKind::GroupMissing.fault(id.clone()))?.id.clone()],
            None => outermost(snapshot, ctx.selected_object_ids()).into_iter().filter(|id| snapshot.group(id).is_some()).collect(),
        };
        if dissolved.is_empty() {
            return Err(LowpolyFaultKind::GroupMissing.fault("no group is selected"));
        }
        let mut leaves: Vec<LowpolyMutation> = dissolved.iter().map(|id| LowpolyMutation::DeleteGroup(DeleteGroup { id: id.clone() })).collect();
        for parent in snapshot.groups.iter().filter(|group| !dissolved.contains(&group.id) && group.members.iter().any(|member| dissolved.contains(member))) {
            let members = parent.members.iter().flat_map(|member| match snapshot.group(member).filter(|_| dissolved.contains(member)) {
                Some(child) => child.members.clone(),
                None => vec![member.clone()],
            });
            leaves.push(members_leaf(&parent.id, members.collect()));
        }
        let mut emit = Emit::mutations(leaves);
        emit.effects.push(select_objects(&dissolved.iter().flat_map(|id| snapshot.objects_under(id)).collect::<Vec<_>>()));
        Ok(emit)
    }
}

pub mod rename_group {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rename-group")]
    pub struct RenameGroup {
        pub group_id: String,
        pub value: String,
    }

    /// 🔤️ The tree's inline rename of a group.
    pub fn handle(payload: &RenameGroup, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Edit {
        let group = doc.snapshot.group(&payload.group_id).ok_or_else(|| LowpolyFaultKind::GroupMissing.fault(payload.group_id.clone()))?;
        let name = payload.value.trim();
        if name.is_empty() || name == group.name {
            return Err(LowpolyFaultKind::NothingChanged.fault("the group name is unchanged or empty"));
        }
        Ok(Emit::mutations(vec![LowpolyMutation::RenameGroup(RenameGroupLeaf { id: group.id.clone(), new_name: name.to_string() })]))
    }
}

pub mod select_group {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "select-group")]
    pub struct SelectGroup {
        pub group_id: String,
    }

    /// 🎯️ Selects every visible object of a group, so the gumball and the transforms move the group as one.
    pub fn handle(payload: &SelectGroup, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Edit {
        let group = doc.snapshot.group(&payload.group_id).ok_or_else(|| LowpolyFaultKind::GroupMissing.fault(payload.group_id.clone()))?;
        let hidden = flagged_objects(cfg.snapshot, HIDDEN_OBJECTS_PARAM);
        let ids: Vec<String> = doc.snapshot.objects_under(&group.id).into_iter().filter(|id| !hidden.contains(id)).collect();
        let mut emit = Emit::default();
        emit.effects.push(select_objects(&ids));
        Ok(emit)
    }
}
//#endregion 🔖️Groups

//#region 🔖️MoveObjectOrder
pub mod move_object_order {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-object-order")]
    pub struct MoveObjectOrder {
        pub object_id: Option<String>,
        pub offset: Option<f32>,
        pub to_index: Option<u32>,
        pub target_row_id: Option<String>,
        pub drop_position: Option<String>,
    }

    fn shifted_index(from: usize, len: usize, payload: &MoveObjectOrder) -> usize {
        payload.to_index.map_or_else(|| (from as f32 + payload.offset.unwrap_or(-1.0)).max(0.0) as usize, |index| index as usize).min(len.saturating_sub(1))
    }

    /// 🫳️ A tree drop of the object or group `dragged` before, after or inside the row `target`.
    fn dropped(snapshot: &LowpolySnapshot, dragged: &str, target: &str, position: &str) -> Result<Vec<LowpolyMutation>, Fault> {
        let inside = position == "inside" && snapshot.group(target).is_some();
        let parent = if inside { snapshot.group(target) } else { snapshot.group_of(target) };
        let cycle = std::iter::successors(parent, |group| snapshot.group_of(&group.id)).take(snapshot.groups.len()).any(|group| group.id == dragged);
        if dragged == target || cycle {
            return Err(LowpolyFaultKind::NothingChanged.fault("a row cannot be dropped onto itself or into its own group"));
        }
        let after = usize::from(position != "before");
        let from = snapshot.group_of(dragged);
        let mut leaves = Vec::new();
        if let Some(from) = from.filter(|from| parent.is_none_or(|parent| parent.id != from.id)) {
            leaves.push(members_leaf(&from.id, from.members.iter().filter(|member| *member != dragged).cloned().collect()));
        }
        if let Some(parent) = parent {
            let mut members: Vec<String> = parent.members.iter().filter(|member| *member != dragged).cloned().collect();
            let at = if inside { members.len() } else { members.iter().position(|member| member == target).map_or(members.len(), |at| at + after) };
            members.insert(at, dragged.to_string());
            if members != parent.members {
                leaves.push(members_leaf(&parent.id, members));
            }
        } else if let Some(group) = snapshot.group(dragged) {
            let rest: Vec<&LowpolyGroup> = snapshot.groups.iter().filter(|held| held.id != dragged).collect();
            if let Some(at) = rest.iter().position(|held| held.id == target).map(|at| at + after) {
                if snapshot.groups.iter().position(|held| held.id == dragged) != Some(at) {
                    leaves.push(LowpolyMutation::DeleteGroup(DeleteGroup { id: dragged.to_string() }));
                    leaves.push(LowpolyMutation::CreateGroup(CreateGroup { index: at, group: group.clone() }));
                }
            }
        } else {
            let from = snapshot.objects.iter().position(|object| object.id == dragged).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(dragged.to_string()))?;
            let rest: Vec<&LowpolyObject> = snapshot.objects.iter().filter(|object| object.id != dragged).collect();
            if let Some(to) = rest.iter().position(|object| object.id == target).map(|at| at + after).filter(|to| *to != from) {
                leaves.push(LowpolyMutation::ReorderObjects(ReorderObjects { id: dragged.to_string(), to_index: to }));
            }
        }
        Ok(leaves)
    }

    /// 🔀️ Drag and drop in the object tree, or moving by `offset` places within the group or the list.
    pub fn handle(payload: &MoveObjectOrder, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let snapshot = doc.snapshot;
        if let Some(row) = &payload.target_row_id {
            let dragged = payload.object_id.as_deref().ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("a drop names the dragged row"))?;
            let target = parse_mesh_target_id(row).filter(|(_, component)| component.is_none()).map(|(id, _)| id).ok_or_else(|| LowpolyFaultKind::NothingChanged.fault("rows move among objects and groups only"))?;
            return changed(dropped(snapshot, dragged, &target, payload.drop_position.as_deref().unwrap_or("after"))?);
        }
        let id = match payload.object_id.as_deref() {
            Some(id) if snapshot.group(id).is_some() => id.to_string(),
            id => named(id, snapshot, cfg.snapshot, ctx)?.id.clone(),
        };
        if let Some(group) = snapshot.group_of(&id) {
            let from = group.members.iter().position(|member| *member == id).unwrap_or_default();
            let mut members = group.members.clone();
            let member = members.remove(from);
            members.insert(shifted_index(from, group.members.len(), payload), member);
            return changed(if members == group.members { Vec::new() } else { vec![members_leaf(&group.id, members)] });
        }
        let from = snapshot.objects.iter().position(|object| object.id == id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(id.clone()))?;
        let to = shifted_index(from, snapshot.objects.len(), payload);
        changed(if to == from { Vec::new() } else { vec![LowpolyMutation::ReorderObjects(ReorderObjects { id, to_index: to })] })
    }
}
//#endregion 🔖️MoveObjectOrder

//#region 🔖️JoinObjects
pub mod join_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "join-objects")]
    pub struct JoinObjects {}

    /// 🧩️ Joins the selected objects into the first of them, keeping every face where it stands.
    pub fn handle(_payload: &JoinObjects, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let (parts, into) = prepare(doc, cfg, ctx)?;
        let borrowed: Vec<(&HalfedgeMesh, Placement)> = parts.iter().map(|(mesh, placement)| (mesh.as_ref(), *placement)).collect();
        publish(doc, cfg, ctx, operations::join(&borrowed, &into))
    }

    /// 🌱️ The meshes to join with their placements and the placement of the object that receives them.
    pub fn prepare(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &LowpolyScratch) -> Result<(Vec<(std::sync::Arc<HalfedgeMesh>, Placement)>, Placement), Fault> {
        let objects = selection_of(doc.snapshot, ctx, 2)?;
        unlocked(cfg.snapshot, &objects.iter().map(|object| object.id.clone()).collect::<Vec<_>>())?;
        let parts = objects.iter().map(|object| Ok((cached_mesh(object)?.halfedge.clone(), placement(&object.transform)))).collect::<Result<Vec<_>, Fault>>()?;
        Ok((parts, placement(&objects[0].transform)))
    }

    /// 📤️ Installs the joined mesh on the first selected object and removes the others, as one step.
    pub fn publish(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, joined: Result<HalfedgeMesh, operations::MeshFault>) -> Edit {
        let objects = selection_of(doc.snapshot, ctx, 2)?;
        let joined = joined.map_err(refused)?;
        let mut emit = install(doc.snapshot, cfg.snapshot, ctx, &objects[0].id, joined)?;
        emit.artifact_mutations.extend(leave_groups(doc.snapshot, &objects[1..].iter().map(|object| object.id.clone()).collect::<Vec<_>>()));
        emit.artifact_mutations.extend(objects[1..].iter().map(|object| LowpolyMutation::DeleteObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::delete_object::DeleteObject { id: object.id.clone() })));
        Ok(emit)
    }
}
//#endregion 🔖️JoinObjects

//#region 🔖️SeparateSelection
pub mod separate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "separate-selection")]
    pub struct SeparateSelection {}

    /// ✂️ Moves the selected faces into a new object that stands where the source stands.
    pub fn handle(_payload: &SeparateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let source = named(None, doc.snapshot, cfg.snapshot, ctx)?;
        unlocked(cfg.snapshot, std::slice::from_ref(&source.id))?;
        let chosen = crate::mesh_edit::component_selection(ctx.current_selection());
        if chosen == MeshSelection::All {
            return Err(LowpolyFaultKind::of_mesh(operations::MeshFault::NeedFaces).fault("separate needs selected faces"));
        }
        let mesh = cached_mesh(source)?;
        let remaining = operations::delete(&mesh.halfedge, &chosen).map_err(refused)?.mesh;
        let rest = operations::invert_selection(&mesh.halfedge, &chosen).map_err(refused)?;
        let part = operations::delete(&mesh.halfedge, &rest).map_err(refused)?.mesh;
        if part.face_count() == 0 || remaining.face_count() == 0 {
            return Err(LowpolyFaultKind::NothingChanged.fault("separating needs part of the mesh"));
        }
        let id = semio_s_artifact_lowpoly_lowpoly_model::snapshot::new_object_id(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), doc.snapshot);
        let state = LowpolyMeshState::from_mesh(part);
        let index = doc.snapshot.objects.iter().position(|object| object.id == source.id).map_or(doc.snapshot.objects.len(), |at| at + 1);
        let object = LowpolyObject {
            texture_size: None,
            id: id.clone(),
            name: format!("{} part", source.name),
            transform: source.transform.clone(),
            smooth_shading: source.smooth_shading,
            mesh: Some(managed_mesh_child_handle(&id, &state)),
            paint_layers: source.paint_layers.iter().cloned().map(LowpolyPaintLayer::compacted).collect(),
            mesh_content: String::new(),
            mesh_state: Some(state),
        };
        let mut emit = install(doc.snapshot, cfg.snapshot, ctx, &source.id, remaining)?;
        let joined = join_group(doc.snapshot, &source.id, &object.id);
        emit.artifact_mutations.push(LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index, object }));
        emit.artifact_mutations.extend(joined);
        Ok(emit)
    }
}
//#endregion 🔖️SeparateSelection

//#region 🔖️SetObjectOrigin
pub mod set_object_origin {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-object-origin")]
    pub struct SetObjectOrigin {
        pub to: Option<String>,
    }

    /// 📌️ Moves the origin to the centre of the bounds (`center`), their bottom (`bottom`) or the selected elements
    /// (`selection`); the geometry stays where it stands.
    pub fn handle(payload: &SetObjectOrigin, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let object = named(None, doc.snapshot, cfg.snapshot, ctx)?;
        unlocked(cfg.snapshot, std::slice::from_ref(&object.id))?;
        let mesh = cached_mesh(object)?;
        let bounds = operations::statistics(&mesh.halfedge, &Placement::default());
        let centre: [f32; 3] = std::array::from_fn(|axis| (bounds.min[axis] + bounds.max[axis]) * 0.5);
        let origin = match payload.to.as_deref() {
            Some("bottom") => [centre[0], bounds.min[1], centre[2]],
            Some("selection") => operations::selection_center(&mesh.halfedge, &crate::mesh_edit::component_selection(ctx.current_selection())).ok_or_else(|| LowpolyFaultKind::SelectionEmpty.fault("origin to selection"))?,
            _ => centre,
        };
        let params = TransformParams { translate: origin.map(|value| -value), ..TransformParams::default() };
        let moved = operations::transform_selection(&mesh.halfedge, &MeshSelection::All, &params).map_err(refused)?.mesh;
        let mut target = object.transform.clone();
        target.position = placement(&object.transform).apply(origin);
        let leaves = transform_leaves(object, &target);
        let mut emit = install(doc.snapshot, cfg.snapshot, ctx, &object.id, moved)?;
        emit.artifact_mutations.extend(leaves);
        Ok(emit)
    }
}
//#endregion 🔖️SetObjectOrigin

//#region 🔖️ApplyTransform
pub mod apply_transform {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "apply-transform")]
    pub struct ApplyTransform {}

    /// 📌️ Bakes the object transform into the vertices and resets it.
    pub fn handle(_payload: &ApplyTransform, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let object = named(None, doc.snapshot, cfg.snapshot, ctx)?;
        unlocked(cfg.snapshot, std::slice::from_ref(&object.id))?;
        if object.transform == LowpolyTransform::default() {
            return Err(LowpolyFaultKind::NothingChanged.fault("the transform is already neutral"));
        }
        let mesh = cached_mesh(object)?;
        let baked = operations::place(&mesh.halfedge, &placement(&object.transform)).map_err(refused)?;
        let leaves = transform_leaves(object, &LowpolyTransform::default());
        let mut emit = install(doc.snapshot, cfg.snapshot, ctx, &object.id, baked)?;
        emit.artifact_mutations.extend(leaves);
        Ok(emit)
    }
}
//#endregion 🔖️ApplyTransform

//#region 🔖️SetObjectTransform
pub mod set_object_transform {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-object-transform")]
    pub struct SetObjectTransform {
        pub object_id: Option<String>,
        pub field: String,
        pub axis: String,
        pub value: f32,
    }

    /// 🔢️ Numeric entry of one component: `field` is `position`, `rotation` (degrees), `scale` or `dimensions`.
    pub fn handle(payload: &SetObjectTransform, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let object = named(payload.object_id.as_deref(), doc.snapshot, cfg.snapshot, ctx)?;
        unlocked(cfg.snapshot, std::slice::from_ref(&object.id))?;
        if !payload.value.is_finite() {
            return Err(LowpolyFaultKind::NumberInvalid.fault("transform value"));
        }
        let axis = axis_index(Some(&payload.axis));
        let mut target = object.transform.clone();
        match payload.field.as_str() {
            "position" => target.position[axis] = payload.value,
            "rotation" => target.rotation[axis] = payload.value,
            "scale" if payload.value != 0.0 => target.scale[axis] = payload.value,
            "dimensions" if payload.value > 0.0 => {
                let mesh = cached_mesh(object)?;
                let local = operations::statistics(&mesh.halfedge, &Placement::default());
                let extent = local.max[axis] - local.min[axis];
                if extent <= 0.0 {
                    return Err(LowpolyFaultKind::NumberInvalid.fault("a flat axis has no dimension to set"));
                }
                target.scale[axis] = (payload.value / extent).copysign(target.scale[axis]);
            }
            _ => return Err(LowpolyFaultKind::NumberInvalid.fault(format!("{} = {}", payload.field, payload.value))),
        }
        changed(transform_leaves(object, &target))
    }
}
//#endregion 🔖️SetObjectTransform

//#region 🔖️Arrange
/// 📏️ The selected objects with their document-space bounds on one axis.
fn extents<'a>(objects: &[&'a LowpolyObject], axis: usize) -> Result<Vec<(&'a LowpolyObject, f32, f32)>, Fault> {
    objects
        .iter()
        .map(|&object| {
            let mesh = cached_mesh(object)?;
            let bounds = operations::statistics(&mesh.halfedge, &placement(&object.transform));
            Ok((object, bounds.min[axis], bounds.max[axis]))
        })
        .collect()
}

fn shifted(object: &LowpolyObject, axis: usize, delta: f32) -> Vec<LowpolyMutation> {
    let mut target = object.transform.clone();
    if delta.abs() > 1e-6 {
        target.position[axis] += delta;
    }
    transform_leaves(object, &target)
}

pub mod align_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "align-objects")]
    pub struct AlignObjects {
        pub axis: Option<String>,
        pub mode: Option<String>,
    }

    /// 📐️ Aligns the selected objects on one axis at their common `min`, `center` or `max`.
    pub fn handle(payload: &AlignObjects, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let objects = selection_of(doc.snapshot, ctx, 2)?;
        unlocked(cfg.snapshot, &objects.iter().map(|object| object.id.clone()).collect::<Vec<_>>())?;
        let axis = axis_index(payload.axis.as_deref());
        let held = extents(&objects, axis)?;
        let low = held.iter().map(|(_, low, _)| *low).fold(f32::MAX, f32::min);
        let high = held.iter().map(|(_, _, high)| *high).fold(f32::MIN, f32::max);
        changed(held
            .into_iter()
            .flat_map(|(object, min, max)| {
                let delta = match payload.mode.as_deref() {
                    Some("min") => low - min,
                    Some("max") => high - max,
                    _ => (low + high - min - max) * 0.5,
                };
                shifted(object, axis, delta)
            })
            .collect())
    }
}

pub mod distribute_objects {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "distribute-objects")]
    pub struct DistributeObjects {
        pub axis: Option<String>,
    }

    /// 📐️ Spaces the centres of the selected objects evenly between the outermost two.
    pub fn handle(payload: &DistributeObjects, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let objects = selection_of(doc.snapshot, ctx, 3)?;
        unlocked(cfg.snapshot, &objects.iter().map(|object| object.id.clone()).collect::<Vec<_>>())?;
        let axis = axis_index(payload.axis.as_deref());
        let mut held = extents(&objects, axis)?;
        held.sort_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2)));
        let (first, last) = ((held[0].1 + held[0].2) * 0.5, (held[held.len() - 1].1 + held[held.len() - 1].2) * 0.5);
        let step = (last - first) / (held.len() - 1) as f32;
        changed(held.into_iter().enumerate().flat_map(|(i, (object, min, max))| shifted(object, axis, first + step * i as f32 - (min + max) * 0.5)).collect())
    }
}
//#endregion 🔖️Arrange

//#region 🔖️DeleteSelection
pub mod delete_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "delete-selection")]
    pub struct DeleteSelection {}

    /// 🗿️ Object granularity removes every selected object still in the document (a selection may name one a previous
    /// delete removed), else the active one — never the last object — as ONE edit labelled by its `delete-object` leaves;
    /// component granularity deletes those elements in place.
    pub fn handle(_payload: &DeleteSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let (projection, config) = (doc.snapshot, cfg.snapshot);
        let selection = ctx.current_selection().clone();
        let component_level = matches!(selection.mode.as_str(), "vertex" | "edge" | "face") && !selection.ids.is_empty();
        if !component_level {
            let mut ids: Vec<String> = ctx.selected_object_ids().iter().filter(|id| projection.objects.iter().any(|object| &&object.id == id)).cloned().collect();
            if ids.is_empty() {
                ids.push(ctx.selection_object_id().filter(|id| projection.objects.iter().any(|object| object.id == *id)).map_or_else(|| resolve_active_object_id(projection, config), str::to_string));
            }
            ids.retain(|id| projection.objects.iter().any(|object| &object.id == id));
            if ids.is_empty() {
                return Err(LowpolyFaultKind::ObjectNoneActive.fault("delete: nothing selected"));
            }
            unlocked(config, &ids)?;
            let mut mutations = leave_groups(projection, &ids);
            mutations.extend(ids.into_iter().map(|id| LowpolyMutation::DeleteObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::delete_object::DeleteObject { id })));
            return Ok(Emit::mutations(mutations));
        }
        crate::mesh_edit::apply(doc, cfg, ctx, |mesh, chosen, _| semio_framework_3d::mesh::operations::delete(mesh, chosen))
    }
}
//#endregion 🔖️DeleteSelection

//#region 🔖️DuplicateObject
pub mod duplicate_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "duplicate-object")]
    pub struct DuplicateObject {
        pub object_id: Option<String>,
    }

    /// 🧬️ The copy is a fresh object id (minted from the authoring seed) with the same geometry (its own
    /// content-addressed handle) and paint, named "<name> copy", offset one unit along X so it is visible.
    pub fn handle(payload: &DuplicateObject, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let (projection, config) = (doc.snapshot, cfg.snapshot);
        let source_id = payload.object_id.clone().or_else(|| ctx.selection_object_id().map(str::to_string)).unwrap_or_else(|| resolve_active_object_id(projection, config));
        let source = projection.objects.iter().find(|object| object.id == source_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(source_id.clone()))?;
        let state = source.mesh_state.as_ref().ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(source_id.clone()))?;
        let id = semio_s_artifact_lowpoly_lowpoly_model::snapshot::new_object_id(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), projection);
        let mut transform = source.transform.clone();
        transform.position[0] += 1.0;
        let copy = LowpolyObject { texture_size: None, mesh_state:Some(state.clone()),
            id: id.clone(),
            name: format!("{} copy", source.name),
            transform,
            smooth_shading: source.smooth_shading,
            mesh: Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&id, state)),
            paint_layers: source.paint_layers.iter().cloned().map(semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer::compacted).collect(),
            mesh_content: source.mesh_content.clone(),
        };
        let index = projection.objects.iter().position(|object| object.id == source_id).map_or(projection.objects.len(), |position| position + 1);
        let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": semio_s_artifact_lowpoly_lowpoly_view::MESH_GRANULARITY_OBJECT, "id": semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&id) })]).unwrap_or_default();
        let select = semio_framework::kernel::Effect::DispatchAction {
            req: semio_plugin::RequestId(1_302),
            action: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
            args: Some(semio_framework::dsl_value!({ "domainId": semio_s_artifact_lowpoly_lowpoly_view::MESH_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" })),
            delay_ms: 0,
        };
        let mut mutations = vec![LowpolyMutation::CreateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::create_object::CreateObject { index, object: copy })];
        mutations.extend(join_group(projection, &source_id, &id));
        Ok(Emit {
            artifact_mutations: mutations,
            config_mutations: vec![LowpolyConfigMutation::SetActiveObject(SetActiveObjectEdit { object_id: id })],
            effects: vec![select],
            ..Default::default()
        })
    }
}
//#endregion 🔖️DuplicateObject

//#region 🧪️Tests
//#endregion 🧪️Tests
