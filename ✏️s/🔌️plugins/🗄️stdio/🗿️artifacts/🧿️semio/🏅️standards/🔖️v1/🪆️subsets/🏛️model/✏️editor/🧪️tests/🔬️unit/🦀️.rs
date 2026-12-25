use semio_plugin::ArtifactEditor;
use semio_plugin::Editor;
use crate::editor::*;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_semio_model_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, SEMIO_MODEL_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SemioModelEditor as ArtifactEditor>::DIALECT, SEMIO_MODEL_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<SemioModelEditor, crate::viewer::SemioModelViewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio/SemioModelEditor", SemioModelEditor, || semio_plugin::App { definition: create_semio_model_editor(), examples: Vec::new() }, fixtures_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|root| root.join("🧪️tests/🧫️fixtures/🏛️mutate-semio-model").is_dir()).expect("Model fixture root").to_path_buf());

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<SemioModelEditor>>(create_semio_model_editor).await;
}
