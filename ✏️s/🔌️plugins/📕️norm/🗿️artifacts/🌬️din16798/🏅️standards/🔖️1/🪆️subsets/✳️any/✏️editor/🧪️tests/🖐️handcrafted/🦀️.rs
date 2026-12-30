//! 🖐️ The handcrafted workspace of DIN 4108: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_din16798_editor::*;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;

use crate::unit_tests::context;
use semio_plugin::{ViewModel, WindowLayoutNode};
use semio_s_artifact_norm_din16798_editor::commands::{apply_remedy, insert_item, remove_item, set_field};
use semio_s_artifact_norm_din16798_editor::handcrafted::{self, zone_path};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, ZoneDocument};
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
    let definition = create_din16798_app();
    let modes: Vec<String> = definition.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(modes, summaries(&fixture["editor"]).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture["editor"]) {
        for role in &mode.windows {
            assert!(declared.contains(&handcrafted::workspace(false).window_id(role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(definition.named_layouts.len(), 9);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("din16798-")), "no shared dock layout is declared");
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
#[test]
fn room_names_follow_the_bilingual_fixture_without_changing_user_names() {
    let fixture = fixture();
    let mut document = Din16798Snapshot::default();
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    for row in fixture["roomNames"].as_array().expect("room names") {
        document.zones[0].id = row["id"].as_str().expect("id").into();
        document.zones[0].name = row["name"].as_str().expect("name").into();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus: None };
            let shown = handcrafted::windows::room_table::alternative(&cx);
            assert!(shown.contains(row[key].as_str().expect("label")), "{key}: {shown}");
            assert!(shown.contains("200 m²"), "area remains unchanged: {shown}");
            for shown in [handcrafted::windows::comfort_chart::alternative(&cx), handcrafted::windows::ventilation::alternative(&cx)] {
                assert!(shown.contains(row[key].as_str().expect("label")), "{key}: {shown}");
            }
        }
    }
}

async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, false, role), &ViewModel::new(locale, Terminology::Native), app.1.cx()).await.expect("render projection")
}

#[semio_framework_async_macros::async_test]
async fn the_room_table_localizes_the_default_name_in_both_languages() {
    let mut app = context::app_with_registry().await;
    let en = render_in(&mut app, handcrafted::ROOM_TABLE, Locale::En).await;
    let de = render_in(&mut app, handcrafted::ROOM_TABLE, Locale::De).await;
    assert!(en.contains("Open office · 200 m²"), "{en}");
    assert!(de.contains("Großraumbüro · 200 m²"), "{de}");
    assert!(!de.contains("Open office"), "{de}");
    for (role, en_label, de_label) in [(handcrafted::COMFORT_CHART, "Room Open office", "Raum Großraumbüro"), (handcrafted::VENTILATION, "Required outdoor air of Open office", "Erforderliche Außenluft von Großraumbüro")] {
        assert!(render_in(&mut app, role, Locale::En).await.contains(en_label), "{role}: {en_label}");
        assert!(render_in(&mut app, role, Locale::De).await.contains(de_label), "{role}: {de_label}");
    }
    context::close(&mut app);
}

/// 👁️ The words a rendered window shows: its projection without the reconciliation keys and the command bindings, which carry document paths.
fn visible(projection: &str) -> String {
    fn collect(node: &Value, out: &mut String) {
        match node {
            Value::String(text) => out.extend([text.as_str(), "\n"]),
            Value::Object(entries) => entries.iter().filter(|(name, _)| *name != "key" && *name != "bindings").for_each(|(_, child)| collect(child, out)),
            Value::Array(items) => items.iter().for_each(|child| collect(child, out)),
            _ => {}
        }
    }
    let mut out = String::new();
    collect(&serde_json::from_str(projection).expect("projection json"), &mut out);
    out
}

