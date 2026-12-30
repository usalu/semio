use crate::*;

#[semio_framework_async_macros::async_test]
async fn create_en1996_viewer_builds_a_definition_for_this_dialect() {
    let def = create_en1996_viewer();
    assert_eq!(def.dialect, EN1996_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<En1996Viewer as ArtifactViewer>::DIALECT, EN1996_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let snapshot = En1996Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(
        <En1996Viewer as ArtifactViewer>::render("nope", &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("viewer assembly"),
    )
    .expect("json");
    assert!(json.contains("Unknown body"));
}

#[test]
fn the_viewer_is_explicitly_read_only() {
    assert!(En1996Viewer::READ_ONLY);
    assert!(viewport::CONTROLLER.ends_with("#viewer"));
}

#[test]
fn a_viewer_steps_checks_and_combinations_through_its_ephemeral_lane_without_any_edit() {
    let snapshot = En1996Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let lane = crate::lanes::NormLaneTransient::default();
    let transient = semio_plugin::TransientView { snapshot: &lane, window: None };
    for action in ["viewportStepCheck", "viewportStepGoverning", "viewportStepCombination"] {
        let command = En1996ViewCommand::ViewportAct(viewport_act::ViewportAct { action: action.to_string(), text: None, number: Some(1.0) });
        assert!(command.dispatch(&doc, &cfg).expect("dispatch").config_mutations.is_empty(), "{action} never writes the config");
        assert!(semio_s_plugin_norm_app_surface::viewer_ephemeral::<En1996Viewer>(&command, &doc, &transient).1.len() <= 1, "{action} publishes at most one transient mutation");
        assert_eq!(<En1996Viewer as ArtifactViewer>::command_id(&command), "viewportAct");
    }
}

#[test]
fn the_viewer_maps_the_stepping_shortcuts_to_its_view_action() {
    assert!(<En1996Viewer as ArtifactViewer>::command_from_action("norm.shortcut.next-check", &mut None, &mut None).is_ok());
    assert!(<En1996Viewer as ArtifactViewer>::command_from_action("norm.unknown", &mut None, &mut None).is_err());
    assert!(En1996Viewer::READ_ONLY);
}

#[test]
fn the_viewer_definition_agrees_with_its_workspace_and_the_shell_hook() {
    let workspace = crate::handcrafted::workspace(true);
    semio_s_plugin_norm_app_surface::register_workspace(true, &workspace);
    let app = create_en1996_viewer();
    assert_eq!(workspace.app_disagreement(true, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

#[test]
fn the_viewer_model_shows_the_floor_span_of_the_selected_load_case() {
    use semio_s_plugin_norm_app_surface::NormViewerSurface;
    let document = semio_s_artifact_norm_en1996_model::En1996Snapshot::full_showcase();
    let report = <crate::En1996Viewer as NormViewerSurface>::view_report(&document, &semio_s_plugin_norm_compliance::LiveRequest::painting(None));
    let wall = document.walls.iter().find(|wall| wall.load_cases.len() > 1).expect("a wall with a second load case");
    let selection = semio_s_plugin_norm_app_surface::NormSelection::resolve(&report, None, &[wall.load_cases[1].id.clone()]);
    let options = semio_s_plugin_norm_structural_scene::projection::ViewOptions::none();
    let floor = |scene: semio_s_plugin_norm_structural_scene::StructuralScene| scene.entities.into_iter().find(|entity| entity.entity.id == format!("{}:slab-top", wall.id)).expect("the floor of the wall").accessible_detail;
    let count = wall.load_cases.len();
    for (scene, number) in [(<crate::En1996Viewer as NormViewerSurface>::view_scene(&document, &report, options), 1), (<crate::En1996Viewer as NormViewerSurface>::view_picked_scene(&document, &report, options, &selection), 2)] {
        let (detail, id) = (floor(scene), &wall.load_cases[number - 1].id);
        assert!(detail.en.contains(&format!("Load case {number} of {count}: {id}")) && detail.de.contains(&format!("Lastfall {number} von {count}: {id}")), "{detail:?}");
    }
}
