extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{app_with_registry, committed_edits, dispatch, dispatch_refused, select};
use semio_s_artifact_lowpoly_lowpoly_commands::operation::{cancel_operation, confirm_operation, start_operation, update_operation};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;

fn start(kind: &str) -> LowpolyCommand {
    LowpolyCommand::StartOperation(start_operation::StartOperation { kind: kind.into(), value: None, segments: None })
}

#[semio_framework_async_macros::async_test]
async fn a_modal_operation_edits_the_document_only_on_confirm_and_as_one_step() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("flow fixture");
    for flow in fixture["flows"].as_array().expect("flows") {
        let mut a = app_with_registry().await;
        let object_id = a.snapshot().expect("projection").objects[0].id.clone();
        let granularity = flow["granularity"].as_str().expect("granularity");
        let row = semio_s_artifact_lowpoly_lowpoly_view::document_target_row_id(&object_id, granularity, flow["id"].as_u64().expect("id") as u32);
        select(&mut a, &[(granularity, &row)]).await;
        let faces = a.snapshot().expect("projection").objects[0].mesh_state.as_ref().expect("mesh").faces.len();
        let edits = committed_edits(&mut a).await;
        let kind = flow["kind"].as_str().expect("kind");

        dispatch(&mut a, start(kind)).await;
        dispatch(&mut a, LowpolyCommand::UpdateOperation(update_operation::UpdateOperation { value: Some(flow["value"].as_f64().expect("value") as f32), segments: None, steps: None, origin: None, offset: None })).await;
        dispatch(&mut a, LowpolyCommand::CancelOperation(cancel_operation::CancelOperation {})).await;
        assert_eq!(committed_edits(&mut a).await, edits, "{kind}: a cancelled operation leaves no trace");

        dispatch(&mut a, start(kind)).await;
        dispatch(&mut a, LowpolyCommand::ConfirmOperation(confirm_operation::ConfirmOperation {})).await;
        assert_eq!(committed_edits(&mut a).await, edits + 1, "{kind}: confirm is one undo step");
        let after = a.snapshot().expect("projection").objects[0].mesh_state.as_ref().expect("mesh").faces.len();
        assert_eq!(after, faces + flow["addedFaces"].as_u64().expect("added faces") as usize, "{kind}");
    }
}

#[semio_framework_async_macros::async_test]
async fn starting_without_the_needed_selection_and_confirming_nothing_are_refused() {
    let mut a = app_with_registry().await;
    assert!(!dispatch_refused(&mut a, start("extrude")).await.is_empty());
    assert!(!dispatch_refused(&mut a, LowpolyCommand::ConfirmOperation(confirm_operation::ConfirmOperation {})).await.is_empty());
}

/// 🧮️ One spelling per physical chord, written independently of the framework's canonicaliser.
fn chord(keys: &str, command: &str) -> String {
    let mut parts: Vec<&str> = keys.split('+').map(|part| if part == "mod" { command } else { part }).collect();
    let key = parts.pop().unwrap_or_default();
    parts.sort_unstable();
    parts.push(key);
    parts.join("+")
}

#[test]
fn no_two_lowpoly_shortcuts_claim_the_same_chord() {
    let bindings = semio_s_artifact_lowpoly_lowpoly_editor::create_lowpoly_app().keybindings;
    for command in ["ctrl", "meta"] {
        let mut taken = std::collections::HashMap::from([("escape".to_string(), "clearSelection".to_string()), (chord("mod+a", command), "selectAll".to_string())]);
        for binding in &bindings {
            for keys in binding.keys.split(',') {
                let claim = format!("{} {:?}", binding.action.action, binding.action.args);
                assert_eq!(taken.insert(chord(&keys.trim().to_lowercase(), command), claim.clone()), None, "{keys}: {claim} collides");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_mirror_plane_passes_through_the_chosen_origin_at_the_typed_offset() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/mirror.json")).expect("mirror rows");
    for row in fixture["rows"].as_array().expect("rows") {
        let mut a = app_with_registry().await;
        dispatch(&mut a, LowpolyCommand::AddPrimitive(semio_s_artifact_lowpoly_lowpoly_commands::add_primitive::AddPrimitive { kind: Some("box".into()) })).await;
        dispatch(&mut a, LowpolyCommand::TranslateSelection(semio_s_artifact_lowpoly_lowpoly_commands::transform::translate_selection::TranslateSelection { dx: fixture["move"].as_f64().expect("move") as f32, dy: 0.0, dz: 0.0, mode: None, ids: None })).await;
        dispatch(&mut a, start("mirror")).await;
        dispatch(&mut a, LowpolyCommand::UpdateOperation(update_operation::UpdateOperation { value: None, segments: None, steps: None, origin: row["origin"].as_str().map(str::to_string), offset: row["offset"].as_f64().map(|offset| offset as f32) })).await;
        dispatch(&mut a, LowpolyCommand::ConfirmOperation(confirm_operation::ConfirmOperation {})).await;
        let projection = a.snapshot().expect("projection");
        let mesh = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(&projection.objects[1]).expect("mesh");
        let across: Vec<f64> = (0..mesh.halfedge.vertex_count() as u32).map(|vertex| f64::from(mesh.halfedge.vertex_position(semio_framework_3d::mesh::VertexId(vertex)).expect("position").0[0])).collect();
        let extent = [across.iter().copied().fold(f64::INFINITY, f64::min), across.iter().copied().fold(f64::NEG_INFINITY, f64::max)];
        assert_eq!(serde_json::json!(extent), row["extent"], "{row}");
    }
}

#[test]
fn select_loop_and_ring_have_their_own_keys() {
    let bindings = semio_s_artifact_lowpoly_lowpoly_editor::create_lowpoly_app().keybindings;
    for (keys, action) in [("shift+l", "selectLoop"), ("alt+l", "selectRing")] {
        assert_eq!(bindings.iter().filter(|binding| binding.keys == keys).map(|binding| binding.action.action.as_str()).collect::<Vec<_>>(), [action]);
    }
}
