#[semio_framework_async_macros::async_test]
async fn cad_imported_geometry_members_install_exact_typed_publication_authority() {
    use semio_os_kernel::{ArtifactStore, MemberStoreOwnedBatch, MemberStoreOwnedBatchRequest, SpaceMember};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use {semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation, semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement, semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot, semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation, semio_s_artifact_stdio_semio_brep::schema::mutations::create_vertex::CreateVertex};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let text = include_str!("🧫️fixtures/⬅️before.obj");
    let imported = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::obj::v3_0::any::deserialize_objects(text).unwrap().remove(0);
    macro_rules! member {
        ($snapshot:ty, $mutation:ty, $operation:expr, $index:expr) => {{
            let expected = &corpus["members"][$index];
            let operation: $mutation = $operation;
            let semantic = protocol::SemanticMutation::semantics(&operation);
            assert_eq!((semantic.entity,semantic.kind),(expected["entity"].as_str().unwrap(),expected["kind"].as_str().unwrap()));
            let original = vec![operation];
            let pointer = original.as_ptr();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
            let (mutations,_) = MemberStoreOwnedBatch::try_new(original,grant).unwrap_or_else(|_| panic!("exact original imported mutation owner"));
            let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope("stdio.semio","neutral-member",<$snapshot>::default(),None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
            let mut store = ArtifactStore::<$snapshot,$mutation>::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId("fixture-member".into())).await.unwrap();
            store::install_funded_member_store_owners(&mut store, &semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::<$snapshot,$mutation>::new()).expect("funded member catalog");
            let (generation,revision) = store.one_item_publication_identity();
            let mut request = MemberStoreOwnedBatchRequest { operation: semio_framework_job::OperationId(9131),expected_generation:generation,expected_revision:revision,actor:"fixture-member".into(),group_id:Some("neutral-imported-group".into()),transaction:None,mutations };
            let admission = store.owned_publication_birth_bytes(&request);
            assert_eq!(request.mutations.mutations::<$mutation>().unwrap().as_ptr(),pointer);
            for _ in 0..100000 {
                if request.mutations.terminal_is_empty() { break; }
                let demand = request.mutations.next_demands(grant.maximum_copy_bytes).unwrap();
                let step_grant = RetainedCloneGrant { maximum_copy_bytes:demand.copy_bytes.max(grant.maximum_copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,..grant };
                let step = run_original_effect(step_grant,|effect| request.mutations.close_granted(effect)).expect("funded fixture effect").unwrap();
                assert!(step.progress().fits(step_grant));
            }
            assert!(request.mutations.terminal_is_empty());
            for _ in 0..100000 {
                if store.close_owned_terminal_is_empty() { break; }
                let demand = store.close_owned_demands(grant.maximum_copy_bytes).unwrap();
                assert!(demand.release_bytes <= 1048576);
                store.close_owned_step_cold(RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(grant.maximum_copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1) }).unwrap();
            }
            assert!(store.close_owned_terminal_is_empty());
            assert!(admission.is_ok(), "actual installed {} member requires its exact typed preparation authority: {admission:?}",expected["subset"]);
        }};
    }
    member!(SemioModelSnapshot,SemioModelMutation,SemioModelMutation::InsertElement(InsertElement { element:imported.element, at: None }),0);
    member!(SemioBrepSnapshot,SemioBrepMutation,SemioBrepMutation::CreateVertex(CreateVertex { id:imported.geometry.vertices[0].id.clone(), point:imported.geometry.vertices[0].point, tol:imported.geometry.vertices[0].tol, at:None }),1);
}

include!("🌱️birth/🦀️.rs");
