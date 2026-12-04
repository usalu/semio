use semio_plugin::artifact_app_laws::{assert_editor_and_viewer_share_dialect, assert_viewer_never_mutates};

#[semio_framework_async_macros::async_test]
async fn cad_viewer_never_mutates() {
    assert_viewer_never_mutates::<semio_s_artifact_cad_cad_viewer::CadViewer>(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
}

#[semio_framework_async_macros::async_test]
async fn cad_editor_and_viewer_share_dialect() {
    assert_editor_and_viewer_share_dialect::<semio_s_artifact_cad_cad_editor::CadPlayApp, semio_s_artifact_cad_cad_viewer::CadViewer>().await;
}

/// 🪆️ An edited composed editor archive opens through the real viewer with the same child ownership and bytes.
#[semio_framework_async_macros::async_test]
async fn cad_viewer_restores_the_edited_editor_archive() {
    use semio_plugin::{PluginApp, ViewerApp};
    use semio_plugin::artifact_app_laws::{admit_document_archive_load, close_registered_fixture_app, dispatch_original_fixture_command, fixture_identity, settle_document_archive_load, settle_store_constructor, OriginalFixtureScope};
    use semio_s_artifact_cad_cad_editor_fixture_dispatch::{close, command_from_action, meta, new_app, settle};
    use semio_s_artifact_cad_cad_viewer::CadViewer;

    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut editor = new_app().await;
    let before = PluginApp::document_archive(&editor.0).await.expect("initial composed archive");
    let command = command_from_action("addObject", None);
    dispatch_original_fixture_command(&mut editor.0, &command, &meta("local"), policy, &mut fixture_identity(), editor.1.cx()).await.expect("add a default Shape object");
    settle(&mut editor).await;
    let archive = PluginApp::document_archive(&editor.0).await.expect("edited composed archive");
    assert!(!archive.members.is_empty(), "the CAD archive owns its pane models");
    assert!(archive.members.iter().any(|member| before.members.iter().find(|prior| prior.reference == member.reference).is_some_and(|prior| prior.envelope_pack != member.envelope_pack)), "Add Object changes an archived child");
    let expected = archive.members.clone();

    let mut source = OriginalFixtureScope::admit();
    let mut viewer = semio_hub_cad_viewer_app::CadViewerApp::new(ViewerApp::<CadViewer>::default(), semio_os_kernel::ActorId("viewer".into()), policy, &mut fixture_identity()).await.expect("viewer genesis");
    viewer.bind_instance_id(2).await;
    assert!(viewer.store_constructor_is_pending(), "the direct fixture starts with the real mounted constructor");
    let constructor_receipts = settle_store_constructor(&mut viewer, policy);
    assert!(!constructor_receipts.is_empty(), "the viewer constructor must produce paid owner receipts");
    assert!(!viewer.store_constructor_is_pending(), "the viewer is ready for archive admission");
    admit_document_archive_load(&mut viewer, 73, archive, source.cx()).expect("viewer admits editor archive");
    settle_document_archive_load(&mut viewer, 73, &mut fixture_identity(), source.cx()).await.expect("viewer restores editor archive");
    let restored = PluginApp::document_archive(&viewer).await.expect("restored composed archive");
    assert_eq!(restored.members.len(), expected.len());
    for member in &expected {
        let actual = restored.members.iter().find(|actual| actual.reference == member.reference).expect("viewer retains each member identity");
        assert_eq!(actual.owner, member.owner);
        assert_eq!(actual.envelope_pack, member.envelope_pack, "viewer retains the edited member bytes");
    }
    close_registered_fixture_app(&mut viewer, policy, source.cx()).expect("viewer closes under its original Source");
    close(&mut editor);
}
