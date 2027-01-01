//! 🔗️ The linked example survives a real member edit and archive reload.

use super::*;
use semio_plugin::{EditorApp, PluginApp, VcsArtifactApp};
use semio_plugin::artifact_app_laws::{admit_document_archive_load, close_registered_fixture_app, dispatch_original_fixture_command, fixture_identity, load_published_documents, meta, new_app_with_registry_and_members, settle_document_archive_load, settle_registered_typed_operation, OriginalFixtureScope};
use semio_s_artifact_stdio_semio_mesh_member::SemioMeshMember;
use semio_s_artifact_stdio_semio_mesh::schema::{mutations::{move_vertex::MoveVertex, SemioMeshMutation}, snapshot::SemioMeshSnapshot};
use semio_os_kernel::os_store::store_schema::ArtifactCommand;

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
type App = VcsArtifactApp<EditorApp<Nest3dEditor>, SemioMeshMember>;

fn manifest() -> semio_plugin::App {
    semio_plugin::App { definition: create_nest3d_editor(), examples: Vec::new() }
}

async fn new_app() -> (App, OriginalFixtureScope) {
    let scope = OriginalFixtureScope::admit();
    let mut app = new_app_with_registry_and_members::<EditorApp<Nest3dEditor>, SemioMeshMember>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), POLICY, &mut fixture_identity()).await;
    app.bind_instance_id(meta("local").instance_id).await;
    (app, scope)
}

#[semio_framework_async_macros::async_test]
async fn linked_example_member_edit_survives_archive_reload() {
    let mut source = new_app().await;
    let command = Nest3dEditorCommand::SetActiveExample { example_id: examples::linked_mesh::ID.into() };
    let mut effects = dispatch_original_fixture_command(&mut source.0, &command, &meta("local"), POLICY, &mut fixture_identity(), source.1.cx()).await.expect("dispatch example").requested_effects;
    effects.extend(settle_registered_typed_operation(&mut source.0, meta("local").instance_id, POLICY, &mut fixture_identity(), source.1.cx()).await.expect("publish example").effects);
    assert_eq!(load_published_documents(&mut source.0, &effects, &mut fixture_identity(), source.1.cx()).await.expect("load example"), 1);
    assert_eq!(source.0.snapshot().unwrap(), examples::linked_mesh::linked_mesh_example());
    let key = (examples::linked_mesh::SLOT.to_owned(), examples::linked_mesh::CHILD_ID.to_owned());
    let before_revision = source.0.child_composition.child_content_root.revision(&key.0, &key.1).unwrap();
    let before = (*source.0.child_composition.child_content_root.typed_read::<SemioMeshSnapshot>(&key.0, &key.1).expect("composed mesh")).clone();
    let mut point = before.meshes[0].primitives[0].positions[1].clone();
    point.x += 2.0;
    let SemioMeshMember::Mesh(member) = &mut source.0.child_composition.children.get_mut(&key).expect("typed member owner").member;
    let edit = SemioMeshMutation::MoveVertex(MoveVertex { mesh_id: "tetra".into(), primitive_id: "surface".into(), vertex_index: 1, new_point: point.clone() });
    member.dispatch(ArtifactCommand::Apply { mutations: vec![edit], transaction: None }, &mut fixture_identity()).await.expect("edit owned member");
    let generation = source.0.child_composition.admit_child_content_publication().expect("admit child revision");
    source.0.child_composition.publish_child_content_member(generation, &key.0, &key.1).await.expect("publish child revision");
    let edited_revision = source.0.child_composition.child_content_root.revision(&key.0, &key.1).unwrap();
    assert_ne!(before_revision, edited_revision);
    let edited = (*source.0.child_composition.child_content_root.typed_read::<SemioMeshSnapshot>(&key.0, &key.1).expect("edited mesh")).clone();
    assert_eq!(edited.meshes[0].primitives[0].positions[1], point);
    assert_ne!(before, edited);
    let archive = PluginApp::document_archive(&source.0).await.expect("save archive");
    assert!(archive.members.iter().any(|member| member.owner.slot == key.0 && member.owner.child_id == key.1));
    let mut reopened = new_app().await;
    admit_document_archive_load(&mut reopened.0, 1, archive, reopened.1.cx()).expect("admit archive");
    settle_document_archive_load(&mut reopened.0, 1, &mut fixture_identity(), reopened.1.cx()).await.expect("reopen archive");
    assert_eq!(reopened.0.snapshot().unwrap(), examples::linked_mesh::linked_mesh_example());
    assert_eq!(reopened.0.child_composition.child_content_root.revision(&key.0, &key.1).unwrap(), edited_revision);
    assert_eq!(*reopened.0.child_composition.child_content_root.typed_read::<SemioMeshSnapshot>(&key.0, &key.1).expect("reopened mesh"), edited);
    close_registered_fixture_app(&mut source.0, POLICY, source.1.cx()).expect("close source");
    close_registered_fixture_app(&mut reopened.0, POLICY, reopened.1.cx()).expect("close reopened");
}
