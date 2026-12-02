

use semio_hub_space_app::SpaceCommand;
use semio_hub_space_commands_authoring::spawn_app;
use semio_hub_space_app::unit_tests::context::{app_with_registry, close_app, dispatch_settled, reserved_action, seed_draw_plugin, test_surface_id};
use semio_plugin::{INTERACTION_SELECT_ACTION_ID, InteractionTarget};
use semio_hub_space_commands_authoring::delete_selection::DeleteSelection;

/// 🕹️ End-to-end proof the `graph` domain's live selection actually drives `deleteSelection` —
/// spawns a node, selects it via the framework's real `interactionSelect` action (the only way a
/// downstream crate can populate a genuine `InteractionView`, see `context::app`'s own doc
/// comment), then confirms `deleteSelection` removes exactly that node.
#[semio_framework_async_macros::async_test]
async fn delete_selection_removes_the_live_selected_node() {
    seed_draw_plugin().await;
    let mut app = app_with_registry().await;
    dispatch_settled(&mut app, SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "draw".into(), app_id: test_surface_id("draw").await, x: 10.0, y: 10.0 })).await;
    let before = app.snapshot().expect("snapshot");
    let node_id = before.graph.nodes.first().expect("spawned node").id.clone();
    let targets = semio_framework_pack_json::to_json_string(&vec![InteractionTarget { granularity: "instance".into(), id: node_id.clone() }]);
    let args = semio_framework::DslValue::object(vec![
        ("domainId".to_string(), semio_framework::DslValue::String("graph".into())),
        ("targets".to_string(), semio_framework::DslValue::String(targets)),
        ("merge".to_string(), semio_framework::DslValue::String("replace".into())),
        ("method".to_string(), semio_framework::DslValue::String("pick".into())),
    ]);
    reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, args).await;
    dispatch_settled(&mut app, SpaceCommand::DeleteSelection(DeleteSelection {})).await;
    let after = app.snapshot().expect("snapshot");
    assert!(!after.graph.nodes.iter().any(|node| node.id == node_id), "selected node must be deleted");
    close_app(&mut app);
}
