extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_commands::object::*;
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::mesh_edit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::resolve_active_object_id;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolySnapshot};
use semio_framework_3d::mesh::{EdgeId, FaceId, VertexId};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use serde::{Deserialize, Serialize};
use crate::context::{act, app, dispatch, dispatch_refused, select, select_face};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;

fn paint_json(object: &LowpolyObject) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&object.paint_layers))).unwrap()
}

fn faces(object: &LowpolyObject) -> usize {
    object.mesh_state.clone().expect("managed mesh state").into_mesh().expect("valid managed mesh").face_count()
}

/// 🗑️ Delete at face granularity removes exactly the picked face and undo brings it back.
#[semio_framework_async_macros::async_test]
async fn delete_selection_removes_the_picked_face_and_undo_restores_it() {
    let mut a = app().await;
    let before = a.snapshot().expect("projection").objects[0].clone();
    select_face(&mut a, &before.id, 0).await;
    dispatch(&mut a, LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})).await;
    let after = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!(faces(&after), faces(&before) - 1, "one face gone");
    assert_ne!(after.mesh, before.mesh);
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(a.snapshot().expect("projection").objects[0].mesh, before.mesh, "undo restores the face");
}

/// 🗑️ Delete at object granularity removes the selected object, the last one too; an empty scene refuses further deletes.
#[semio_framework_async_macros::async_test]
async fn delete_selection_removes_selected_objects_down_to_an_empty_scene() {
    let mut a = app().await;
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let snapshot = a.snapshot().expect("projection");
    assert_eq!(snapshot.objects.len(), 2);
    let added = snapshot.objects[1].id.clone();
    select(&mut a, &[("object", &semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&added))]).await;
    dispatch(&mut a, LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})).await;
    let snapshot = a.snapshot().expect("projection");
    assert_eq!(snapshot.objects.len(), 1, "the selected object is gone");
    assert_ne!(snapshot.objects[0].id, added);
    dispatch(&mut a, LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})).await;
    assert!(a.snapshot().expect("projection").objects.is_empty(), "the last object can be deleted");
    let refusal = dispatch_refused(&mut a, LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})).await;
    assert!(refusal.contains("lowpoly.object.none-active"), "an empty scene refuses loudly: {refusal}");
}

/// 🔢️ Numeric entry changes the object transform, apply bakes it into the vertices and undo restores both exactly.
#[semio_framework_async_macros::async_test]
async fn set_and_apply_object_transform() {
    let mut a = app().await;
    let before = a.snapshot().expect("projection").objects[0].clone();
    dispatch(&mut a, LowpolyCommand::SetObjectTransform(set_object_transform::SetObjectTransform { object_id: Some(before.id.clone()), field: "position".into(), axis: "x".into(), value: 2.0 })).await;
    let moved = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!((moved.transform.position[0], &moved.mesh), (2.0, &before.mesh), "the transform moved, not the vertices");
    dispatch(&mut a, LowpolyCommand::ApplyTransform(apply_transform::ApplyTransform {})).await;
    let applied = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!(applied.transform.position, [0.0; 3]);
    assert_ne!(applied.mesh, before.mesh, "the vertices carry the offset");
    act(&mut a, "undo", serde_json::json!({})).await;
    let restored = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!((restored.transform, restored.mesh), (moved.transform, moved.mesh), "one undo restores the applied transform");
}

/// 🧩️ Join merges two selected objects into the first and keeps every face.
#[semio_framework_async_macros::async_test]
async fn join_merges_the_selected_objects() {
    let mut a = crate::context::app_with_registry().await;
    let first = a.snapshot().expect("projection").objects[0].clone();
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let second = a.snapshot().expect("projection").objects[1].clone();
    let row = semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id;
    select(&mut a, &[("object", &row(&first.id)), ("object", &row(&second.id))]).await;
    dispatch(&mut a, LowpolyCommand::JoinObjects(join_objects::JoinObjects {})).await;
    let joined = a.snapshot().expect("projection");
    assert_eq!(joined.objects.len(), 1);
    assert_eq!(faces(&joined.objects[0]), faces(&first) + faces(&second));
}

