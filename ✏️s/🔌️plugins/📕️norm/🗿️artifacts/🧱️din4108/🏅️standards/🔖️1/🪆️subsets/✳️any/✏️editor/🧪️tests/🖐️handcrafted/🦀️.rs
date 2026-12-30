//! 🖐️ The handcrafted workspace of DIN 4108: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_din4108_editor::*;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;

use crate::unit_tests::context;
use semio_plugin::{ViewModel, WindowLayoutNode};
use semio_s_artifact_norm_din4108_editor::commands::{apply_remedy, insert_item, remove_item, set_field};
use semio_s_artifact_norm_din4108_editor::handcrafted::{self, windows::layer_stack, windows::moisture, windows::solar_input, windows::thermal_bridges};
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_plugin_norm_app_surface::handcrafted_panels::status_word;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_compliance::CheckStatus;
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
                assert_eq!(editor, found.contains(&workspace.window_id("properties")), "{} {name}: only the editor edits through properties", mode.id);
            }
        }
    }
}
//#endregion 🔖️Fixture

//#region 🔖️Rendering
async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, false, role), &ViewModel::new(locale, Terminology::Native), app.1.cx()).await.expect("render projection")
}

/// 🏷️ The compound names of the fields and lists below `value`, such as `thermalBridges`.
fn compound_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(entries) => entries.iter().for_each(|(name, inner)| {
            if name.contains(char::is_uppercase) {
                names.insert(name.clone());
            }
            compound_names(inner, names);
        }),
        serde_json::Value::Array(rows) => rows.iter().for_each(|row| compound_names(row, names)),
        _ => {}
    }
}

/// 📖️ The texts a reader sees in a rendered window: labels, descriptions, titles and plain text rows.
fn shown_texts(value: &serde_json::Value, texts: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(entries) => {
            let plain = entries.get("type").and_then(|kind| kind.as_str()) == Some("text");
            texts.extend(entries.iter().filter(|(key, _)| ["label", "description", "title"].contains(&key.as_str()) || plain && key.as_str() == "value").filter_map(|(_, text)| text.as_str()).map(str::to_owned));
            entries.values().for_each(|inner| shown_texts(inner, texts));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| shown_texts(item, texts)),
        _ => {}
    }
}

/// 🙈️ The visible texts of the window `role` name no field by its internal name.
fn assert_no_internal_name(role: &str, rendered: &str) {
    let mut names = std::collections::BTreeSet::new();
    compound_names(&serde_json::from_str(include_str!("../../../🖼️assets/🎬️demo/🔣️.json")).expect("the demo document"), &mut names);
    let mut texts = Vec::new();
    shown_texts(&serde_json::from_str(rendered).expect("the window is JSON"), &mut texts);
    assert!(texts.len() > 5, "{role}: {texts:?}");
    let wrong: Vec<&String> = texts.iter().filter(|text| text.contains("[id=") || text.split(|sign: char| !sign.is_alphanumeric()).any(|word| names.contains(word))).collect();
    assert!(wrong.is_empty(), "{role}: {wrong:?}");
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
            assert_no_internal_name(role, &shown);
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
    let mut stack = render_in(&mut app, handcrafted::LAYER_STACK, Locale::En).await;
    assert!(stack.contains("W/(m²·K)") && stack.contains(".twin."), "the layer stack states its U-value and lists its layers as a table");
    let words = [CheckStatus::Pass, CheckStatus::Warning, CheckStatus::Fail, CheckStatus::UnverifiedBasis].map(|status| status_word(status, Locale::En));
    for _ in 0..600 {
        if words.iter().any(|word| stack.contains(word)) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        stack = render_in(&mut app, handcrafted::LAYER_STACK, Locale::En).await;
    }
    assert!(words.iter().any(|word| stack.contains(word)), "a verification is a glyph and a word");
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

fn long_document(count: usize) -> Din4108Snapshot {
    let mut document = Din4108Snapshot::default();
    let at = document.elements.iter().position(|element| !element.layers.is_empty()).expect("element");
    let (element, zone) = (document.elements[at].clone(), document.zones[0].clone());
    let rows = |prefix: &str| (0..count).map(|index| format!("{prefix}-{index}")).collect::<Vec<_>>();
    document.elements[at].layers = rows("layer").into_iter().map(|id| semio_s_artifact_norm_din4108_model::LayerDocument { id, ..element.layers[0].clone() }).collect();
    document.elements.extend(rows("element").into_iter().map(|id| semio_s_artifact_norm_din4108_model::EnvelopeElement { id, ..element.clone() }));
    document.zones[0].windows = rows("window").into_iter().map(|id| semio_s_artifact_norm_din4108_model::ZoneWindow { id, ..zone.windows[0].clone() }).collect();
    document.zones.extend(rows("zone").into_iter().map(|id| semio_s_artifact_norm_din4108_model::ThermalZone { id, ..zone.clone() }));
    document.thermal_bridges = rows("bridge").into_iter().map(|id| semio_s_artifact_norm_din4108_model::ThermalBridge { id, ..document.thermal_bridges[0].clone() }).collect();
    document
}

#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let document = Din4108Snapshot::default();
    let layered = document.elements.iter().position(|element| !element.layers.is_empty()).expect("element");
    let rows = fixture["longLists"]["lists"].as_array().expect("lists");
    let paths: Vec<String> = rows.iter().map(|row| row["path"].as_str().expect("path").replace("{layered}", &layered.to_string())).collect();
    let lists: Vec<SignatureList<'_>> = rows.iter().zip(&paths).map(|(row, path)| SignatureList { role: row["role"].as_str().expect("role"), path, list: row["list"].as_str().expect("list"), entry: row["entry"].as_str().expect("entry") }).collect();
    let windows = SignatureWindows::<Din4108Snapshot, (semio_s_plugin_norm_compliance::CheckReport, Din4108Snapshot)> {
        body: &|role, editor| semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, !editor, role),
        prepare: &|document: Din4108Snapshot| (semio_s_artifact_norm_din4108_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let cx = handcrafted::Cx { document, report, controller: editor.then_some(CONTROLLER_ID), meta_fn: editor.then_some(field_meta::din4108_field_meta), locale, focus: None };
            handcrafted::render(editor, body, &cx, view).expect("signature window")
        },
    };
    assert_eq!(signature_window_findings(&document, &windows, &lists), Vec::<String>::new());
}

