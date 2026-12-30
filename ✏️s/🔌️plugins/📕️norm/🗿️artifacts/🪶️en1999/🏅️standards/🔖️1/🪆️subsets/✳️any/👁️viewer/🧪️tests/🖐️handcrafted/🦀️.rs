//! 🖐️ The handcrafted workspace of the EN 1999 viewer: the viewer workspace against the language-agnostic fixture `🔣️.json`, its registration with the shell hook, the layout the hook chooses for every mode and device class, and the read-only signature windows in English and German.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; shared law: `semio_s_plugin_norm_app_surface::Workspace::{disagreement, app_disagreement}`.

use crate::*;
use semio_plugin::WindowLayoutNode;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::{visual_window_id, workspace_layout_choice, ModeSummary};
use semio_ui_locale::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");
const VARIANT: &str = "en1999";

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn summaries(fixture: &Value) -> Vec<ModeSummary> {
    fixture["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
}

fn device(name: &str) -> DeviceClass {
    match name {
        "tablet" => DeviceClass::Tablet,
        "mobile" => DeviceClass::Mobile,
        _ => DeviceClass::Desktop,
    }
}

fn kinds_of(node: &WindowLayoutNode, out: &mut Vec<String>) {
    match node {
        WindowLayoutNode::Window { window_kind_id, .. } => out.push(window_kind_id.clone()),
        WindowLayoutNode::Stack { children, .. } | WindowLayoutNode::Split { children, .. } => children.iter().for_each(|child| kinds_of(child, out)),
    }
}

fn shown(role: &str, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = En1999Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let built = <En1999Viewer as ArtifactViewer>::render(&semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, true, role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).expect("viewer assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(built).expect("json")
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(true).disagreement(&summaries(&fixture())), None);
}

#[test]
fn the_viewer_registers_its_workspace_and_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_en1999_viewer();
    assert_eq!(handcrafted::workspace(true).app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    assert_eq!(definition.modes.iter().map(|mode| mode.id.clone()).collect::<Vec<_>>(), summaries(&fixture).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture) {
        for role in &mode.signature {
            assert!(declared.contains(&visual_window_id(VARIANT, role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), definition.modes.len() * strings(&fixture["devices"]).len());
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with(&format!("{VARIANT}-"))), "no shared dock layout is declared");
}

#[test]
fn the_shell_hook_chooses_the_layout_of_every_mode_and_device_with_the_signature_and_the_checks() {
    let fixture = fixture();
    create_en1999_viewer();
    for mode in summaries(&fixture) {
        for name in strings(&fixture["devices"]) {
            let (id, layout) = workspace_layout_choice(VARIANT, true, &mode.id, device(&name)).unwrap_or_else(|| panic!("the hook answers {} {name}", mode.id));
            assert_eq!(id, format!("{VARIANT}-{}-{name}", mode.id));
            let mut found = Vec::new();
            kinds_of(&layout.root, &mut found);
            for role in &mode.signature {
                assert!(found.contains(&visual_window_id(VARIANT, role)), "{} {name} holds {role}", mode.id);
            }
            assert!(found.contains(&visual_window_id(VARIANT, "checks")), "{} {name} keeps the checks", mode.id);
            for kind in &found {
                assert!(mode.windows.iter().any(|role| &visual_window_id(VARIANT, role) == kind), "{} {name} only holds fixture windows, not {kind}", mode.id);
            }
        }
    }
    let default = fixture["defaultMode"].as_str().expect("default");
    assert_eq!(workspace_layout_choice(VARIANT, true, "unknown-mode", DeviceClass::Mobile).map(|(id, _)| id), Some(format!("{VARIANT}-{default}-mobile")));
}

#[test]
fn every_signature_window_speaks_both_languages_and_raises_no_document_command() {
    let fixture = fixture();
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let english = shown(role, Locale::En);
        let german = shown(role, Locale::De);
        assert!(!english.contains("Unknown body") && !german.contains("Unknown body"), "{role} renders");
        assert_ne!(english, german, "{role} differs between the locales");
        for (key, text) in [("en", &english), ("de", &german)] {
            for word in strings(&window["vocabulary"][key]) {
                assert!(text.contains(&word), "{role} in {key} names {word}: {text}");
            }
            for command in ["setField", "insertItem", "removeItem", "applyRemedy"] {
                assert!(!text.contains(command), "the viewer {role} raises no {command}");
            }
        }
    }
}

/// 🖱️ The app sends its selection as encoded addresses (`scope:1:…`): the signature windows show the selected member, the member of a selected part and the member of a selected check, and the first member without a selection.
#[test]
fn the_signature_windows_follow_a_selection_sent_as_an_encoded_address() {
    use semio_s_plugin_norm_app_surface::{blocks, check_address, selection_law, viewport3d::picking, NormViewerSurface};
    use semio_s_plugin_norm_structural_scene::EntityKind;
    let document = En1999Snapshot::full_showcase();
    let (first, second) = (document.members[0].id.clone(), document.members.last().expect("a member").id.clone());
    assert_ne!(first, second);
    selection_law::settle_viewer::<En1999Viewer>(&document);
    let report = En1999Viewer::view_report(&document, &semio_s_plugin_norm_compliance::LiveRequest::painting(selection_law::law_view().window_id.as_deref()));
    let check = report.checks.iter().find(|check| check.subject.entity_id == second && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).expect("a check of the last member");
    let member = |id: &str| (picking::granularity(EntityKind::Member), picking::entity_address(EntityKind::Member, id).expect("address"));
    let part = (picking::granularity(EntityKind::Support), picking::entity_address(EntityKind::Support, &format!("{second}:support-a")).expect("address"));
    let picks = [(None, &first), (Some(member(&first)), &first), (Some(member(&second)), &second), (Some(part), &second), (Some((picking::GRANULARITY_CHECK, check_address(&check.id).expect("address"))), &second)];
    for (pick, expected) in &picks {
        let picked: Vec<String> = pick.iter().map(|(_, address)| address.clone()).collect();
        assert!(picked.iter().all(|address| address.starts_with("scope:")), "{pick:?} is no encoded address");
        for role in [handcrafted::ROLE_ALLOY, handcrafted::ROLE_HAZ, handcrafted::ROLE_BUCKLING] {
            let text = selection_law::viewer_window::<En1999Viewer>(&document, &blocks::body_key(handcrafted::VARIANT, true, role), &picked);
            assert!(text.contains(&format!("Member {expected}: ")), "{role} with {pick:?} does not show {expected}: {text}");
        }
    }
}
