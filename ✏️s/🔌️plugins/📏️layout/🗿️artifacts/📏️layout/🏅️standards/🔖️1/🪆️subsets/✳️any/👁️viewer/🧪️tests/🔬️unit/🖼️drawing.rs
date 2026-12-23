//! 🖼️ Viewer render retains and projects an actual registered Drawing member.
use super::*;
use semio_plugin::{App, PluginApp, artifact_app_laws};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_layout_layout_host::LayoutDrawingMembers;

#[semio_framework_async_macros::async_test]
async fn viewer_renders_the_original_registered_drawing_members() {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let renders: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🖍️drawing-render/🔣️.json")).unwrap();
    let transport: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../✏️editor/⚙️engine/🎬️scene/🧵️drawing/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in renders["cases"].as_array().unwrap() {
        let mut identity = artifact_app_laws::fixture_identity();
        let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = Box::new(artifact_app_laws::new_app_with_registry_and_members::<ViewerApp<LayoutViewer>, LayoutDrawingMembers>(
            || App { definition: create_layout_viewer(), examples: Vec::new() },
            protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), policy, &mut identity,
        ).await);
        app.bind_instance_id(93).await;
        let mut document = app.snapshot().unwrap();
        document.pages[0].frames.clear();
        for layer in &mut document.pages[0].layers { layer.object_ids.clear(); }
        let mut members = Vec::new();
        for slot in case["members"].as_array().unwrap().iter().map(|slot| slot.as_str().unwrap()) {
            let mut reference = transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].clone();
            if slot == "backgroundDrawing" {
                reference["handle"]["childId"] = "drawing-document".into();
                reference["handle"]["target"]["artifactId"] = "drawing-document".into();
            }
            let member: semio_s_artifact_layout_layout_model::LayoutDrawingMember = semio_framework_pack_json::from_json_str(&reference.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            members.push((slot, member.handle.child_id.clone(), member.handle.target.dialect.clone()));
            if slot == "backgroundDrawing" { document.background_drawing = Some(member); } else { document.pages[0].background_drawing = Some(member); }
        }
        app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply {
            mutations: vec![semio_s_artifact_layout_layout_mutations::LayoutMutation::ReplaceDocument(semio_s_artifact_layout_layout_mutations_content::replace_document::ReplaceDocument { document })], transaction: None,
        }, &mut identity).await.expect("parent declares its Drawing references");
        for (slot, child_id, dialect) in members {
            let drawing: DrawingSnapshot = semio_framework_pack_json::from_json_str(&corpus["cases"][5]["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let mut envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>("drawing.document", &child_id, drawing, None, &store::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
            envelope.dialect = Some(dialect.clone());
            envelope.owner = Some(store::OwnerRef { parent: semio_framework_artifact_reference::ArtifactRef { artifact_id: app.stores.store.envelope().id.clone(), dialect: app.stores.store.envelope().dialect.clone().unwrap() }, slot: slot.into(), child_id: child_id.clone() });
            let mut child = store::ArtifactStore::new::<store::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
            store::install_funded_member_store_owners(&mut child, &semio_s_artifact_draw_drawing_editor_store_preparation::DrawingMemberStoreProducer).unwrap();
            app.register_child(slot, child_id, dialect, LayoutDrawingMembers::Drawing(Box::new(child)), &mut identity).await.unwrap_or_else(|_| panic!("register genuine Drawing child"));
        }
        let view = semio_plugin::ViewModel { window_id: Some("preview-a".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "preview-a".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let before = app.document_pack().await.unwrap();
        let projection = artifact_app_laws::render_registered_fixture_app(&mut *app, preview::BODY_KEY, &view, scope.cx()).await.expect("retained Viewer render");
        let scene: semio_plugin::Canvas2dScene = artifact_app_laws::decode_fixture_scene_with_lanes(&projection).expect("Viewer canvas scene");
        let layers: serde_json::Value = serde_json::from_str(&scene.layers_json).unwrap();
        let paths = layers.as_array().unwrap().iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("layout.drawing.path."))).collect::<Vec<_>>();
        assert_eq!(paths.len() as u64, case["paths"].as_u64().unwrap(), "{case}");
        for path in paths {
            assert_eq!(path["segments"][1]["kind"], "quad", "{case}");
            assert_eq!(path["segments"][1]["ctrl"], corpus["cases"][5]["content"]["layers"][0]["children"][0]["segments"][1]["ctrl"], "{case}");
            assert_eq!(path["fill"]["color"], corpus["cases"][5]["content"]["layers"][0]["children"][0]["attributes"]["fill"]["color"], "{case}");
        }
        let after = app.document_pack().await.unwrap();
        assert_eq!(before.pack, after.pack);
        assert_eq!(before.spr, after.spr);
        artifact_app_laws::close_registered_fixture_app(&mut *app, policy, scope.cx()).expect("paid Viewer and child close");
        scope.retire();
    }
}
