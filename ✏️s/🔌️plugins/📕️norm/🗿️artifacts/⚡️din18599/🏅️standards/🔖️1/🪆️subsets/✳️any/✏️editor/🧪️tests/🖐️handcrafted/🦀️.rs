//! 🖐️ The handcrafted workspace of DIN V 18599: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, and every command they raise driven through the real app.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_plugin::{WindowLayoutNode, ViewModel};
use semio_s_artifact_norm_din18599_editor::commands::{apply_remedy, insert_item, remove_item, set_field};
use semio_s_artifact_norm_din18599_editor::handcrafted::{self, zone_path};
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
    let definition = create_din18599_app();
    let modes: Vec<String> = definition.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(modes, summaries(&fixture["editor"]).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture["editor"]) {
        for role in &mode.windows {
            assert!(declared.contains(&handcrafted::workspace(true).window_id(role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(handcrafted::workspace(true).app_disagreement(false, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.named_layouts.len(), 9);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("din18599-")), "no shared dock layout is declared");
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
async fn every_signature_window_offers_a_text_alternative_and_status_that_does_not_rely_on_colour() {
    let mut app = context::app_with_registry().await;
    let checks = context::render_settled(&mut app, semio_s_artifact_norm_din18599_editor::windows::standard::standard().body_key(semio_s_plugin_norm_app_surface::StandardWindow::Checks, false)).await;
    assert!(!context::is_pending(&checks), "the evaluation settles: {checks}");
    let zone_tree = render_in(&mut app, handcrafted::ZONE_TREE, Locale::En).await;
    assert!(zone_tree.contains("zone-tree.alternative.text"), "the zone tree states itself in words");
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din18599_checks::evaluate_document(&document);
    let statuses: Vec<_> = report.checks.iter().filter(|check| check.subject.entity_id == document.zones[0].id).map(|check| check.status).collect();
    assert!(!statuses.is_empty(), "the zone carries verifications");
    let words = |locale| statuses.iter().map(|status| semio_s_plugin_norm_app_surface::handcrafted_panels::status_word(*status, locale)).collect::<Vec<_>>();
    let shown_de = render_in(&mut app, handcrafted::ZONE_TREE, Locale::De).await;
    assert!(words(Locale::En).iter().any(|word| zone_tree.contains(&format!("{word} · "))), "a verification is a glyph and a word");
    assert!(words(Locale::De).iter().any(|word| shown_de.contains(&format!("{word} · "))), "eine Prüfung ist ein Zeichen und ein Wort");
    let balance_en = render_in(&mut app, handcrafted::MONTHLY_BALANCE, Locale::En).await;
    let balance_de = render_in(&mut app, handcrafted::MONTHLY_BALANCE, Locale::De).await;
    assert!(balance_en.contains(".month-12"), "the table twin lists all twelve months");
    assert!(balance_en.contains("Transparent-area basis for solar gains") && balance_en.contains("gross element area"));
    assert!(balance_de.contains("Transparente Fläche für solare Wärmegewinne") && balance_de.contains("gesamte Bauteilfläche"));
    assert!(render_in(&mut app, handcrafted::SYSTEM_CHAIN, Locale::De).await.contains("system-chain.alternative.text"));
    assert!(render_in(&mut app, handcrafted::ENERGY_FLOW, Locale::De).await.contains("energy-flow.alternative.text"));
    context::close(&mut app);
}

#[test]
fn the_zone_tree_marks_the_zone_whose_encoded_address_the_app_sends() {
    use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
    let document = Din18599Snapshot::default();
    let report = semio_s_artifact_norm_din18599_checks::evaluate_document(&document);
    let shown = |picked: &[String]| {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let ctx = handcrafted::Ctx { document: &document, report: &report, locale: Locale::En, editor: true, picked };
        let built = handcrafted::render(true, &semio_s_plugin_norm_app_surface::blocks::body_key(handcrafted::VARIANT, false, handcrafted::ZONE_TREE), &ctx, &ViewModel::new(Locale::En, Terminology::Native)).expect("signature body").expect("editor assembly");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(built)).expect("json")
    };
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

#[semio_framework_async_macros::async_test]
async fn the_zone_tree_shows_every_check_of_a_zone_with_the_governing_one_first() {
    let fixture = &fixture()["zoneChecks"];
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    for edit in fixture["edits"].as_array().expect("edits") {
        context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: zone_path(&zone, edit["field"].as_str().expect("field")), value_json: edit["value"].to_string() })).await;
    }
    let report = semio_s_artifact_norm_din18599_checks::evaluate_document(&app.snapshot().expect("projection"));
    let checks: Vec<_> = report.checks.iter().filter(|check| check.subject.entity_id == zone).collect();
    assert_eq!(checks.len() as u64, fixture["count"].as_u64().expect("count"), "{:?}", checks.iter().map(|check| &check.id).collect::<Vec<_>>());
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let shown = render_in(&mut app, handcrafted::ZONE_TREE, locale).await;
        let row = |index: usize| shown.contains(&format!("zone-tree.{zone}.check-{index}"));
        assert!((0..checks.len()).all(row) && !row(checks.len()), "one row per check in {key}");
        let place = |title: &str| shown.find(&format!(" · {title}")).unwrap_or_else(|| panic!("{key} shows {title}"));
        let governing = fixture["governing"][key].as_str().expect("governing");
        for check in &checks {
            assert!(place(governing) <= place(&check.title.resolve(&locale)), "{governing} leads in {key}");
        }
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_editor_windows_raise_the_commands_the_fixture_lists() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    assert_eq!(app.snapshot().expect("projection").zones.len(), 1);
    assert!(!render_in(&mut app, handcrafted::ZONE_TREE, Locale::En).await.contains("removeItem"), "the last zone cannot be removed");
    context::dispatch(&mut app, Din18599Command::InsertItem(insert_item::InsertItem { path: "zones".into(), index: 1, value_json: None })).await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let shown = render_in(&mut app, role, Locale::En).await;
        for command in strings(&window["commands"]).into_iter().filter(|command| command != "applyRemedy") {
            assert!(shown.contains(&command), "{role} raises {command}");
        }
    }
    context::close(&mut app);
}
#[semio_framework_async_macros::async_test]
async fn transparent_area_ratio_is_optional_editable_and_clearable() {
    let mut app = context::app_with_registry().await;
    let fixture = fixture();
    let element = app.snapshot().expect("projection").elements[0].clone();
    let path = format!("elements[id={}].transparentAreaRatio", element.id);
    for (json, expected) in [("null", None), ("0", Some(0.0)), ("0.4", Some(0.4)), ("null", None)] {
        context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: path.clone(), value_json: json.into() })).await;
        assert_eq!(app.snapshot().expect("projection").elements.iter().find(|row| row.id == element.id).unwrap().transparent_area_ratio, expected);
        let shown = render_in(&mut app, handcrafted::ZONE_TREE, Locale::En).await;
        assert!(shown.contains(fixture["transparentRatio"]["en"].as_str().unwrap()));
        assert!(shown.contains(&path));
        if expected.is_none() {
            assert!(shown.contains(fixture["transparentRatio"]["unsetEn"].as_str().unwrap()));
        }
        let action = if expected.is_some() { "clearEn" } else { "setEn" };
        assert!(shown.contains(fixture["transparentRatio"][action].as_str().unwrap()));
    }
    let de = render_in(&mut app, handcrafted::ZONE_TREE, Locale::De).await;
    assert!(de.contains(fixture["transparentRatio"]["de"].as_str().unwrap()));
    context::close(&mut app);
}

