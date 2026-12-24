//! 🪜️ A staged command is ONE edit through the mounted app, and ONE undo restores the document.

extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{act, app_with_registry, committed_edits, dispatch, select, LowpolyApp};
use semio_plugin::PluginApp;
use semio_s_artifact_lowpoly_lowpoly_commands::{media, mesh_edit, object, paint, uv};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;
use semio_s_artifact_lowpoly_lowpoly_commands::operation::{kernel_runs, preview};
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{LowpolyOperation, OperationKind};

fn document(app: &LowpolyApp) -> Vec<(String, String, Vec<Vec<u8>>)> {
    app.snapshot().expect("projection").objects.iter().map(|object| (object.id.clone(), format!("{:?}", object.mesh), object.paint_layers.iter().map(|layer| layer.materialized_pixels(object.texture_side()).expect("canonical paint layer")).collect())).collect()
}

async fn one_edit_one_undo(app: &mut LowpolyApp, command: LowpolyCommand) {
    let verb = command.command_id().to_string();
    let before = document(app);
    let edits = committed_edits(app).await;
    dispatch(app, command).await;
    assert_ne!(document(app), before, "{verb} changed nothing");
    assert_eq!(committed_edits(app).await, edits + 1, "{verb} is one edit");
    act(app, "undo", serde_json::json!({})).await;
    assert_eq!(document(app), before, "one undo restores the document after {verb}");
}

#[semio_framework_async_macros::async_test]
async fn each_long_command_is_one_edit_and_one_undo() {
    let mut app = app_with_registry().await;
    one_edit_one_undo(&mut app, LowpolyCommand::Subdivide(mesh_edit::subdivide::Subdivide {})).await;
    one_edit_one_undo(&mut app, LowpolyCommand::Decimate(mesh_edit::decimate::Decimate { decimate_ratio: Some(0.5) })).await;
    one_edit_one_undo(&mut app, LowpolyCommand::UnwrapActive(uv::unwrap_active::UnwrapActive {})).await;
    one_edit_one_undo(&mut app, LowpolyCommand::PaintFill(paint::paint_fill::PaintFill { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None })).await;
    let obj = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
    one_edit_one_undo(&mut app, LowpolyCommand::ImportMeshFile(media::import_mesh_file::ImportMeshFile { name: "quad.obj".into(), payload: obj.into(), mode: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn joining_objects_is_one_edit_and_one_undo() {
    let mut app = app_with_registry().await;
    dispatch(&mut app, LowpolyCommand::DuplicateObject(object::duplicate_object::DuplicateObject { object_id: None })).await;
    let ids: Vec<String> = document(&app).into_iter().map(|(id, _, _)| format!("lowpoly-document.{id}")).collect();
    select(&mut app, &[("object", &ids[0]), ("object", &ids[1])]).await;
    one_edit_one_undo(&mut app, LowpolyCommand::JoinObjects(object::join_objects::JoinObjects {})).await;
}

/// 👁️ The preview, its redraws and the confirmation of one modal value run the kernel once; a new value runs it once more.
#[semio_framework_async_macros::async_test]
async fn a_modal_value_runs_the_kernel_once() {
    let app = app_with_registry().await;
    let snapshot = app.snapshot().expect("projection");
    let operation = LowpolyOperation::new(OperationKind::Extrude, snapshot.objects[0].id.clone(), vec![0]);
    let before = kernel_runs();
    preview(&snapshot, &operation, &operation.ids).expect("preview");
    preview(&snapshot, &operation, &operation.ids).expect("redraw");
    assert_eq!(kernel_runs(), before + 1);
    preview(&snapshot, &operation.clone().with_value(0.5), &operation.ids).expect("new value");
    assert_eq!(kernel_runs(), before + 2);
}
