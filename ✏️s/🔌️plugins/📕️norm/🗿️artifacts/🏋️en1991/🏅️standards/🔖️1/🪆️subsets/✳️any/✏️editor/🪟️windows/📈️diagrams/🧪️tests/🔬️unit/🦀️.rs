use crate::windows::diagrams::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_DIAGRAMS);
    assert_eq!(definition().id, WINDOW_DIAGRAMS);
}

#[test]
fn renders_the_wind_diagram_of_a_selected_wind_face() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = semio_s_artifact_norm_en1991_model::En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let report = semio_s_artifact_norm_en1991_inferences::evaluate(&document);
    for (locale, title) in [(semio_ui_locale::Locale::En, "Peak velocity pressure"), (semio_ui_locale::Locale::De, "Böengeschwindigkeitsdruck")] {
        let node = render(&document, &report, Some(&document.wind_faces[0].id), &semio_plugin::TreeWindows::unhosted(), locale).expect("diagrams");
        let rendered = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
        assert!(rendered.contains(title), "the diagrams body must show the q_p diagram: {rendered}");
    }
}
