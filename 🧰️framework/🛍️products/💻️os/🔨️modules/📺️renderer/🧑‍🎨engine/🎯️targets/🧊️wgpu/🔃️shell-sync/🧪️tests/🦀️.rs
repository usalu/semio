//! 🔃️ Unit tests of shell-sync; the work package moves the tests of its sources here.

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_blob_binding_preserves_every_owner_field() {
    use super::*;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️native-blob-owner.json")).unwrap();
    let row = &fixture["owner"];
    let owner = ShellSyncOwner { plugin_id: row["plugin"].as_str().unwrap().into(), app_id: row["app"].as_str().unwrap().into(), instance_id: row["instance"].as_u64().unwrap() as u32, binding_generation: row["generation"].as_u64().unwrap(), actor_uri: row["actor"].as_str().unwrap().into(), document_key: row["document"].as_str().unwrap().into() };
    let binding = owner.native_blob_binding();
    assert_eq!((&binding.plugin_id, &binding.app_id, binding.instance_id, binding.binding_generation, &binding.actor_uri, &binding.document_key), (&owner.plugin_id, &owner.app_id, owner.instance_id, owner.binding_generation, &owner.actor_uri, &owner.document_key));
    for key in fixture["different"].as_array().unwrap() {
        let mut other = owner.clone();
        match key.as_str().unwrap() {
            "plugin" => other.plugin_id.push('x'),
            "app" => other.app_id.push('x'),
            "instance" => other.instance_id += 1,
            "generation" => other.binding_generation += 1,
            "actor" => other.actor_uri.push('x'),
            "document" => other.document_key.push('x'),
            _ => panic!("unknown owner field"),
        }
        assert_ne!(other.native_blob_binding(), binding);
    }
}
