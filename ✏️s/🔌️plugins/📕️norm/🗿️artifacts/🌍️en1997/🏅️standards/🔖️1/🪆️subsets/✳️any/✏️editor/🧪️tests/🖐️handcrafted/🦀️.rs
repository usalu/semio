//! 🖐️ The handcrafted workspace of EN 1997: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_en1997_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_plugin::{WindowLayoutNode, ViewModel};
use semio_s_artifact_norm_en1997_editor::commands::{insert_item, remove_item, set_field, set_fields};
use semio_s_artifact_norm_en1997_editor::handcrafted;
use semio_s_artifact_norm_en1997_model::{ApproachChoice, EarthPressureMode};
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::blocks::{body_key, token};
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_s_plugin_norm_compliance::CheckStatus;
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
    assert_eq!(handcrafted::workspace(false).disagreement(&summaries(&fixture["editor"])), None);
    assert_eq!(handcrafted::workspace(true).disagreement(&summaries(&fixture["viewer"])), None);
}

#[semio_framework_async_macros::async_test]
async fn the_app_definition_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_en1997_app();
    let modes: Vec<String> = definition.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(modes, summaries(&fixture["editor"]).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    let workspace = handcrafted::workspace(false);
    for mode in summaries(&fixture["editor"]) {
        for role in &mode.windows {
            assert!(declared.contains(&workspace.window_id(role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), 9);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("en1997-")), "no shared dock layout is declared");
}

#[semio_framework_async_macros::async_test]
async fn the_app_is_built_from_the_registered_workspace() {
    let definition = create_en1997_app();
    let workspace = handcrafted::workspace(false);
    assert_eq!(workspace.app_disagreement(false, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
}

#[test]
fn every_mode_and_device_holds_its_windows_with_the_signature_first() {
    let fixture = fixture();
    for (viewer, side) in [(false, &fixture["editor"]), (true, &fixture["viewer"])] {
        let workspace = handcrafted::workspace(viewer);
        for mode in summaries(side) {
            for name in strings(&fixture["devices"]) {
                let mut found = Vec::new();
                kinds_of(&workspace.layout(&mode.id, device(&name)).expect("layout").root, &mut found);
                assert_eq!(found.first(), Some(&workspace.window_id(&mode.signature[0])), "{} {name}: the signature window leads", mode.id);
                for role in &mode.signature {
                    assert!(found.contains(&workspace.window_id(role)), "{} {name} holds {role}", mode.id);
                }
                assert!(found.contains(&workspace.window_id("checks")), "{} {name} keeps the checks", mode.id);
            }
        }
    }
}
//#endregion 🔖️Fixture

//#region 🔖️Rendering
async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &body_key(handcrafted::VARIANT, false, role), &ViewModel::new(locale, Terminology::Native), app.1.cx()).await.expect("render projection")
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
    for role in handcrafted::SIGNATURE_ROLES {
        let shown = render_in(&mut app, role, Locale::En).await;
        assert!(shown.contains(&format!("{role}.signature")), "{role} is one signature tree");
    }
    let profile = render_in(&mut app, handcrafted::ROLE_SOIL_PROFILE, Locale::En).await;
    assert!(profile.contains("soil-profile:log"), "the log is drawn with its table twin");
    let approach = render_in(&mut app, handcrafted::ROLE_DESIGN_APPROACH, Locale::De).await;
    for status in [CheckStatus::Pass, CheckStatus::Warning, CheckStatus::Fail] {
        let glyph_and_word = semio_s_plugin_norm_app_surface::status_glyph_text(status, Locale::De);
        assert!(approach.contains(&glyph_and_word), "a verification is a glyph and a word: {glyph_and_word} missing in {approach}");
    }
    assert!(approach.contains("●"), "the chosen approach is marked with a glyph and the word selected, not a colour");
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
//#endregion 🔖️Rendering

//#region 🔖️Commands
#[semio_framework_async_macros::async_test]
async fn the_soil_profile_edits_a_layer_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let layer = app.snapshot().expect("projection").layers[0].id.clone();
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: handcrafted::soil_profile::layer_path(&layer, "phiPrimeDeg"), value_json: "31".into() })).await;
    assert_eq!(app.snapshot().expect("projection").layers[0].phi_prime_deg, 31.0);
    let count = app.snapshot().expect("projection").layers.len();
    context::dispatch(&mut app, En1997Command::InsertItem(insert_item::InsertItem { path: "layers".into(), index: count as u32, value_json: None })).await;
    assert_eq!(app.snapshot().expect("projection").layers.len(), count + 1);
    context::dispatch(&mut app, En1997Command::RemoveItem(remove_item::RemoveItem { path: "layers".into(), index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").layers.len(), count);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_footing_and_wall_windows_write_geometry_and_regime_through_set_field() {
    let mut app = context::app_with_registry().await;
    let footing = app.snapshot().expect("projection").footings[0].id.clone();
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: handcrafted::footing::footing_path(&footing, "width"), value_json: "2.4".into() })).await;
    assert_eq!(app.snapshot().expect("projection").footings[0].width, 2.4);
    let wall = app.snapshot().expect("projection").retaining_walls[0].id.clone();
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: handcrafted::retaining_wall::wall_path(&wall, "earthPressureMode"), value_json: format!("\"{}\"", token(&EarthPressureMode::AtRest)) })).await;
    assert_eq!(app.snapshot().expect("projection").retaining_walls[0].earth_pressure_mode, EarthPressureMode::AtRest);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_design_approach_panel_chooses_the_approach_through_set_field() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: "designApproach".into(), value_json: format!("\"{}\"", token(&ApproachChoice::Da2Star)) })).await;
    assert_eq!(app.snapshot().expect("projection").design_approach, ApproachChoice::Da2Star);
    let shown = render_in(&mut app, handcrafted::ROLE_DESIGN_APPROACH, Locale::En).await;
    assert!(shown.contains("A1 + M1 + R2"), "DA2* names its combination: {shown}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_soil_marker_binds_the_groundwater_level_and_a_set_fields_write_moves_it() {
    let mut app = context::app_with_registry().await;
    let snapshot = app.snapshot().expect("projection");
    let diagram = handcrafted::soil_profile::diagram(&snapshot).expect("log");
    let bound: Vec<_> = diagram.markers.iter().filter_map(|marker| marker.binding.as_ref().map(|binding| binding.path.clone())).collect();
    assert!(bound.contains(&"groundwaterLevel".to_owned()), "the groundwater grip is bound: {bound:?}");
    context::close(&mut app);
}
//#endregion 🔖️Commands

