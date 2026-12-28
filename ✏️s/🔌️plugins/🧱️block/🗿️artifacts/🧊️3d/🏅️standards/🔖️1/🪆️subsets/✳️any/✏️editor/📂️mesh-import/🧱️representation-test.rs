//! 🧪️ Keeps a verified stored mesh reference through authoring and undo.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{ArtifactEditor, EditorApp, authoring_law::{author_through_document_store, StoreAuthoringPhase}};

#[semio_framework_async_macros::async_test]
async fn stored_mesh_representation_survives_authoring_and_undo() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️representation.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 24);
    caller.retain_dispatch().unwrap();
    let mut work = MeshRepresentation::default();
    let mut output = None;
    let base = <crate::Block3dPlayApp as ArtifactEditor>::reference_birth().unwrap()().unwrap();
    let mut local = base.clone();
    local.representations = law["priorIds"].as_array().unwrap().iter().map(|id| BlockRepresentation { id: id.as_str().unwrap().into(), name: "Previous".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }).collect();
    let url = law["url"].as_str().unwrap();
    for _ in 0..100 { if caller.turn(grant, |cx| work.step(&local, "Imported mesh", url, &mut output, cx)).unwrap() { break; } }
    let mutation = output.take().expect("funded stored mesh mutation");
    assert!(caller.turn(grant, |cx| work.step(&local, "Imported mesh", url, &mut output, cx)).is_err());
    assert!(work.terminal_is_empty());
    caller.retire(grant);
    let phases = author_through_document_store::<EditorApp<crate::Block3dPlayApp>>(mutation, |phase, snapshot| {
        if phase == StoreAuthoringPhase::Undone { assert_eq!(snapshot.representations, base.representations); return; }
        let row = snapshot.representations.last().unwrap();
        assert_eq!(row.id, law["representationId"].as_str().unwrap());
        assert_eq!(row.name, "Imported mesh");
        assert_eq!(row.mesh_url.as_deref(), Some(url));
    }).await;
    assert_eq!((phases.forward_rows.len(), phases.inverse_rows.len()), (1, 1));
}
