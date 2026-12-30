//! 🖐️ The handcrafted workspace of the DIN V 18599 viewer: the viewer workspace against the language-agnostic fixture `🔣️.json`, its registration with the shell hook, the layout the hook chooses for every mode and device class, and the read-only signature windows in English and German.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; shared law: `semio_s_plugin_norm_app_surface::Workspace::{disagreement, app_disagreement}`.

use crate::*;
use semio_plugin::WindowLayoutNode;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::{visual_window_id, workspace_layout_choice, ModeSummary};
use semio_ui_locale::Locale;
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");
const VARIANT: &str = "din18599";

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
    let snapshot = Din18599Snapshot::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let built = <Din18599Viewer as ArtifactViewer>::render(&semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, true, role), &doc, &ConfigView { snapshot: &NoConfig::default(), window: None }, &semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native)).expect("viewer assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(built).expect("json")
}

#[test]
fn the_zone_tree_marks_the_zone_whose_encoded_address_the_app_sends() {
    let document = Din18599Snapshot::default();
    let body = semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, true, handcrafted::ZONE_TREE);
    semio_s_plugin_norm_app_surface::selection_law::settle_viewer::<Din18599Viewer>(&document);
    let shown = |picked: &[String]| semio_s_plugin_norm_app_surface::selection_law::viewer_window::<Din18599Viewer>(&document, &body, picked);
    let zone = document.zones[0].id.clone();
    let address = |collection: &str, id: &str| format!("scope:1:{}:{collection}{}:{id}", collection.len(), id.len());
    let picked = address("zones", &zone);
    let unpicked = shown(&[]);
    assert!(unpicked.contains(&picked), "the row carries the address the app sends back: {unpicked}");
    assert_eq!(shown(&[address("zones", "elsewhere")]), unpicked, "an unknown zone marks nothing");
    let marked = shown(&[picked]);
    assert_ne!(marked, unpicked, "the picked zone is marked");
    assert_eq!(marked, shown(&[zone]), "an address and the plain id mark the same zone");
}

/// 🔥️ The heating has one final and one primary energy in every window: the first stage of the chain receives what the energy flow names, in every automation class.
#[test]
fn the_system_chain_and_the_energy_flow_name_one_final_energy() {
    use handcrafted::windows::{energy_flow, system_chain};
    use semio_s_artifact_norm_din18599_model::AutomationClass;
    let mut document = Din18599Snapshot::default();
    document.heating.energy_carrier = "natural_gas".into();
    for class in [AutomationClass::A, AutomationClass::C, AutomationClass::D, AutomationClass::B] {
        document.automation_class = class;
        let report = semio_s_artifact_norm_din18599_inferences::evaluate(&document);
        for (locale, final_name, primary_name) in [(Locale::En, "Final energy", "Primary energy"), (Locale::De, "Endenergie", "Primärenergie")] {
            let ctx = handcrafted::Ctx { document: &document, report: &report, locale, editor: false, picked: &[] };
            let (chain, heating) = (system_chain::stages(&ctx), &energy_flow::services(&ctx)[0]);
            assert_eq!(chain[0].energy_in_kwh, heating.final_kwh, "{class:?}");
            assert!(chain.windows(2).all(|pair| pair[0].energy_out_kwh == pair[1].energy_in_kwh), "{class:?}");
            let received = heating.useful_kwh * semio_s_artifact_norm_din18599_scene::automation_share(&document);
            assert!((chain[3].energy_out_kwh - received).abs() < 1e-6, "{class:?}");
            let text = system_chain::text_alternative(&ctx);
            assert!(text.contains(&format!("{final_name} {:.0} kWh/a; {primary_name} {:.0} kWh/a", heating.final_kwh, heating.primary_kwh)), "{text}");
            assert!(class != AutomationClass::B || text.contains("8970") && text.contains("9867"), "{text}");
        }
    }
}

#[test]
fn the_zone_tree_counts_one_zone_in_the_singular_after_the_building() {
    let mut document = Din18599Snapshot::default();
    let report = semio_s_artifact_norm_din18599_inferences::evaluate(&document);
    for (count, en, de) in [(1, "Building: 1 Zone, ", "Gebäude: 1 Zone, "), (2, "Building: 2 Zones, ", "Gebäude: 2 Zonen, ")] {
        document.zones.resize_with(count, || Din18599Snapshot::default().zones.remove(0));
        for (locale, start) in [(Locale::En, en), (Locale::De, de)] {
            let ctx = handcrafted::Ctx { document: &document, report: &report, locale, editor: false, picked: &[] };
            let text = handcrafted::windows::zone_tree::text_alternative(&ctx);
            assert!(text.starts_with(start), "{text}");
        }
    }
}

#[test]
fn the_viewer_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(false).disagreement(&summaries(&fixture())), None);
}

#[test]
fn the_viewer_registers_its_workspace_and_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_din18599_viewer();
    assert_eq!(handcrafted::workspace(false).app_disagreement(true, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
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
    create_din18599_viewer();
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
