use crate::*;

#[semio_framework_async_macros::async_test]
async fn create_din18599_viewer_builds_a_definition_for_this_dialect() {
    let def = create_din18599_viewer();
    assert_eq!(def.dialect, DIN18599_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Din18599Viewer as ArtifactViewer>::DIALECT, DIN18599_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let snapshot = Din18599Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(
        <Din18599Viewer as ArtifactViewer>::render("nope", &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("viewer assembly"),
    )
    .expect("json");
    assert!(json.contains("Unknown body"));
}

#[test]
fn the_viewer_is_explicitly_read_only() {
    assert!(Din18599Viewer::READ_ONLY);
    assert!(viewport::CONTROLLER.ends_with("#viewer"));
}

#[test]
fn a_viewer_steps_checks_and_combinations_through_its_ephemeral_lane_without_any_edit() {
    let snapshot = Din18599Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let lane = crate::lanes::NormLaneTransient::default();
    let transient = semio_plugin::TransientView { snapshot: &lane, window: None };
    for action in ["viewportStepCheck", "viewportStepGoverning", "viewportStepCombination"] {
        let command = Din18599ViewCommand::ViewportAct(viewport_act::ViewportAct { action: action.to_string(), text: None, number: Some(1.0) });
        assert!(command.dispatch(&doc, &cfg).expect("dispatch").config_mutations.is_empty(), "{action} never writes the config");
        assert!(semio_s_plugin_norm_app_surface::viewer_ephemeral::<Din18599Viewer>(&command, &doc, &transient).1.len() <= 1, "{action} publishes at most one transient mutation");
        assert_eq!(<Din18599Viewer as ArtifactViewer>::command_id(&command), "viewportAct");
    }
}

#[test]
fn the_viewer_maps_the_stepping_shortcuts_to_its_view_action() {
    assert!(<Din18599Viewer as ArtifactViewer>::command_from_action("norm.shortcut.next-check", &mut None, &mut None).is_ok());
    assert!(<Din18599Viewer as ArtifactViewer>::command_from_action("norm.unknown", &mut None, &mut None).is_err());
    assert!(Din18599Viewer::READ_ONLY);
}

//#region 🔖️Handcrafted
const FIXTURE: &str = include_str!("../../../✏️editor/🧪️tests/🖐️handcrafted/🔣️.json");

fn quoted(roles: &[String]) -> String {
    roles.iter().map(|role| format!("\"{role}\"")).collect::<Vec<_>>().join(", ")
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    let viewer = FIXTURE.split("\"viewer\"").nth(1).and_then(|rest| rest.split("\"signatureWindows\"").next()).expect("viewer section");
    for mode in crate::handcrafted::workspace(false).summary() {
        assert!(viewer.contains(&format!("\"id\": \"{}\"", mode.id)), "mode {}", mode.id);
        assert!(viewer.contains(&format!("\"windows\": [{}], \"signature\": [{}]", quoted(&mode.windows), quoted(&mode.signature))), "windows and signature of {}", mode.id);
    }
}

#[test]
fn the_viewer_declares_the_three_modes_nine_layouts_and_no_editing_window() {
    let definition = create_din18599_viewer();
    assert_eq!(definition.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), vec!["zones", "balance", "systems"]);
    assert_eq!(definition.default_mode_id, "zones");
    assert_eq!(crate::handcrafted::workspace(false).app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.named_layouts.len(), 9);
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for role in ["zone-tree", "monthly-balance", "system-chain", "energy-flow", "viewport", "diagrams", "checks"] {
        assert!(declared.contains(&crate::handcrafted::workspace(false).window_id(role)), "{role} is declared");
    }
    assert!(!declared.contains(&crate::handcrafted::workspace(false).window_id("properties")), "the viewer has no properties editor");
}

#[semio_framework_async_macros::async_test]
async fn the_viewer_signature_windows_read_in_both_languages_and_raise_no_edit() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = Din18599Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    for (locale, vocabulary) in [(semio_ui_locale::Locale::En, ["Usage profile", "Net heating demand Q_h,b", "Generation", "Final energy"]), (semio_ui_locale::Locale::De, ["Nutzungsprofil", "Nutzheizwärmebedarf Q_h,b", "Erzeugung", "Endenergie"])] {
        for (role, word) in ["zone-tree", "monthly-balance", "system-chain", "energy-flow"].into_iter().zip(vocabulary) {
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(<Din18599Viewer as ArtifactViewer>::render(&semio_s_plugin_norm_app_surface::blocks::body_key(crate::handcrafted::VARIANT, true, role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).expect("viewer assembly")).expect("json");
            assert!(json.contains(word), "{role} names {word}");
            for verb in ["setField", "insertItem", "removeItem", "applyRemedy"] {
                assert!(!json.contains(verb), "the viewer window {role} raises no {verb}");
            }
        }
    }
}
//#endregion 🔖️Handcrafted