/// 🔒️ A locked object refuses edits until it is unlocked.
#[semio_framework_async_macros::async_test]
async fn a_locked_object_refuses_edits() {
    let mut a = app().await;
    let id = a.snapshot().expect("projection").objects[0].id.clone();
    dispatch(&mut a, LowpolyCommand::ToggleObjectLocked(toggle_object_locked::ToggleObjectLocked { object_id: Some(id.clone()) })).await;
    let refusal = dispatch_refused(&mut a, LowpolyCommand::ApplyTransform(apply_transform::ApplyTransform {})).await;
    assert!(refusal.contains("lowpoly.object.locked"), "{refusal}");
}

/// 🧬️ Duplicate copies the active object with its geometry beside it and makes the copy active.
#[semio_framework_async_macros::async_test]
async fn duplicate_object_copies_geometry_beside_the_source() {
    let mut a = app().await;
    let contract: serde_json::Value = serde_json::from_str(include_str!("../🧬️managed-duplicate/🔣️.json")).unwrap();
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let source = a.snapshot().expect("projection").objects[1].clone();
    assert_eq!(source.mesh_content, contract["precondition"]["literalMeshContent"].as_str().unwrap());
    assert!(source.mesh_state.is_some());
    dispatch(&mut a, LowpolyCommand::DuplicateObject(duplicate_object::DuplicateObject { object_id: Some(source.id.clone()) })).await;
    let snapshot = a.snapshot().expect("projection");
    assert_eq!(snapshot.objects.len(), contract["expected"]["objectCount"].as_u64().unwrap() as usize);
    let copy = &snapshot.objects[2];
    assert_ne!(copy.id, source.id);
    assert_eq!(copy.name, format!("{} copy", source.name));
    assert_eq!(faces(copy), faces(&source));
    assert_eq!(copy.mesh_content, source.mesh_content);
    assert_eq!(copy.mesh_state, source.mesh_state);
    assert!(copy.mesh_content.is_empty(), "managed geometry is independent of literal source");
    for axis in 0..3 {
        assert_eq!(copy.transform.position[axis], source.transform.position[axis] + contract["expected"]["positionOffset"][axis].as_f64().unwrap() as f32);
    }
    assert_eq!(paint_json(copy), paint_json(&source));
    assert_eq!(copy.mesh, Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&copy.id, copy.mesh_state.as_ref().unwrap())), "the copy's handle is its own");
    let copied = copy.clone();
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(a.snapshot().unwrap().objects.len(), contract["expected"]["undoObjectCount"].as_u64().unwrap() as usize);
    act(&mut a, "redo", serde_json::json!({})).await;
    let restored = a.snapshot().unwrap();
    assert_eq!(restored.objects.len(), contract["expected"]["redoObjectCount"].as_u64().unwrap() as usize);
    assert_eq!(restored.objects[2], copied);
}

fn row(id: &str) -> String {
    semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(id)
}

fn named_id(snapshot: &LowpolySnapshot, name: &str) -> String {
    snapshot.objects.iter().map(|object| (&object.id, &object.name)).chain(snapshot.groups.iter().map(|group| (&group.id, &group.name))).find(|(_, held)| *held == name).map(|(id, _)| id.clone()).unwrap_or_else(|| panic!("nothing is named {name}"))
}

fn outline_node(snapshot: &LowpolySnapshot, id: &str) -> serde_json::Value {
    match snapshot.group(id) {
        Some(group) => serde_json::json!({ &group.name: group.members.iter().filter(|member| snapshot.group(member).is_some() || snapshot.objects.iter().any(|object| &object.id == *member)).map(|member| outline_node(snapshot, member)).collect::<Vec<_>>() }),
        None => serde_json::Value::String(snapshot.objects.iter().find(|object| object.id == id).expect("outline object").name.clone()),
    }
}

fn outline(snapshot: &LowpolySnapshot) -> serde_json::Value {
    let free = |id: &str| snapshot.group_of(id).is_none();
    let top = snapshot.groups.iter().map(|group| &group.id).chain(snapshot.objects.iter().map(|object| &object.id)).filter(|id| free(id));
    serde_json::Value::Array(top.map(|id| outline_node(snapshot, id)).collect())
}

