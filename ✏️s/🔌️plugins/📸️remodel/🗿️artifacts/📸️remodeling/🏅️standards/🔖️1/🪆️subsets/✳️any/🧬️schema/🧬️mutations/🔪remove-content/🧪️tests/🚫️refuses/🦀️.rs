//! 🧪️ `remove-content` fixture — `🚫️refuses`.
//!
//! Source of truth is the committed JSON quintet of the fixture mirror, read at test runtime (contract D1, ticket
//! `26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION`). `remove-content-missing` is this vector's scenario id in
//! `../../../../🧪️tests/📸️mutate-remodeling-1/🥒️.feature`, where the same bytes are replayed against
//! this subset's independent Python reference.
//!
//! 🏞️ content the store never held is a missing target

/// ⚖️ The vector holds the law set its declared outcome selects, its inverse restores the before-document and its committed JSON is canonical.
#[test]
fn holds_its_laws() {
    crate::vectors::assert_case("🔪remove-content", "🚫️refuses");
}


#[test]
fn shared_assembly_mesh_remains_live_until_its_definitions_are_removed() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, ByteBuffer, RemodelingComponentAssembly, RemodelingDurableArtifact};
    use semio_s_artifact_remodel_remodeling_mut_media_2::standards::v1::subsets::any::schema::mutations::remove_content::{diff, RemoveContent};
    let assembly: RemodelingComponentAssembly = semio_framework_pack_json::from_json_str(include_str!("../../../../🧩️component-assembly/🧪️tests/🔗️durable.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧱️content/🔣️.json")).unwrap();
    let source = &fixture["mesh"];
    let key = source["contentId"].as_str().unwrap();
    let chunks = source["chunks"].as_array().unwrap().iter().map(|chunk| {
        let octets: Vec<u8> = chunk["sourceOctets"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        ByteBuffer::from_u8_slice(&octets)
    }).collect();
    let mut scene = default_remodeling_scene();
    scene.durable_artifacts.cold_insert(key.into(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks });
    scene.component_assembly = Some(assembly);
    assert!(scene.validate_component_assembly().is_ok());
    let removal = RemoveContent { content_id: key.into(), from: 0 };
    assert_eq!(diff::diff(&removal, &scene).messages()[0].code.as_str(), "mutation.target-referenced");
    scene.component_assembly = None;
    assert!(diff::diff(&removal, &scene).messages().is_empty());
}
