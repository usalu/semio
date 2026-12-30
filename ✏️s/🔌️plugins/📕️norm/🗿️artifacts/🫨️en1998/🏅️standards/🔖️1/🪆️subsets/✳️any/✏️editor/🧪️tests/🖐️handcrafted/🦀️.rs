//! 🖐️ The handcrafted workspace of EN 1998: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_en1998_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_plugin::{WindowLayoutNode, ViewModel};
use semio_s_artifact_norm_en1998_editor::commands::{insert_item, remove_item, set_field};
use semio_s_artifact_norm_en1998_editor::handcrafted;
use semio_s_artifact_norm_en1998_model::ImportanceClass;
use semio_s_plugin_norm_app_surface::blocks::{body_key, token};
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
    assert_eq!(handcrafted::workspace(false).disagreement(&summaries(&fixture["editor"])), None);
    assert_eq!(handcrafted::workspace(true).disagreement(&summaries(&fixture["viewer"])), None);
}

#[semio_framework_async_macros::async_test]
async fn the_app_definition_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_en1998_app();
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
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("en1998-")), "no shared dock layout is declared");
}

#[semio_framework_async_macros::async_test]
async fn the_app_is_built_from_the_registered_workspace() {
    let definition = create_en1998_app();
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
    for locale in [Locale::En, Locale::De] {
        let stack = render_in(&mut app, handcrafted::ROLE_STOREY_STACK, locale).await;
        let glyph_and_word = semio_s_plugin_norm_app_surface::status_glyph_text(semio_s_plugin_norm_compliance::CheckStatus::Pass, locale);
        assert!(stack.contains(&format!("{glyph_and_word} · ")), "a verification is a glyph and a word: {glyph_and_word}");
    }
    let spectrum = render_in(&mut app, handcrafted::ROLE_DESIGN_SPECTRUM, Locale::En).await;
    assert!(spectrum.contains("●"), "the chosen option is marked with a glyph and the word selected, not a colour");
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

/// 📜️ The storeys have no stiffness here, so that the 200 of the longest list cost no eigenvalue analysis per paint.
#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_artifact_norm_en1998_model::En1998Snapshot;
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let mut document = En1998Snapshot::compliant_de_office();
    document.buildings[0].storeys.iter_mut().for_each(|storey| (storey.stiffness_x, storey.stiffness_y) = (0.0, 0.0));
    let text = |row: &'static str, list: &Value| list[row].as_str().expect("text").to_owned();
    let rows: Vec<[String; 4]> = fixture["longLists"].as_array().expect("lists").iter().map(|list| ["role", "path", "list", "entry"].map(|row| text(row, list))).collect();
    let lists: Vec<SignatureList<'_>> = rows.iter().map(|[role, path, list, entry]| SignatureList { role, path, list, entry }).collect();
    let windows = SignatureWindows::<En1998Snapshot, (semio_s_plugin_norm_compliance::CheckReport, En1998Snapshot)> {
        body: &|role, _| body_key(handcrafted::VARIANT, false, role),
        prepare: &|document: En1998Snapshot| (semio_s_artifact_norm_en1998_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let cx = handcrafted::Cx { document, report, controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::en1998_field_meta), locale };
            handcrafted::render(&cx, body, &semio_plugin::TreeWindows::for_body(view, body)).expect("signature window")
        },
    };
    assert_eq!(signature_window_findings(&document, &windows, &lists), Vec::<String>::new());
}
//#endregion 🔖️Rendering

//#region 🔖️Commands
#[semio_framework_async_macros::async_test]
async fn the_spectrum_window_writes_site_and_behaviour_factor_through_set_field() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: "site.importanceClass".into(), value_json: format!("\"{}\"", token(&ImportanceClass::Iii)) })).await;
    assert_eq!(app.snapshot().expect("projection").site.importance_class, ImportanceClass::Iii);
    let (building, system) = { let snapshot = app.snapshot().expect("projection"); (snapshot.buildings[0].id.clone(), snapshot.buildings[0].systems[0].id.clone()) };
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: format!("buildings[id={building}].systems[id={system}].q0"), value_json: "2.5".into() })).await;
    assert_eq!(app.snapshot().expect("projection").buildings[0].systems[0].q0, 2.5);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_storey_stack_edits_a_storey_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let (building, storey) = { let snapshot = app.snapshot().expect("projection"); (snapshot.buildings[0].id.clone(), snapshot.buildings[0].storeys[0].id.clone()) };
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: handcrafted::storey_stack::storey_path(&building, &storey, "heightM"), value_json: "3.4".into() })).await;
    assert_eq!(app.snapshot().expect("projection").buildings[0].storeys[0].height_m, 3.4);
    let count = app.snapshot().expect("projection").buildings[0].storeys.len();
    let path = format!("buildings[id={building}].storeys");
    context::dispatch(&mut app, En1998Command::InsertItem(insert_item::InsertItem { path: path.clone(), index: count as u32, value_json: None })).await;
    assert_eq!(app.snapshot().expect("projection").buildings[0].storeys.len(), count + 1);
    context::dispatch(&mut app, En1998Command::RemoveItem(remove_item::RemoveItem { path, index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").buildings[0].storeys.len(), count);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_elements_window_writes_a_member_field_through_set_field() {
    let mut app = context::app_with_registry().await;
    let (building, member) = { let snapshot = app.snapshot().expect("projection"); (snapshot.buildings[0].id.clone(), snapshot.buildings[0].members[0].id.clone()) };
    context::dispatch(&mut app, En1998Command::SetField(set_field::SetField { path: handcrafted::elements::member_path(&building, &member, "minDimensionM"), value_json: "0.45".into() })).await;
    assert_eq!(app.snapshot().expect("projection").buildings[0].members[0].min_dimension_m, 0.45);
    context::close(&mut app);
}
//#endregion 🔖️Commands