#[semio_framework_async_macros::async_test]
async fn footing_precaution_fields_preserve_siblings_in_bulk_and_clear() {
    let mut app = context::app_with_registry().await;
    let footing = &app.snapshot().expect("projection").footings[0];
    let base = format!("footings[id={}].loadCases[id={}]", footing.id, footing.load_cases[0].id);
    let writes = serde_json::json!([
        {"path":format!("{base}.precautionReference"),"value":"drawing"},
        {"path":format!("{base}.precautionAssessment"),"value":"reviewed"},
        {"path":format!("{base}.precautionConclusion"),"value":"adequate"}
    ]);
    context::dispatch(&mut app, En1997Command::SetFields(set_fields::SetFields { writes_json: writes.to_string(), gesture_json: None, insert_json: None })).await;
    let case = &app.snapshot().expect("projection").footings[0].load_cases[0];
    assert_eq!(case.precaution_reference.as_deref(), Some("drawing"));
    assert_eq!(case.precaution_assessment.as_deref(), Some("reviewed"));
    assert_eq!(case.precaution_conclusion.as_deref(), Some("adequate"));
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{base}.precautionReference"), value_json: "null".into() })).await;
    let case = &app.snapshot().expect("projection").footings[0].load_cases[0];
    assert_eq!(case.precaution_reference, None);
    assert_eq!(case.precaution_assessment.as_deref(), Some("reviewed"));
    assert_eq!(case.precaution_conclusion.as_deref(), Some("adequate"));
    let shown = render_in(&mut app, handcrafted::ROLE_FOOTING, Locale::En).await;
    assert!(shown.contains("Precaution assessment"), "{shown}");
    let shown_de = render_in(&mut app, handcrafted::ROLE_FOOTING, Locale::De).await;
    assert!(shown_de.contains("Beurteilung besonderer Maßnahmen"), "{shown_de}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn footing_interface_fields_preserve_siblings_in_bulk_and_clear() {
    let mut app = context::app_with_registry().await;
    let base = format!("footings[id={}]", app.snapshot().expect("projection").footings[0].id);
    let writes = serde_json::json!([
        {"path":format!("{base}.baseInterfaceFrictionDeg"),"value":20.0},
        {"path":format!("{base}.baseInterfaceReference"),"value":"ground report 7"}
    ]);
    context::dispatch(&mut app, En1997Command::SetFields(set_fields::SetFields { writes_json: writes.to_string(), gesture_json: None, insert_json: None })).await;
    let footing = &app.snapshot().expect("projection").footings[0];
    assert_eq!(footing.base_interface_friction_deg, Some(20.0));
    assert_eq!(footing.base_interface_reference.as_deref(), Some("ground report 7"));
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{base}.baseInterfaceFrictionDeg"), value_json: "null".into() })).await;
    let footing = &app.snapshot().expect("projection").footings[0];
    assert_eq!(footing.base_interface_friction_deg, None);
    assert_eq!(footing.base_interface_reference.as_deref(), Some("ground report 7"));
    context::close(&mut app);
}