#[test]
fn a_text_alternative_counts_the_entries_it_does_not_name() {
    let fixture = fixture();
    let law = &fixture["longLists"]["alternative"];
    let document = long_document(law["count"].as_u64().expect("count") as usize);
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&document);
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let focus = document.elements.iter().find(|element| !element.layers.is_empty()).map(|element| element.id.as_str());
        let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus };
        for (role, text) in [(handcrafted::LAYER_STACK, layer_stack::alternative(&cx)), (handcrafted::MOISTURE, moisture::alternative(&cx)), (handcrafted::SOLAR_INPUT, solar_input::alternative(&cx))] {
            for expected in strings(&law[role][key]) {
                assert!(text.contains(&expected), "{role} in {key} says {expected}: {text}");
            }
        }
    }
}
/// 👁️ What a visitor reads: an ordinary wall is judged by its thermal resistance, never against a limit of 0, a foil is not 0 mm thick, and the climate of the drawings is not the entered one.
#[test]
fn the_windows_name_the_check_that_applies_and_the_climate_that_is_drawn() {
    let mut document = Din4108Snapshot::default();
    for (thickness, en, de) in [(0.14, "R = 4.329 m²·K/W · minimum 1.2 m²·K/W · ", "R = 4,329 m²·K/W · Mindestwert 1,2 m²·K/W · "), (0.02, "R = 0.901 m²·K/W · minimum 1.2 m²·K/W · ", "R = 0,901 m²·K/W · Mindestwert 1,2 m²·K/W · ")] {
        document.elements[0].layers[2].thickness_m = thickness;
        let report = semio_s_artifact_norm_din4108_inferences::evaluate(&document);
        for (locale, expected) in [(Locale::En, en), (Locale::De, de)] {
            let at = |focus| handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus: Some(focus) };
            let line = layer_stack::u_value_line(&at("wall-north"), &document.elements[0]);
            assert!(line.contains(expected), "{line}");
            let foil = layer_stack::alternative(&at("roof"));
            assert!(foil.contains(if locale == Locale::En { "PE vapour barrier 0.2 mm" } else { "PE-Dampfbremse 0,2 mm" }), "{foil}");
        }
    }
    (document.t_int_c, document.rh_int) = (24.0, 0.6);
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&document);
    let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale: Locale::En, focus: Some("roof") };
    let text = moisture::alternative(&cx);
    assert!(text.contains("fixed winter climate of DIN 4108-3 Annex A (20 °C and 50 % inside, -5 °C and 80 % outside)") && text.contains("The indoor climate entered, 24 °C, 60 %, decides the mould check."), "{text}");
    assert!(moisture::checks_of(&cx, &document.elements[1]).iter().any(|check| check.id == "din4108-2.frsi.roof"));
}

/// 📶️ A row just above its limit never reads 100 %, in both languages; a met one keeps whole percent.
#[test]
fn a_utilisation_just_above_the_limit_never_reads_one_hundred_percent() {
    let document = Din4108Snapshot::default();
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&document);
    for (locale, expected) in [(Locale::En, ["84", "100", "100.4", "125", "> 9999"]), (Locale::De, ["84", "100", "100,4", "125", "> 9999"])] {
        let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus: None };
        assert_eq!([0.84, 1.0, 1.0035, 1.25, 1.0e6].map(|ratio| cx.percent(ratio)), expected);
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
    context::dispatch(&mut app, Din4108Command::SetField(set_field::SetField { path: format!("elements[id={}].deltaUG", wall.id), value_json: "0.02".into() })).await;
    let shown = render_in(&mut app, handcrafted::LAYER_STACK, Locale::En).await;
    let snapshot = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din4108_inferences::evaluate(&snapshot);
    let check = report.checks.iter().find(|check| check.id == format!("din4108-6.u.{}", wall.id)).expect("u-value check");
    assert!(!check.remedies.is_empty(), "a thin wall fails with a remedy");
    assert!(shown.contains("applyRemedy"), "the failing verification raises its remedy in the window");
    context::dispatch(&mut app, Din4108Command::ApplyRemedy(apply_remedy::ApplyRemedy { check_id: check.id.clone(), remedy_index: 0 })).await;
    assert_ne!(app.snapshot().expect("projection"), snapshot, "the remedy chip applies a document edit");
    context::close(&mut app);
}
//#endregion 🔖️Commands

#[test]
fn the_editor_app_is_built_from_its_workspace() {
    let app = create_din4108_app();
    assert_eq!(handcrafted::workspace(true).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}
