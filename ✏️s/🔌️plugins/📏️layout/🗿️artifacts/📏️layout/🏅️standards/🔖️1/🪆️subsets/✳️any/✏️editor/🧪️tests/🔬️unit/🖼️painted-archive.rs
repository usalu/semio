//! 🖼️ Produces a named real nested Drawing archive for the browser Viewer acceptance.
use super::*;

#[semio_framework_async_macros::async_test]
async fn produce_painted_viewer_archive() {
    let Ok(path) = std::env::var("SEMIO_LAYOUT_PAINTED_ARCHIVE") else { return };
    use artifact_app_laws::{OriginalFixtureScope, close_registered_fixture_app, new_app_with_registry_and_members};
    use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
    use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("viewer-painted-drawing.fixture.json")).unwrap();
    let transport: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity = artifact_app_laws::fixture_identity();
    let mut scope = OriginalFixtureScope::admit();
    let mut app = new_app_with_registry_and_members::<EditorApp<LayoutPlayApp>, LayoutDrawingMembers>(
        || App { definition: create_layout_app(), examples: Vec::new() },
        protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), policy, &mut identity,
    ).await;
    let mut document = default_document();
    document.name = fixture["documentName"].as_str().unwrap().into();
    document.pages[0].frames.clear();
    document.pages[0].layers.clear();
    document.pages[0].parent_page_id = None;
    assert_eq!(document.pages[0].id, fixture["pageId"].as_str().unwrap());
    assert_eq!(document.pages[0].width, fixture["pageWidth"].as_f64().unwrap());
    assert_eq!(document.pages[0].height, fixture["pageHeight"].as_f64().unwrap());
    document.pages[0].background_drawing = Some(semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let parent = ArtifactRef { artifact_id: app.stores.store.envelope().id.clone(), dialect: ArtifactDialect::from(<EditorApp<LayoutPlayApp> as ArtifactApp>::DIALECT) };
    let files = ArtifactPackFiles { pack: document.encode_pack(), spr: text_format::empty_document_spr(&parent.artifact_id, <EditorApp<LayoutPlayApp> as ArtifactApp>::DOCUMENT_SCHEMA).await, ops: String::new() };
    let mut archive = PluginApp::document_load_archive(&app, &files).expect("stamped parent archive");
    let member = document.pages[0].background_drawing.as_ref().unwrap();
    let owner = store::OwnerRef { parent, slot: "pages".into(), child_id: member.handle.child_id.clone() };
    let drawing: DrawingSnapshot = semio_framework_pack_json::from_json_str(&fixture["drawing"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    archive.members.push(protocol::OwnedDocumentMemberPackEntry {
        ordinal: 0, reference: reference(&member.handle.target),
        owner: protocol::DocumentArchiveOwnerRef { parent: reference(&owner.parent), slot: owner.slot.clone(), child_id: owner.child_id.clone() },
        envelope_pack: text_format::genesis_member_envelope_pack(DRAWING_DOCUMENT_SCHEMA, &member.handle.target, &owner, &drawing.encode_pack()).await.unwrap(),
    });
    artifact_app_laws::admit_document_archive_load(&mut app, 205, archive, scope.cx()).expect("painted archive ingress");
    prioritize_replacement_turn(&mut app, 205, &mut scope, policy).await;
    artifact_app_laws::settle_document_archive_load(&mut app, 205, &mut identity, scope.cx()).await.expect("painted archive publication");
    assert_eq!(app.snapshot().unwrap(), document);
    let published = PluginApp::document_archive(&app).await.expect("published archive closure");
    assert_eq!(published.members.len(), 1);
    let bytes = protocol::encode_document_archive_bytes(&published).expect("canonical archive codec");
    let decoded = protocol::decode_document_archive_bytes(&bytes).await.expect("canonical archive decode");
    assert_eq!(decoded, published);
    if let Some(parent) = std::path::Path::new(&path).parent() { std::fs::create_dir_all(parent).unwrap(); }
    std::fs::write(&path, bytes).expect("write requested painted archive");
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("paid fixture close");
    scope.retire();
}
