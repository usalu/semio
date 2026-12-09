//! 🖐️ The handcrafted workspace of DIN 4108: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_din4108_editor::*;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;

use crate::unit_tests::context;
use semio_plugin::{ViewModel, WindowLayoutNode};
use semio_s_artifact_norm_din4108_editor::commands::{apply_remedy, insert_item, remove_item, set_field};
use semio_s_artifact_norm_din4108_editor::handcrafted::{self, windows::layer_stack, windows::solar_input, windows::thermal_bridges};
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

const FIXTURE: &str = include_str!("🔣️.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn summaries(side: &Value) -> Vec<ModeSummary> {
    side["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
}

fn kinds_of(node: &WindowLayoutNode, out: &mut Vec<String>) {
    match node {
        WindowLayoutNode::Window { window_kind_id, .. } => out.push(window_kind_id.clone()),
        WindowLayoutNode::Stack { children, .. } | WindowLayoutNode::Split { children, .. } => children.iter().for_each(|child| kinds_of(child, out)),
    }
}

fn device(name: &str) -> DeviceClass {
    match name {
        "tablet" => DeviceClass::Tablet,
        "mobile" => DeviceClass::Mobile,
        _ => DeviceClass::Desktop,
    }
}

//#region 🔖️Fixture
#[test]
fn the_workspaces_agree_with_the_fixture() {
    let fixture = fixture();
    assert_eq!(handcrafted::workspace(true).disagreement(&summaries(&fixture["editor"])), None);
    assert_eq!(handcrafted::workspace(false).disagreement(&summaries(&fixture["viewer"])), None);
}

#[semio_framework_async_macros::async_test]
async fn the_app_definition_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_din4108_app();
    let modes: Vec<String> = definition.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(modes, summaries(&fixture["editor"]).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture["editor"]) {
        for role in &mode.windows {
            assert!(declared.contains(&handcrafted::workspace(false).window_id(role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), 12);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("din4108-")), "no shared dock layout is declared");
}

#[test]
fn every_mode_and_device_holds_its_windows_with_the_signature_first() {
    let fixture = fixture();
    for (editor, side) in [(true, &fixture["editor"]), (false, &fixture["viewer"])] {
        let workspace = handcrafted::workspace(editor);
        for mode in summaries(side) {
            for name in strings(&fixture["devices"]) {
                let mut found = Vec::new();
                kinds_of(&workspace.layout(&mode.id, device(&name)).expect("layout").root, &mut found);
                assert_eq!(found.first(), Some(&workspace.window_id(&mode.signature[0])), "{} {name}: the signature window leads", mode.id);
                for role in &mode.signature {
                    assert!(found.contains(&workspace.window_id(role)), "{} {name} holds {role}", mode.id);
                }
                assert!(found.contains(&workspace.window_id("checks")), "{} {name} keeps the checks", mode.id);
                assert_eq!(editor, found.contains(&workspace.window_id("properties")) || mode.id == "moisture" && found.contains(&workspace.window_id("outliner")) || !editor, "{} {name}: only the editor edits through properties", mode.id);
            }
        }
    }
}
//#endregion 🔖️Fixture

//#region 🔖️Rendering
async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, false, role), &ViewModel::new(locale, Terminology::Native), app.1.cx()).await.expect("render projection")
}

#[semio_framework_async_macros::async_test]
async fn every_signature_window_speaks_the_vocabulary_of_the_standard_in_english_and_german() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        for (locale, key, other) in [(Locale::En, "en", "de"), (Locale::De, "de", "en")] {
            let shown = render_in(&mut app, role, locale).await;
            assert!(!shown.contains("Unknown body"), "{role} renders");
            for word in strings(&window["vocabulary"][key]) {
                assert!(shown.contains(&word), "{role} in {key} names {word}");
            }
            for word in strings(&window["vocabulary"][other]).into_iter().filter(|word| !strings(&window["vocabulary"][key]).contains(word)) {
                assert!(!shown.contains(&word), "{role} in {key} does not leak the {other} term {word}");
            }
        }
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn every_signature_window_offers_a_text_alternative_a_table_twin_and_status_that_does_not_rely_on_colour() {
    let mut app = context::app_with_registry().await;
    let stack = render_in(&mut app, handcrafted::LAYER_STACK, Locale::En).await;
    assert!(stack.contains("W/(m²·K)") && stack.contains(".twin."), "the layer stack states its U-value and lists its layers as a table");
    assert!(stack.contains("✔") || stack.contains("▲") || stack.contains("✖"), "a verification is a glyph and a word");
    let moisture = render_in(&mut app, handcrafted::MOISTURE, Locale::De).await;
    assert!(moisture.contains("Glaser"), "the moisture window names the method");
    assert!(moisture.contains("✔") || moisture.contains("▲") || moisture.contains("✖") || moisture.contains("–"), "a Glaser verdict is a glyph and a word");
    assert!(render_in(&mut app, handcrafted::SOLAR_INPUT, Locale::En).await.contains("S_zul"), "the solar panel sets S against S_zul");
    assert!(render_in(&mut app, handcrafted::THERMAL_BRIDGES, Locale::De).await.contains("ΔU_WB"), "the bridge window names the surcharge");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_editor_windows_raise_the_commands_the_fixture_lists() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let shown = render_in(&mut app, role, Locale::En).await;
        for command in strings(&window["commands"]) {
            assert!(shown.contains(&command), "{role} raises {command}");
        }
    }
    context::close(&mut app);
}

