//! 📋️ Copy, cut and paste of lowpoly objects through the framework clipboard. A fragment is a lowpoly document in its own text
//! form holding the copied objects (mesh, transform, paint layers) and the groups that travel whole, so it pastes into the same
//! or any other lowpoly document. A face selection copies exactly those faces as one object.

use super::{leave_groups, outermost, refuse_locked, select_objects};
use semio_framework::kernel::{ClipboardError, ClipboardFragment, PastePlacement};
use semio_framework_3d::mesh::operations::{self, MeshSelection};
use semio_plugin::{Emit, Fault, MediaClass, MediaForm, MediaType};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, new_object_id, LowpolyGroup, LowpolyObject, LowpolySnapshot, LOWPOLY_DOCUMENT_SCHEMA};
use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, print_dsl};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::{create_group::CreateGroup, create_object::CreateObject, delete_group::DeleteGroup, delete_object::DeleteObject};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_view::resolve_active_object_id;

/// 🧾️ The media type lowpoly fragments are copied as and accepted by.
pub const LOWPOLY_CLIPBOARD_MEDIA: MediaType = MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh };
/// 🧮️ The most objects one document holds.
const MAXIMUM_OBJECTS: usize = 64;

type Edit = Emit<LowpolyMutation, LowpolyConfigMutation>;

fn refused(kind: LowpolyFaultKind, detail: &str) -> ClipboardError {
    ClipboardError::Refused(kind.fault(detail))
}

/// 🎯️ What copy and cut address: the selected faces of one object, or whole objects.
enum Addressed {
    Faces { object: String, faces: MeshSelection },
    Objects(Vec<String>),
}

fn addressed(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Addressed, ClipboardError> {
    let selection = ctx.current_selection();
    let exists = |id: &str| snapshot.objects.iter().any(|object| object.id == id);
    let active = || ctx.selection_object_id().filter(|id| exists(id)).map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string);
    if matches!(selection.mode.as_str(), "vertex" | "edge" | "face") && !selection.ids.is_empty() {
        return match crate::mesh_edit::component_selection(selection) {
            faces @ MeshSelection::Faces(_) => Ok(Addressed::Faces { object: active(), faces }),
            _ => Err(refused(LowpolyFaultKind::MeshNeedFaces, "copy takes faces or whole objects")),
        };
    }
    let mut ids: Vec<String> = ctx.selected_object_ids().iter().filter(|id| exists(id)).cloned().collect();
    if ids.is_empty() && !snapshot.objects.is_empty() {
        ids.push(active());
    }
    if ids.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    Ok(Addressed::Objects(ids))
}

/// 🧩️ The object made of exactly `faces` of `source`.
fn face_object(source: &LowpolyObject, faces: &MeshSelection) -> Result<LowpolyObject, ClipboardError> {
    let mesh_fault = |fault: operations::MeshFault| refused(LowpolyFaultKind::of_mesh(fault), fault.code());
    let mesh = cached_mesh(source).map_err(|error| ClipboardError::Refused(Fault::from(error)))?;
    let rest = operations::invert_selection(&mesh.halfedge, faces).map_err(mesh_fault)?;
    let part = match &rest {
        MeshSelection::Faces(ids) if ids.is_empty() => mesh.halfedge.as_ref().clone(),
        rest => operations::delete(&mesh.halfedge, rest).map_err(mesh_fault)?.mesh,
    };
    let state = LowpolyMeshState::from_mesh(part);
    Ok(LowpolyObject { mesh: Some(managed_mesh_child_handle(&source.id, &state)), mesh_content: String::new(), mesh_state: Some(state), ..source.clone() })
}