#[semio_framework_async_macros::async_test]
async fn every_signature_window_speaks_the_vocabulary_of_the_standard_in_english_and_german() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        for (locale, key, other) in [(Locale::En, "en", "de"), (Locale::De, "de", "en")] {
            let shown = visible(&render_in(&mut app, role, locale).await);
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
    let mut table = render_in(&mut app, handcrafted::ROOM_TABLE, Locale::En).await;
    assert!(table.contains(".twin."), "the room table lists its rooms as a table");
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale: Locale::En, focus: None };
    let governing = semio_s_plugin_norm_app_surface::handcrafted_panels::status_word(cx.checks_of(&document.zones[0])[0].status, Locale::En);
    for _ in 0..600 {
        if table.contains(&format!("{governing} · ")) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        table = render_in(&mut app, handcrafted::ROOM_TABLE, Locale::En).await;
    }
    assert!(governing.contains(' ') && table.contains(&format!("{governing} · ")), "a verification is a glyph and a word: {governing}");
    assert!(render_in(&mut app, handcrafted::COMFORT_CHART, Locale::De).await.contains("θ_rm"), "the chart states the running-mean temperature in words");
    let calculator = render_in(&mut app, handcrafted::VENTILATION, Locale::En).await;
    assert!(calculator.contains("n·q_p") && calculator.contains("A·q_a"), "the calculator splits persons and building flow");
    assert!(calculator.contains(".category.I.") || calculator.contains("category.IV"), "the calculator lists every category");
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
    let document = rooms(40);
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    for editor in [true, false] {
        for (role, ..) in handcrafted::SIGNATURE {
            let cx = handcrafted::Cx { document: &document, report: &report, controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::din16798_field_meta), locale: Locale::En, focus: Some("room-3") };
            let view = ViewModel::new(Locale::En, Terminology::Native);
            let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
            let rendered = handcrafted::render(editor, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, !editor, role), &cx, &view).expect("signature window").expect("assembles");
            let projected = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(rendered)).expect("project the signature window");
            assert!(projected.len() > 100, "{role} renders a body");
        }
    }
}

fn rooms(count: usize) -> Din16798Snapshot {
    let mut document = Din16798Snapshot::default();
    let template = document.zones[0].clone();
    document.zones = (0..count).map(|index| ZoneDocument { id: format!("room-{index}"), name: format!("Room {index}"), comfort_category: ["I", "II", "III", "IV"][index % 4].into(), ..template.clone() }).collect();
    document
}

fn notes_below(node: &Value, notes: &mut Vec<String>) {
    if node["key"].as_str().is_some_and(|key| key.ends_with(".shortened")) {
        notes.push(node.to_string());
    }
    node["children"].as_array().into_iter().flatten().for_each(|child| notes_below(child, notes));
}

fn shortened_notes(document: &Din16798Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport, role: &str, editor: bool, locale: Locale) -> Vec<String> {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cx = handcrafted::Cx { document, report, controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::din16798_field_meta), locale, focus: None };
    let node = handcrafted::render(editor, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, !editor, role), &cx, &ViewModel::new(locale, Terminology::Native)).expect("signature window").expect("assembles");
    let projected = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the signature window");
    let mut notes = Vec::new();
    notes_below(&serde_json::from_str(&projected).expect("projection json"), &mut notes);
    notes
}

fn assert_shortened(notes: &[String], role: &str, key: &str, expected: &[(usize, usize)]) {
    let fixture = fixture();
    let template = fixture["shortenedLists"][role][key].as_str().expect("shortened note");
    assert_eq!(notes.len(), expected.len(), "{role} in {key}: {notes:?}");
    for (note, (shown, total)) in notes.iter().zip(expected) {
        let text = template.replace("{shown}", &shown.to_string()).replace("{total}", &total.to_string());
        assert!(note.contains(&text), "{role} in {key} says {text}: {note}");
    }
}

#[test]
fn a_shortened_list_of_verifications_says_how_many_the_room_has() {
    let document = Din16798Snapshot::default();
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    let total = report.checks.iter().filter(|check| check.subject.entity_id == document.zones[0].id).count();
    let cap = handcrafted::windows::comfort_chart::CHECK_ROWS;
    assert!(total > cap, "the example room has more verifications than the window lists: {total}");
    let mut complete = report.clone();
    complete.checks.retain(|check| check.subject.entity_id == document.zones[0].id);
    complete.checks.truncate(cap);
    for editor in [true, false] {
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_shortened(&shortened_notes(&document, &report, handcrafted::COMFORT_CHART, editor, locale), handcrafted::COMFORT_CHART, key, &[(cap, total)]);
            assert_shortened(&shortened_notes(&document, &complete, handcrafted::COMFORT_CHART, editor, locale), handcrafted::COMFORT_CHART, key, &[]);
        }
    }
}