/// 🌳️ Group, drag, ungroup, delete and duplicate give the outline the Three.js scene graph oracle gives (`../🗂️outline/🟨️.mjs`).
#[semio_framework_async_macros::async_test]
async fn outline_edits_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🗂️outline/🔣️.json")).unwrap();
    let names: Vec<&str> = fixture["objects"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
    let mut a = crate::context::app_with_registry().await;
    for _ in 1..names.len() {
        dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    }
    let ids: Vec<String> = a.snapshot().expect("projection").objects.iter().map(|object| object.id.clone()).collect();
    for (id, name) in ids.iter().zip(&names) {
        crate::context::command(&mut a, "patchObject", serde_json::json!({ "objectId": id, "field": "name", "value": name })).await;
    }
    for (index, step) in fixture["steps"].as_array().unwrap().iter().enumerate() {
        let snapshot = a.snapshot().expect("projection");
        let text = |key: &str| step[key].as_str().unwrap_or_default().to_string();
        let picked: Vec<String> = step["select"].as_array().map(|rows| rows.iter().map(|name| row(&named_id(&snapshot, name.as_str().unwrap()))).collect()).unwrap_or_default();
        if !picked.is_empty() {
            select(&mut a, &picked.iter().map(|id| ("object", id.as_str())).collect::<Vec<_>>()).await;
        }
        match step["do"].as_str().unwrap() {
            "group" => {
                dispatch(&mut a, LowpolyCommand::GroupObjects(group_objects::GroupObjects { name: None })).await;
            }
            "move" => {
                crate::context::command(&mut a, "moveObjectOrder", serde_json::json!({ "objectId": named_id(&snapshot, &text("item")), "targetRowId": row(&named_id(&snapshot, &text("target"))), "dropPosition": text("position") })).await;
            }
            "ungroup" => {
                dispatch(&mut a, LowpolyCommand::UngroupObjects(ungroup_objects::UngroupObjects { group_id: Some(named_id(&snapshot, &text("group"))) })).await;
            }
            "delete" => {
                dispatch(&mut a, LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {})).await;
            }
            "duplicate" => {
                dispatch(&mut a, LowpolyCommand::DuplicateObject(duplicate_object::DuplicateObject { object_id: Some(named_id(&snapshot, &text("item"))) })).await;
            }
            other => panic!("unknown step {other}"),
        }
        assert_eq!(outline(&a.snapshot().expect("projection")), step["outline"], "step {index}");
    }
}

/// ↩️ One undo takes a new group away and one redo brings it back, the objects untouched.
#[semio_framework_async_macros::async_test]
async fn a_group_is_one_undoable_edit() {
    let mut a = crate::context::app_with_registry().await;
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let before = a.snapshot().expect("projection");
    let rows: Vec<String> = before.objects.iter().map(|object| row(&object.id)).collect();
    select(&mut a, &rows.iter().map(|id| ("object", id.as_str())).collect::<Vec<_>>()).await;
    dispatch(&mut a, LowpolyCommand::GroupObjects(group_objects::GroupObjects { name: None })).await;
    let grouped = a.snapshot().expect("projection");
    assert_eq!(grouped.groups.len(), 1);
    act(&mut a, "undo", serde_json::json!({})).await;
    let undone = a.snapshot().expect("projection");
    assert_eq!((&undone.groups, &undone.objects), (&before.groups, &before.objects));
    act(&mut a, "redo", serde_json::json!({})).await;
    assert_eq!(a.snapshot().expect("projection").groups, grouped.groups);
}

/// 🔒️ Hide, isolate and show all change only the local view; a locked object refuses transforms, renames and deletion.
#[semio_framework_async_macros::async_test]
async fn hide_and_lock_are_local_and_enforced() {
    let mut a = app().await;
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let before = a.snapshot().expect("projection");
    let (first, second) = (before.objects[0].id.clone(), before.objects[1].id.clone());
    select(&mut a, &[("object", &row(&second))]).await;
    dispatch(&mut a, LowpolyCommand::IsolateSelection(isolate_selection::IsolateSelection {})).await;
    dispatch(&mut a, LowpolyCommand::ShowAllObjects(show_all_objects::ShowAllObjects {})).await;
    dispatch(&mut a, LowpolyCommand::ToggleObjectLocked(toggle_object_locked::ToggleObjectLocked { object_id: Some(first.clone()) })).await;
    assert_eq!(a.snapshot().expect("projection").objects, before.objects, "view flags never edit the document");
    select(&mut a, &[("object", &row(&first))]).await;
    for command in [
        LowpolyCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        LowpolyCommand::TranslateSelection(semio_s_artifact_lowpoly_lowpoly_commands::transform::translate_selection::TranslateSelection { dx: 1.0, dy: 0.0, dz: 0.0, mode: None, ids: None }),
    ] {
        let refusal = dispatch_refused(&mut a, command).await;
        assert!(refusal.contains("lowpoly.object.locked"), "{refusal}");
    }
    assert_eq!(a.snapshot().expect("projection").objects, before.objects);
}