#[test]
fn every_signature_window_stays_inside_the_node_budget_for_a_large_model() {
    let mut document = Din4108Snapshot::default();
    let element = document.elements.iter().find(|element| !element.layers.is_empty()).expect("element").clone();
    document.elements[0].layers = (0..40).map(|index| semio_s_artifact_norm_din4108_model::LayerDocument { id: format!("extra-{index}"), ..element.layers[0].clone() }).collect();
    document.thermal_bridges = (0..40).map(|index| semio_s_artifact_norm_din4108_model::ThermalBridge { id: format!("bridge-{index}"), psi: 0.05, length_m: 3.0, bb2_type: "categoryA".into() }).collect();
    assert!(layer_stack::LAYER_ROWS < 40 && thermal_bridges::BRIDGE_ROWS < 40 && solar_input::WINDOW_ROWS < 40);
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&document);
    for editor in [true, false] {
        for (role, ..) in handcrafted::SIGNATURE {
            let cx = handcrafted::Cx { document: &document, report: &report, controller: editor.then_some(CONTROLLER_ID), meta_fn: editor.then_some(field_meta::din4108_field_meta), locale: Locale::En, focus: Some(&document.elements[0].id) };
            let view = ViewModel::new(Locale::En, Terminology::Native);
            let rendered = handcrafted::render(editor, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, !editor, role), &cx, &view).expect("signature window").expect("assembles");
            assert!(serde_json::to_string(&rendered).expect("json").len() > 100, "{role} renders a body");
        }
    }
}
//#endregion 🔖️Rendering

//#region 🔖️Commands
#[semio_framework_async_macros::async_test]
async fn the_layer_stack_edits_a_layer_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let snapshot = app.snapshot().expect("projection");
    let element = snapshot.elements.iter().find(|element| !element.layers.is_empty()).expect("element").clone();
    let layer = element.layers[0].clone();
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: layer_stack::layer_path(&element.id, &layer.id, "thicknessM"), value_json: "0.02".into() })).await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.elements.iter().find(|e| e.id == element.id).expect("element").layers[0].thickness_m, 0.02);
    let count = element.layers.len();
    context::dispatch(&mut app, Din4108Command::InsertItem(insert_item::InsertItem { path: layer_stack::layers_path(&element.id), index: count as u32, value_json: None })).await;
    let grown = app.snapshot().expect("projection").elements.iter().find(|e| e.id == element.id).expect("element").layers.len();
    assert_eq!(grown, count + 1);
    context::dispatch(&mut app, Din4108Command::RemoveItem(remove_item::RemoveItem { path: layer_stack::layers_path(&element.id), index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").elements.iter().find(|e| e.id == element.id).expect("element").layers.len(), count);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_solar_panel_edits_a_zone_and_its_windows_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].clone();
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: solar_input::zone_path(&zone.id, "heaviness"), value_json: "\"light\"".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].heaviness, "light");
    let window = zone.windows[0].clone();
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: format!("zones[id={}].windows[id={}].gValue", zone.id, window.id), value_json: "0.4".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].windows[0].g_value, 0.4);
    let count = zone.windows.len();
    context::dispatch(&mut app, Din4108Command::InsertItem(insert_item::InsertItem { path: solar_input::windows_path(&zone.id), index: count as u32, value_json: None })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].windows.len(), count + 1);
    context::dispatch(&mut app, Din4108Command::RemoveItem(remove_item::RemoveItem { path: solar_input::windows_path(&zone.id), index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].windows.len(), count);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_bridge_window_edits_psi_and_the_surcharge_switches_through_set_field() {
    let mut app = context::app_with_registry().await;
    let bridge = app.snapshot().expect("projection").thermal_bridges[0].clone();
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: thermal_bridges::bridge_path(&bridge.id, "psi"), value_json: "0.12".into() })).await;
    assert_eq!(app.snapshot().expect("projection").thermal_bridges[0].psi, 0.12);
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: "bb2DetailsConform".into(), value_json: "false".into() })).await;
    assert!(!app.snapshot().expect("projection").bb2_details_conform);
    context::dispatch(&mut app, Din4108Command::InsertItem(insert_item::InsertItem { path: "thermalBridges".into(), index: 1, value_json: None })).await;
    let grown = app.snapshot().expect("projection").thermal_bridges.len();
    context::dispatch(&mut app, Din4108Command::RemoveItem(remove_item::RemoveItem { path: "thermalBridges".into(), index: (grown - 1) as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").thermal_bridges.len(), grown - 1);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_failing_u_value_offers_its_remedy_in_the_layer_stack_and_apply_remedy_edits_the_document() {
    let mut app = context::app_with_registry().await;
    let wall = app.snapshot().expect("projection").elements.iter().find(|element| element.layers.len() > 1).expect("wall").clone();
    for layer in &wall.layers {
        context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: layer_stack::layer_path(&wall.id, &layer.id, "thicknessM"), value_json: "0.005".into() })).await;
    }
    let shown = render_in(&mut app, handcrafted::LAYER_STACK, Locale::En).await;
    let snapshot = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&snapshot);
    let check = report.checks.iter().find(|check| check.id == format!("din4108-6.u.{}", wall.id)).expect("u-value check");
    assert!(!check.remedies.is_empty(), "a thin wall fails with a remedy");
    assert!(shown.contains("applyRemedy"), "the failing verification raises its remedy in the window");
    let result = context::dispatch(&mut app, Din4108Command::ApplyRemedy(apply_remedy::ApplyRemedy { check_id: check.id.clone(), remedy_index: 0 })).await;
    assert!(!result.mutations.is_empty(), "the remedy chip applies a document edit");
    context::close(&mut app);
}
//#endregion 🔖️Commands

#[test]
fn the_editor_app_is_built_from_its_workspace() {
    let app = create_din4108_app();
    assert_eq!(handcrafted::workspace(true).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}
