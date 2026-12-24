use super::*;

#[semio_framework_async_macros::async_test]
async fn create_cad_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_cad_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, CAD_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<CadViewer as ArtifactViewer>::DIALECT, CAD_DIALECT);
}

#[test]
fn the_property_panel_names_what_is_selected_in_both_languages() {
    let document = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let pane = semio_s_artifact_cad_cad_play::CadComposedPanes::compose(&document, &semio_plugin::ChildContentView::EMPTY);
    let objects = &pane.pane(shape::PANE).objects;
    let selected = vec![objects.first().expect("an object").id.clone()];
    for (locale, word) in [(semio_plugin::Locale::En, "Position"), (semio_plugin::Locale::De, "Position")] {
        assert!(inspection::rows(objects, &[], locale).iter().any(|(id, _)| id == "empty"));
        let rows = inspection::rows(objects, &selected, locale);
        assert!(rows.iter().any(|(id, line)| id == "0.position" && line.starts_with(word)), "{rows:?}");
    }
    assert!(!create_cad_viewer().panel_tabs.is_empty(), "the viewer offers its properties panel");
}


#[test]
fn the_viewer_shows_every_pane_the_editor_shows() {
    let definition = create_cad_viewer();
    let kinds: Vec<&str> = definition.window_kinds.iter().map(|kind| kind.id.as_str()).collect();
    for id in [shape::WINDOW_KIND_ID, building::WINDOW_KIND_ID, energy::WINDOW_KIND_ID, structure_classic::WINDOW_KIND_ID] {
        assert!(kinds.contains(&id), "{id}: {kinds:?}");
    }
}