/// 📄️ The document holding what a copy of the current selection takes along.
fn fragment_document(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<LowpolySnapshot, ClipboardError> {
    let mut fragment = LowpolySnapshot { schema: LOWPOLY_DOCUMENT_SCHEMA.into(), ..LowpolySnapshot::default() };
    match addressed(snapshot, config, ctx)? {
        Addressed::Faces { object, faces } => {
            let source = snapshot.objects.iter().find(|held| held.id == object).ok_or(ClipboardError::EmptySelection)?;
            fragment.objects.push(face_object(source, &faces)?);
        }
        Addressed::Objects(ids) => {
            fragment.objects = snapshot.objects.iter().filter(|object| ids.contains(&object.id)).cloned().collect();
            let mut pending: Vec<String> = outermost(snapshot, &ids);
            while let Some(id) = pending.pop() {
                if let Some(group) = snapshot.group(&id) {
                    pending.extend(group.members.iter().cloned());
                    fragment.groups.push(group.clone());
                }
            }
        }
    }
    Ok(fragment)
}

/// 📤️ The clipboard fragment of the current selection.
pub fn copy(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch, source_app: &str) -> Result<ClipboardFragment, ClipboardError> {
    let fragment = fragment_document(snapshot, config, ctx)?;
    let text = print_dsl(&fragment);
    if text.len() > semio_framework::kernel::CLIPBOARD_TEXT_MAX_BYTES {
        return Err(refused(LowpolyFaultKind::EditTooLarge, "the copy exceeds the clipboard"));
    }
    let label = match fragment.objects.as_slice() {
        [one] => one.name.clone(),
        many => format!("{} objects", many.len()),
    };
    Ok(ClipboardFragment { schema: LOWPOLY_DOCUMENT_SCHEMA.into(), media_type: LOWPOLY_CLIPBOARD_MEDIA, dsl_text: text, pack_bytes: None, source_app: source_app.into(), label })
}

/// ✂️ The fragment a cut takes, refused when anything it would remove is locked.
pub fn cut_copy(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch, source_app: &str) -> Result<ClipboardFragment, ClipboardError> {
    let locked = match addressed(snapshot, config, ctx)? {
        Addressed::Faces { object, .. } => vec![LowpolyMutation::DeleteObject(DeleteObject { id: object })],
        Addressed::Objects(ids) => ids.into_iter().map(|id| LowpolyMutation::DeleteObject(DeleteObject { id })).collect(),
    };
    refuse_locked(config, &locked).map_err(ClipboardError::Refused)?;
    copy(snapshot, config, ctx, source_app)
}

/// ✂️ The edit removing what a cut put on the clipboard.
pub fn cut(doc: &semio_plugin::ArtifactView<'_, LowpolySnapshot>, cfg: &semio_plugin::ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Edit, ClipboardError> {
    let snapshot = doc.snapshot;
    match addressed(snapshot, cfg.snapshot, ctx)? {
        Addressed::Faces { .. } => crate::mesh_edit::apply(doc, cfg, ctx, |mesh, chosen, _| operations::delete(mesh, chosen)).map_err(ClipboardError::Refused),
        Addressed::Objects(ids) => {
            let emptied: Vec<String> = snapshot.groups.iter().filter(|group| { let held = snapshot.objects_under(&group.id); !held.is_empty() && held.iter().all(|id| ids.contains(id)) }).map(|group| group.id.clone()).collect();
            let removed: Vec<String> = ids.iter().chain(&emptied).cloned().collect();
            let mut leaves: Vec<LowpolyMutation> = emptied.iter().map(|id| LowpolyMutation::DeleteGroup(DeleteGroup { id: id.clone() })).collect();
            leaves.extend(leave_groups(snapshot, &removed).into_iter().filter(|leaf| !matches!(leaf, LowpolyMutation::ChangeGroupMembers(change) if emptied.contains(&change.id))));
            leaves.extend(ids.into_iter().map(|id| LowpolyMutation::DeleteObject(DeleteObject { id })));
            Ok(Emit::mutations(leaves))
        }
    }
}

fn unused(wanted: &str, taken: &mut std::collections::BTreeSet<String>) -> String {
    let name = std::iter::once(wanted.to_string()).chain((2_u32..).map(|ordinal| format!("{wanted} {ordinal}"))).find(|name| !taken.contains(name)).unwrap_or_else(|| wanted.to_string());
    taken.insert(name.clone());
    name
}

/// 📥️ One edit adding the fragment's objects and groups under fresh ids, selecting what arrived. `seed` is the authoring seed of
/// the paste; a position in `placement` moves the fragment there, otherwise it lands where it was copied.
pub fn paste(snapshot: &LowpolySnapshot, seed: &str, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Edit, ClipboardError> {
    if fragment.media_type != LOWPOLY_CLIPBOARD_MEDIA || fragment.schema != LOWPOLY_DOCUMENT_SCHEMA {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    let source = parse_dsl(&fragment.dsl_text).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
    if source.objects.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    if snapshot.objects.len() + source.objects.len() > MAXIMUM_OBJECTS {
        return Err(refused(LowpolyFaultKind::MediaFull, "pasting would exceed the object limit"));
    }
    let shift = placement.point_translation(source.objects.iter().map(|object| object.transform.position.map(f64::from)), [0.0; 3]);
    let shift = placement.position.map_or([0.0; 3], |_| shift.map(|value| value as f32));
    let mut grown = snapshot.clone();
    let mut names: std::collections::BTreeSet<String> = snapshot.objects.iter().map(|object| object.name.clone()).collect();
    let mut renamed = std::collections::BTreeMap::new();
    let mut leaves = Vec::new();
    let mut arrived = Vec::new();
    for mut object in source.objects {
        let id = new_object_id(seed, &grown);
        renamed.insert(object.id.clone(), id.clone());
        object.id = id.clone();
        object.name = unused(&object.name, &mut names);
        object.transform.position = std::array::from_fn(|axis| object.transform.position[axis] + shift[axis]);
        object.mesh = object.mesh_state.as_ref().map(|state| managed_mesh_child_handle(&id, state));
        grown.objects.push(object.clone());
        leaves.push(LowpolyMutation::CreateObject(CreateObject { index: snapshot.objects.len() + arrived.len(), object }));
        arrived.push(id);
    }
    for group in &source.groups {
        let id = super::new_group_id(seed, &grown);
        renamed.insert(group.id.clone(), id.clone());
        grown.groups.push(LowpolyGroup { id, name: group.name.clone(), members: Vec::new() });
    }
    for (offset, group) in source.groups.into_iter().enumerate() {
        let Some(id) = renamed.get(&group.id).cloned() else { continue };
        let members = group.members.iter().filter_map(|member| renamed.get(member).cloned()).collect();
        leaves.push(LowpolyMutation::CreateGroup(CreateGroup { index: snapshot.groups.len() + offset, group: LowpolyGroup { id, name: group.name, members } }));
    }
    let active = arrived.first().cloned().unwrap_or_default();
    Ok(Emit { artifact_mutations: leaves, config_mutations: vec![LowpolyConfigMutation::SetActiveObject(SetActiveObjectEdit { object_id: active })], effects: vec![select_objects(&arrived)], ..Default::default() })
}
