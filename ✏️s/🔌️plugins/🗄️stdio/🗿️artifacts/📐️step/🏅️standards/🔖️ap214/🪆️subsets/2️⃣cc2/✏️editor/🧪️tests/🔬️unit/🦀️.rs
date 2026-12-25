use super::*;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_step_cc2_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, STEP_CC2_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<StepCc2Editor as ArtifactEditor>::DIALECT, STEP_CC2_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<StepCc2Editor, crate::viewer::step_cc2::StepCc2Viewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio", super::StepCc2Editor, || semio_plugin::App { definition: super::create_step_cc2_editor(), examples: Vec::new() }, "../../🏅️standards/🔖️ap214/🪆️subsets/2️⃣cc2");

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<StepCc2Editor>>(create_step_cc2_editor).await;
}
