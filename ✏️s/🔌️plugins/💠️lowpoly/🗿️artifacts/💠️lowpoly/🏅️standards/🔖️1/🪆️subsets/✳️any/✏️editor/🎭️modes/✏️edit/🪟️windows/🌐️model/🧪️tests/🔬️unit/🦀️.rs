extern crate semio_os_kernel as protocol;
#[path = "../../../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{app, render};

#[semio_framework_async_macros::async_test]
async fn renders_world_scene() {
    let mut a = app().await;
    assert!(render(&mut a, semio_s_artifact_lowpoly_lowpoly_modes::windows::model::LOWPOLY_PLAY_BODY_MAIN).await.contains("world-3d"));
}

#[semio_framework_async_macros::async_test]
async fn window_kind_actions_scope_paint_gestures_and_leave_mesh_ops_to_commands() {
    let definition = semio_s_artifact_lowpoly_lowpoly_editor::create_lowpoly_app();
    let resolve = |window_id: &str| -> Vec<String> {
        let window = definition.window_kinds.iter().find(|window| window.id == window_id).unwrap();
        semio_plugin::resolve_window_actions(&definition, window).into_iter().map(|action| action.id.clone()).collect()
    };
    let main = resolve(semio_s_artifact_lowpoly_lowpoly_modes::windows::model::LOWPOLY_PLAY_WINDOW_MAIN);
    let uv = resolve(semio_s_artifact_lowpoly_lowpoly_modes::editor::lowpoly::modes::paint::windows::uv::LOWPOLY_PLAY_WINDOW_UV);
    for mesh_operation in ["extrude", "addPrimitive", "bevel", "loopCut", "mirror", "unwrapActive", "markUvSeam", "addPaintLayer"] {
        assert!(!main.contains(&mesh_operation.to_string()) && !uv.contains(&mesh_operation.to_string()), "{mesh_operation} affects the whole artifact and is no window action");
        assert!(definition.commands.iter().any(|command| command.id == mesh_operation), "{mesh_operation} must be an app command");
    }
    for paint_operation in ["paintFill", "fillBucket"] {
        assert!(main.contains(&paint_operation.to_string()), "MAIN must expose paint operation {paint_operation}");
        assert!(uv.contains(&paint_operation.to_string()), "UV must expose paint operation {paint_operation}");
    }
}