//#endregion 🔖️Rendering

//#region 🔖️Commands
#[semio_framework_async_macros::async_test]
async fn the_zone_tree_edits_a_zone_through_set_field_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: zone_path(&zone, "usageProfile"), value_json: "\"Office\"".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].usage_profile, semio_s_artifact_norm_din18599_model::UsageProfile::Office);
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: zone_path(&zone, "areaM2"), value_json: "150".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].area_m2, 150.0);
    context::dispatch(&mut app, Din18599Command::InsertItem(insert_item::InsertItem { path: "zones".into(), index: 1, value_json: None })).await;
    assert_eq!(app.snapshot().expect("projection").zones.len(), 2);
    let added = app.snapshot().expect("projection").zones[1].id.clone();
    context::dispatch(&mut app, Din18599Command::RemoveItem(remove_item::RemoveItem { path: "zones".into(), index: 1 })).await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.zones.len(), 1);
    assert!(after.zones.iter().all(|zone| zone.id != added));
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_returns_a_deleted_zone_with_its_components_and_statements() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, Din18599Command::InsertItem(insert_item::InsertItem { path: "zones".into(), index: 0, value_json: None })).await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    for (path, value) in [("elements[id=wall-e].zoneId".to_owned(), format!("\"{zone}\"")), ("elements[id=roof].zoneId".to_owned(), format!("\"{zone}\"")), ("elements[id=win-n].zoneId".to_owned(), format!("\"{zone}\"")), (zone_path(&zone, "occupants"), "0".to_owned()), (zone_path(&zone, "lightingPowerWM2"), "0".to_owned()), (zone_path(&zone, "occupants.statedZero"), "\"Plan H-3\"".to_owned()), (zone_path(&zone, "lightingPowerWM2.statedZero"), "\"Plan H-3\"".to_owned())] {
        context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path, value_json: value })).await;
    }
    let before = app.snapshot().expect("projection");
    assert_eq!(before.stated().len(), 2);
    context::dispatch(&mut app, Din18599Command::RemoveItem(remove_item::RemoveItem { path: "zones".into(), index: 0 })).await;
    let after = app.snapshot().expect("projection");
    assert_eq!((after.zones.len(), after.elements.len(), after.stated().len()), (before.zones.len() - 1, before.elements.len() - 3, 0));
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), before, "one undo returns every row to its place");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_typed_month_of_the_climate_is_one_edit_and_one_undo() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "climate.thetaEC[3]".into(), value_json: "7.5".into() })).await;
    let after = app.snapshot().expect("projection");
    assert_eq!((after.climate.theta_e_c[3], &after.climate.g_h_w_m2), (7.5, &before.climate.g_h_w_m2));
    assert_eq!(after.climate_table, semio_s_artifact_norm_din18599_model::din18599_climate_table_child(&after.climate));
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), before, "one undo takes the month back");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_balance_and_chain_windows_write_setpoints_efficiencies_and_carriers_through_set_field() {
    let mut app = context::app_with_registry().await;
    let zone = app.snapshot().expect("projection").zones[0].id.clone();
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: zone_path(&zone, "thetaIHeatC"), value_json: "21".into() })).await;
    assert_eq!(app.snapshot().expect("projection").zones[0].theta_i_heat_c, 21.0);
    for (path, value) in [("heating.generationEfficiency", "0.9"), ("heating.storageEfficiency", "0.95"), ("heating.distributionEfficiency", "0.9"), ("heating.transferEfficiency", "0.93")] {
        context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: path.into(), value_json: value.into() })).await;
    }
    let heating = app.snapshot().expect("projection").heating;
    assert_eq!((heating.generation_efficiency, heating.storage_efficiency, heating.distribution_efficiency, heating.transfer_efficiency), (0.9, 0.95, 0.9, 0.93));
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "heating.energyCarrier".into(), value_json: "\"electricity\"".into() })).await;
    assert_eq!(app.snapshot().expect("projection").heating.energy_carrier, "electricity");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_failing_primary_energy_check_offers_its_remedy_in_the_chain_and_apply_remedy_edits_the_document() {
    let mut app = context::app_with_registry().await;
    for (path, value) in [("elements[id=win-s].transparentAreaRatio", "0.7"), ("elements[id=win-n].transparentAreaRatio", "0.7"), ("heating.energyCarrier", "\"heating_oil\""), ("heating.generationEfficiency", "0.4")] {
        context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: path.into(), value_json: value.into() })).await;
    }
    let shown = render_in(&mut app, handcrafted::SYSTEM_CHAIN, Locale::En).await;
    assert!(shown.contains("system-chain.check.remedy-0.option-0") && shown.contains(r#""activation":"setField","args":{"path":"heating.energyCarrier","value":"biomass"}"#), "the failing verification offers each carrier of its remedy: {shown}");
    let snapshot = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_din18599_checks::evaluate_document(&snapshot);
    let check = report.checks.iter().find(|check| check.id == "din18599.geg.qp").expect("primary energy check");
    context::dispatch(&mut app, Din18599Command::ApplyRemedy(apply_remedy::ApplyRemedy { check_id: check.id.clone(), remedy_index: 0 })).await;
    let remedied = app.snapshot().expect("projection");
    assert_ne!(remedied, snapshot, "the remedy applies a document edit");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), snapshot, "one undo takes the remedy back");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "heating.energyCarrier".into(), value_json: "\"biomass\"".into() })).await;
    assert_eq!(app.snapshot().expect("projection"), remedied, "the chip of the first carrier writes what the remedy writes");
    context::close(&mut app);
}
//#endregion 🔖️Commands