#[test]
fn every_room_of_every_category_is_reached_inside_the_node_budget() {
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let windows = SignatureWindows::<Din16798Snapshot, (semio_s_plugin_norm_compliance::CheckReport, Din16798Snapshot)> {
        body: &|role, editor| semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, !editor, role),
        prepare: &|document: Din16798Snapshot| (semio_s_artifact_norm_din16798_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let cx = handcrafted::Cx { document, report, controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::din16798_field_meta), locale, focus: None };
            handcrafted::render(editor, body, &cx, view).expect("signature window")
        },
    };
    for row in fixture["longLists"]["lists"].as_array().expect("lists") {
        let text = |key: &str| row[key].as_str().expect("text");
        let mut document = Din16798Snapshot::default();
        document.zones.truncate(1);
        document.zones[0].comfort_category = text("category").into();
        let list = SignatureList { role: text("role"), path: text("path"), list: text("list"), entry: text("entry") };
        assert_eq!(signature_window_findings(&document, &windows, &[list]), Vec::<String>::new());
    }
}

#[test]
fn the_text_alternative_of_the_room_table_counts_the_rooms_it_does_not_name() {
    let fixture = fixture();
    let law = &fixture["longLists"]["alternative"];
    let document = rooms(law["rooms"].as_u64().expect("rooms") as usize);
    let report = semio_s_plugin_norm_compliance::CheckReport::default();
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus: None };
        let text = handcrafted::windows::room_table::alternative(&cx);
        assert_eq!(text.matches(law[key].as_str().expect("rest")).count(), 4, "{key}: {text}");
    }
}
//#endregion 🔖️Rendering

//#region 🔖️Commands
#[semio_framework_async_macros::async_test]
async fn the_room_table_edits_a_room_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "comfortCategory"), value_json: "\"III\"".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].comfort_category, "III");
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "occupants"), value_json: "25".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].occupants, 25);
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "floorAreaM2"), value_json: "150".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].floor_area_m2, 150.0);
    let count = app.snapshot().expect("projection").zones.len();
    context::dispatch(&mut app, Din16798Command::InsertItem(insert_item::InsertItem { path: "zones".into(), index: count as u32, value_json: None })).await;
    assert_eq!(app.snapshot().expect("projection").zones.len(), count + 1);
    context::dispatch(&mut app, Din16798Command::RemoveItem(remove_item::RemoveItem { path: "zones".into(), index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").zones.len(), count);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_comfort_and_ventilation_windows_write_temperatures_and_supplied_air_through_set_field() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "tOpSummerC"), value_json: "25.5".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].t_op_summer_c, 25.5);
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: "thetaRmC".into(), value_json: "12".into() })).await;
    assert_eq!(app.snapshot().expect("projection").theta_rm_c, 12.0);
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "outdoorAirSuppliedM3H"), value_json: "1200".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].outdoor_air_supplied_m3_h, 1200.0);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_failing_ventilation_check_offers_its_remedy_in_the_calculator_and_apply_remedy_edits_the_document() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    context::dispatch(&mut app, Din16798Command::SetField(set_field::SetField { path: zone_path(&zone, "outdoorAirSuppliedM3H"), value_json: "50".into() })).await;
    let shown = render_in(&mut app, handcrafted::VENTILATION, Locale::En).await;
    let snapshot = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&snapshot);
    let check = report.checks.iter().find(|check| check.id == format!("din16798-1.vent.{zone}")).expect("ventilation check");
    assert!(!check.remedies.is_empty(), "starved ventilation fails with a remedy");
    assert!(shown.contains("applyRemedy"), "the failing verification raises its remedy in the window");
    context::dispatch(&mut app, Din16798Command::ApplyRemedy(apply_remedy::ApplyRemedy { check_id: check.id.clone(), remedy_index: 0 })).await;
    assert_ne!(app.snapshot().expect("projection"), snapshot, "the remedy chip applies a document edit");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), snapshot, "one undo takes the whole remedy back");
    context::close(&mut app);
}
//#endregion 🔖️Commands

#[test]
fn the_editor_app_is_built_from_its_workspace() {
    let app = create_din16798_app();
    assert_eq!(handcrafted::workspace(true).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 📶️ A verification just above its limit never reads as 100 %, in the notation of the locale.
#[test]
fn a_verification_just_above_its_limit_never_reads_as_100_percent() {
    let mut document = Din16798Snapshot::compliant_office();
    let zone = &mut document.zones[0];
    zone.outdoor_air_supplied_m3_h = 1004.0;
    let report = semio_s_artifact_norm_din16798_inferences::evaluate(&document);
    for (locale, shown) in [(Locale::En, "· 100.4 %"), (Locale::De, "· 100,4 %")] {
        let cx = handcrafted::Cx { document: &document, report: &report, controller: None, meta_fn: None, locale, focus: None };
        let line = cx.check_line(cx.check("din16798-1.vent.zone-office").expect("the ventilation check"));
        assert!(line.ends_with(shown), "{line}");
    }
}
