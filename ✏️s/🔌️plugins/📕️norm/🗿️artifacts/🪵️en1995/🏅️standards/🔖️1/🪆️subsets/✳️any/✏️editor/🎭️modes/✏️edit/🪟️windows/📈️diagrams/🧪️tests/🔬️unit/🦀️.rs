use crate::modes::edit::windows::diagrams::*;
use crate::unit_tests::context;
use semio_plugin::TreeWindows;
use semio_s_artifact_norm_en1995_model::En1995Snapshot;
use semio_s_artifact_norm_en1995_scene::diagrams;
use semio_ui_locale::Locale;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_DIAGRAMS);
    assert_eq!(definition().id, WINDOW_DIAGRAMS);
}

/// 🎯️ Without a selection the window shows the diagrams of the entity of the governing check.
#[semio_framework_async_macros::async_test]
async fn renders_the_diagrams_of_the_governing_entity_without_a_selection() {
    let mut app = context::app_with_registry().await;
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_en1995_inferences::evaluate(&document);
    let governing = semio_s_plugin_norm_compliance::governing_check(&report.checks).expect("a governing check").subject.entity_id.clone();
    let expected = diagrams(&document, &report, Some(&governing));
    assert!(!expected.is_empty(), "{governing} has diagrams");
    context::render_settled_checks(&mut app).await;
    let rendered = context::render(&mut app, BODY_DIAGRAMS).await;
    for diagram in expected {
        assert!(rendered.contains(&diagram.title.en), "{governing}: missing '{}' in {rendered}", diagram.title.en);
    }
    context::close(&mut app);
}

/// 📉️ A focused member shows its buckling factor diagram.
#[test]
fn renders_the_buckling_factor_diagram_of_a_focused_member() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1995Snapshot::compliant_building_beam();
    let report = semio_s_artifact_norm_en1995_inferences::evaluate(&document);
    let node = render(&document, &report, Some("beam-B1"), &TreeWindows::unhosted(), Locale::En).expect("the diagrams render");
    let rendered = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window");
    assert!(rendered.contains("Column buckling factor"), "{rendered}");
}
