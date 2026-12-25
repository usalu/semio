extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::*;
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_view::{build_doc, primitive_kind};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use serde::{Deserialize, Serialize};
use crate::context::{app, dispatch};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;

#[semio_framework_async_macros::async_test]
async fn add_primitive_emits_objects_add_operation() {
    let mut a = app().await;
    dispatch(&mut a, LowpolyCommand::AddPrimitive(AddPrimitive { kind: Some("box".into()) })).await;
    let projection = a.snapshot().expect("projection");
    assert_eq!(projection.objects.len(), 2);
    assert!(projection.objects.iter().any(|object| object.name == "box"));
}

#[semio_framework_async_macros::async_test]
async fn add_primitive_supports_every_known_kind() {
    let mut a = app().await;
    for kind in ["plane", "cylinder", "cone", "ico_sphere"] {
        dispatch(&mut a, LowpolyCommand::AddPrimitive(AddPrimitive { kind: Some(kind.into()) })).await;
    }
    assert_eq!(a.snapshot().expect("projection").objects.len(), 5);
}

#[semio_framework_async_macros::async_test]
async fn objects_of_one_kind_get_distinct_names() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("primitive flow");
    let mut a = app().await;
    for kind in case["named"]["added"].as_array().expect("added") {
        dispatch(&mut a, LowpolyCommand::AddPrimitive(AddPrimitive { kind: kind.as_str().map(str::to_string) })).await;
    }
    let names: Vec<String> = a.snapshot().expect("projection").objects.iter().skip(1).map(|object| object.name.clone()).collect();
    assert_eq!(serde_json::json!(names), case["named"]["names"]);
}

/// 🐛 ticket 26/08/29/LOWPOLY-END-TO-END-COMMANDS-IO-AND-MUTATIONS: `handle` above reaches
/// `session::build_doc` (a read) AND `ctx.set_mesh_workspace_map` (a write) of the session-local
/// `mesh_workspace` cache, exactly like the mesh-edit commands `lowpoly_retained_reduce`'s
/// `threaded!` macro rehydrates from the live persisted `LowpolyTransient`. A blank
/// `LowpolyScratch::default()` only ever covers the fresh single default object, so
/// `LowpolyDocument::reload_meshes` rejects it as stale for every object a prior mesh edit already
/// touched, `build_doc` returns `None`, and `handle` silently no-ops. This dispatches a real mesh
/// edit (extrude) first, THEN `addPrimitive`, and asserts both the new object actually lands AND
/// the extruded mesh is not reverted/lost in the process.
#[semio_framework_async_macros::async_test]
async fn add_primitive_after_mesh_edit_adds_object_and_preserves_the_edit() {
    let mut a = crate::context::app_with_registry().await;
    let object_id = a.snapshot().expect("projection").objects[0].id.clone();
    crate::context::select_face(&mut a, &object_id, 0).await;
    dispatch(&mut a, LowpolyCommand::Extrude(semio_s_artifact_lowpoly_lowpoly_commands::mesh_edit::extrude::Extrude { extrude_distance: None })).await;
    let extruded_mesh = a.snapshot().expect("projection").objects[0].mesh.clone();
    assert!(extruded_mesh.is_some(), "extrude must have produced a mesh handle to guard");
    dispatch(&mut a, LowpolyCommand::AddPrimitive(AddPrimitive { kind: Some("cone".into()) })).await;
    let projection = a.snapshot().expect("projection");
    assert_eq!(projection.objects.len(), 2, "addPrimitive after a mesh edit must still add the new object, not silently no-op");
    assert!(projection.objects.iter().any(|object| object.name == "cone"), "the new primitive must actually be present");
    assert_eq!(projection.objects[0].mesh, extruded_mesh, "the pre-existing extrude edit must not be lost or reverted");
}

fn resized(object_id: &str, width: f32) -> LowpolyCommand {
    LowpolyCommand::UpdatePrimitive(update_primitive::UpdatePrimitive { object_id: Some(object_id.into()), width: Some(width), height: None, depth: None, radius: None, inner_radius: None, segments: None, rings: None })
}

#[semio_framework_async_macros::async_test]
async fn the_parameters_of_any_added_primitive_stay_editable_until_its_mesh_is_edited() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("primitive flow");
    let width = case["width"].as_f64().expect("width") as f32;
    let mut a = crate::context::app_with_registry().await;
    for kind in case["added"].as_array().expect("added") {
        dispatch(&mut a, LowpolyCommand::AddPrimitive(AddPrimitive { kind: kind.as_str().map(str::to_string) })).await;
    }
    let first = a.snapshot().expect("projection").objects[1].clone();
    let last = a.snapshot().expect("projection").objects[2].clone();
    dispatch(&mut a, resized(&first.id, width)).await;
    let projection = a.snapshot().expect("projection");
    assert_eq!(projection.objects[2].mesh, last.mesh, "only the named primitive changes");
    let mesh = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(&projection.objects[1]).expect("mesh");
    let across: Vec<f64> = (0..mesh.halfedge.vertex_count() as u32).map(|vertex| f64::from(mesh.halfedge.vertex_position(semio_framework_3d::mesh::VertexId(vertex)).expect("position").0[0])).collect();
    let extent = [across.iter().copied().fold(f64::INFINITY, f64::min), across.iter().copied().fold(f64::NEG_INFINITY, f64::max)];
    assert_eq!(serde_json::json!(extent), case["widthExtent"]);
    dispatch(&mut a, resized(&first.id, width + 1.0)).await;
    crate::context::select_face(&mut a, &first.id, 0).await;
    dispatch(&mut a, LowpolyCommand::Extrude(semio_s_artifact_lowpoly_lowpoly_commands::mesh_edit::extrude::Extrude { extrude_distance: None })).await;
    let extruded = a.snapshot().expect("projection").objects[1].mesh.clone();
    assert!(!crate::context::dispatch_refused(&mut a, resized(&first.id, width)).await.is_empty());
    assert_eq!(a.snapshot().expect("projection").objects[1].mesh, extruded, "the mesh edit is kept");
}