fn clipboard_context(ids: &[String]) -> LowpolyScratch {
    let mut scratch = LowpolyScratch::default();
    scratch.set_selected_object_ids(ids.to_vec());
    scratch
}

fn pasted(document: &LowpolySnapshot, fragment: &semio_framework::kernel::ClipboardFragment) -> LowpolySnapshot {
    let emit = clipboard::paste(document, "", fragment, &Default::default()).expect("fragment pastes");
    assert!(emit.config_mutations.is_empty() && emit.window_config_mutations.is_empty() && emit.draft_mutations.is_empty(), "the framework paste job publishes artifact, child and interaction lanes only");
    assert_eq!(emit.effects.len(), 1, "a paste selects what arrived, which makes it the active object");
    emit.artifact_mutations.iter().fold(document.clone(), |held, leaf| protocol::apply_mutation(&held, leaf).expect("paste leaf applies").0)
}

/// 📋️ A copied group arrives in another document with its meshes, transforms, paint layers and nesting under fresh ids.
#[semio_framework_async_macros::async_test]
async fn copy_and_paste_carry_objects_and_groups_across_documents() {
    let mut a = crate::context::app_with_registry().await;
    dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
    let ids: Vec<String> = a.snapshot().expect("projection").objects.iter().map(|object| object.id.clone()).collect();
    select(&mut a, &[("object", &row(&ids[0])), ("object", &row(&ids[1]))]).await;
    dispatch(&mut a, LowpolyCommand::GroupObjects(group_objects::GroupObjects { name: Some("Pair".into()) })).await;
    let source = a.snapshot().expect("projection");
    let config = LowpolyConfig::default();
    let fragment = clipboard::copy(&source, &config, &clipboard_context(&ids), "test").expect("copy");
    let target = pasted(&LowpolySnapshot::default(), &fragment);
    assert_eq!(target.objects.len(), 2);
    for (held, copy) in source.objects.iter().zip(&target.objects) {
        assert_eq!((&held.name, &held.transform, &held.mesh_state, &held.paint_layers), (&copy.name, &copy.transform, &copy.mesh_state, &copy.paint_layers));
    }
    assert_eq!(target.groups.len(), 1);
    assert_eq!(target.groups[0].name, "Pair");
    assert_eq!(target.groups[0].members, target.objects.iter().map(|object| object.id.clone()).collect::<Vec<_>>());
    let twice = pasted(&source, &fragment);
    assert_eq!((twice.objects.len(), twice.groups.len()), (4, 2), "pasting into the same document adds independent objects");
    let distinct: std::collections::BTreeSet<&String> = twice.objects.iter().map(|object| &object.id).collect();
    assert_eq!(distinct.len(), 4);
}

/// 📋️ A face selection pastes as a new object of exactly those faces, and a locked object cannot be cut.
#[semio_framework_async_macros::async_test]
async fn copied_faces_paste_as_a_new_object() {
    let mut a = app().await;
    let source = a.snapshot().expect("projection");
    let config = LowpolyConfig::default();
    let mut scratch = clipboard_context(&[]);
    scratch.set_selection_object_id(Some(source.objects[0].id.clone()));
    scratch.set_current_selection(semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection { mode: "face".into(), ids: vec![0, 1], ..Default::default() });
    let fragment = clipboard::copy(&source, &config, &scratch, "test").expect("copy faces");
    let target = pasted(&source, &fragment);
    assert_eq!(faces(target.objects.last().unwrap()), 2);
    assert_eq!(faces(&target.objects[0]), faces(&source.objects[0]), "copy leaves the source whole");
    dispatch(&mut a, LowpolyCommand::ToggleObjectLocked(toggle_object_locked::ToggleObjectLocked { object_id: Some(source.objects[0].id.clone()) })).await;
    let locked = LowpolyConfig { utility_params_json: serde_json::json!({ "lockedObjects": [source.objects[0].id] }).to_string(), ..LowpolyConfig::default() };
    assert!(matches!(clipboard::cut_copy(&source, &locked, &scratch, "test"), Err(semio_framework::kernel::ClipboardError::Refused(_))));
}
