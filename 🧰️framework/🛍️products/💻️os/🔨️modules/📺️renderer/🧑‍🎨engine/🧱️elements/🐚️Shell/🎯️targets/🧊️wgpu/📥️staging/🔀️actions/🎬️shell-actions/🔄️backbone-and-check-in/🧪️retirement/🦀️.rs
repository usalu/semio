use super::deferred_backbone_for_owner;
use semio_framework::kernel::{Effect, MessageEndpoint};
use semio_renderer_wgpu_shell_surfaces::DeferredHostEffects;
use semio_renderer_wgpu_shell_sync::ShellSyncOwner;

#[test]
fn only_the_exact_old_owner_blocks_backbone_retirement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let owner = ShellSyncOwner { plugin_id: "plugin".into(), app_id: "app".into(), instance_id: 7, binding_generation: 4, actor_uri: "actor://same".into(), document_key: "doc".into() };
    for row in fixture["cases"].as_array().unwrap() {
        let identity = row["plugin"].as_str().map(|plugin| (plugin.to_string(), row["instance"].as_u64().unwrap() as u32));
        let backbone = || Effect::SendMessage { target: MessageEndpoint::Backbone { uri: row["uri"].as_str().unwrap().into() }, payload: vec![1], origin: None };
        let kind = row["kind"].as_str().unwrap();
        let batch = DeferredHostEffects { operation: None, command_receipt: None, backbone_binding: row["binding"].as_u64(), backbone_retry: (kind == "retry").then(backbone), session: identity, action_owner: None, dialog_origin: None, controller_id: "controller".into(), effects: if kind == "tail" { vec![backbone()] } else { Vec::new() }.into_iter(), cause: None };
        assert_eq!(deferred_backbone_for_owner(&batch, &owner), row["blocks"].as_bool().unwrap(), "{}", row["id"]);
    }
}
