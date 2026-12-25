use super::*;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_semio_text_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, SEMIO_TEXT_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SemioTextEditor as ArtifactEditor>::DIALECT, SEMIO_TEXT_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<SemioTextEditor, crate::viewer::SemioTextViewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio/SemioTextEditor", SemioTextEditor, || semio_plugin::App { definition: create_semio_text_editor(), examples: Vec::new() }, "../..");

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<SemioTextEditor>>(create_semio_text_editor).await;
}
