//! 🧪️ Replays the captured edited CAD archive through the native viewer.
use semio_os_kernel::{DocumentArchiveArtifactRef, DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry};
use semio_plugin::{PluginApp, ViewerApp};
use semio_plugin::artifact_app_laws::{admit_document_archive_load, close_registered_fixture_app, fixture_identity, settle_document_archive_load, OriginalFixtureScope};
use serde_json::Value;

fn text(value: &Value, key: &str) -> String { value[key].as_str().expect(key).to_owned() }
fn bytes(value: &Value, key: &str) -> Vec<u8> { value[key].as_array().expect(key).iter().map(|n| u8::try_from(n.as_u64().expect("byte")).expect("byte range")).collect() }
fn reference(value: &Value) -> DocumentArchiveArtifactRef {
    DocumentArchiveArtifactRef { artifact_id: text(value, "artifact_id"), artifact_kind: text(value, "artifact_kind"), standard: text(value, "standard"), subset: text(value, "subset") }
}
fn captured(path: &str) -> DocumentArchivePack {
    let value: Value = serde_json::from_slice(&std::fs::read(path).expect("captured archive")).expect("captured JSON");
    let members = value["members"].as_array().expect("members").iter().map(|member| {
        let owner = &member["owner"];
        OwnedDocumentMemberPackEntry {
            ordinal: u32::try_from(member["ordinal"].as_u64().expect("ordinal")).expect("ordinal range"),
            reference: reference(&member["reference"]),
            owner: DocumentArchiveOwnerRef { parent: reference(&owner["parent"]), slot: text(owner, "slot"), child_id: text(owner, "child_id") },
            envelope_pack: bytes(member, "envelope_pack"),
        }
    }).collect();
    DocumentArchivePack { parent_pack: bytes(&value, "parent_pack"), parent_spr: bytes(&value, "parent_spr"), members }
}

#[semio_framework_async_macros::async_test]
async fn captured_edited_demo_restores_into_viewer() {
    let archive = captured(&std::env::var("CAD_CAPTURE_ARCHIVE").expect("CAD_CAPTURE_ARCHIVE"));
    let expected: Vec<_> = archive.members.iter().map(|m| (m.reference.clone(), m.owner.clone())).collect();
    assert_eq!(expected.len(), 4);
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut source = OriginalFixtureScope::admit();
    let mut viewer = semio_hub_cad_viewer_app::CadViewerApp::new(ViewerApp::<semio_s_artifact_cad_cad_viewer::CadViewer>::default(), semio_os_kernel::ActorId("viewer".into()), policy, &mut fixture_identity()).await.expect("viewer genesis");
    viewer.bind_instance_id(2).await;
    admit_document_archive_load(&mut viewer, 73, archive, source.cx()).expect("admit captured archive");
    settle_document_archive_load(&mut viewer, 73, &mut fixture_identity(), source.cx()).await.expect("restore captured edited Demo");
    let restored = PluginApp::document_archive(&viewer).await.expect("restored archive");
    let actual: Vec<_> = restored.members.iter().map(|m| (m.reference.clone(), m.owner.clone())).collect();
    assert_eq!(actual, expected);
    close_registered_fixture_app(&mut viewer, policy, source.cx()).expect("close viewer");
}
