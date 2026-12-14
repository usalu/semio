//! 🖐️ The handcrafted workspace of VDI 3805: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, the read-only surface, the command payloads the editor windows emit and every command they raise driven through the event-sourced commands.

use crate::commands::{insert_item, remove_item, set_field};
use crate::handcrafted::{self, Context, Surface};
use crate::unit_tests::context;
use crate::*;
use semio_plugin::{TreeWindows, ViewModel, WindowLayoutNode};
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_app_surface::handcrafted_panels::status_word;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

const PRODUCT: &str = "VLV-50-001";
const CURVE: &str = "curve-kvs";
const FIXTURE: &str = include_str!("🔣️.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn summaries(fixture: &Value) -> Vec<ModeSummary> {
    fixture["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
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

fn window_id(role: &str) -> String {
    format!("norm-vdi3805-{role}")
}

//#region 🔖️Fixture
#[test]
fn the_workspace_agrees_with_the_fixture() {
    assert_eq!(handcrafted::workspace().disagreement(&summaries(&fixture())), None);
}

#[semio_framework_async_macros::async_test]
async fn the_app_definition_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_vdi3805_app();
    let modes: Vec<String> = definition.modes.iter().map(|mode| mode.id.clone()).collect();
    assert_eq!(modes, summaries(&fixture).into_iter().map(|mode| mode.id).collect::<Vec<_>>());
    assert_eq!(definition.default_mode_id, fixture["defaultMode"].as_str().expect("default"));
    let declared: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
    for mode in summaries(&fixture) {
        for role in &mode.windows {
            assert!(declared.contains(&window_id(role)), "window kind of {role} is declared");
        }
    }
    assert_eq!(handcrafted::workspace().app_disagreement(false, &definition.default_mode_id, definition.modes.iter(), &definition.named_layouts), None);
    assert_eq!(definition.named_layouts.len(), 9);
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("vdi3805-")), "no shared dock layout is declared");
}

#[test]
fn every_mode_and_device_holds_its_windows_with_the_signature_first() {
    let fixture = fixture();
    let workspace = handcrafted::workspace();
    for mode in summaries(&fixture) {
        for name in strings(&fixture["devices"]) {
            let mut found = Vec::new();
            kinds_of(&workspace.layout(&mode.id, device(&name)).expect("layout").root, &mut found);
            assert_eq!(found.first(), Some(&window_id(&mode.signature[0])), "{} {name}: the signature window leads", mode.id);
            for role in &mode.signature {
                assert!(found.contains(&window_id(role)), "{} {name} holds {role}", mode.id);
            }
            assert!(found.contains(&window_id("checks")), "{} {name} keeps the checks", mode.id);
        }
    }
}

//#endregion 🔖️Fixture

//#region 🔖️Rendering
async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &Surface::Play.body_key(role), &ViewModel::new(locale, Terminology::Native), app.1.cx()).await.expect("render projection")
}

#[semio_framework_async_macros::async_test]
async fn every_signature_window_speaks_the_vocabulary_of_the_standard_in_english_and_german() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let shown = render_in(&mut app, role, locale).await;
            assert!(!shown.contains("Unknown body"), "{role} renders");
            for word in strings(&window["vocabulary"][key]) {
                assert!(shown.contains(&word), "{role} in {key} names {word}: {shown}");
            }
        }
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_sheet_selector_lists_part_one_and_every_sheet_of_the_registry() {
    let document = Vdi3805Snapshot::default();
    let rows = handcrafted::projection::sheet_rows(&document, Locale::En);
    assert_eq!(rows.len(), semio_s_artifact_norm_vdi3805_model::SHEET_ENTRIES.len());
    assert_eq!((rows.first().map(|row| row.id), rows.last().map(|row| row.id)), (Some(1), Some(100)));
    assert_eq!(rows[0].title, "Part 1 · Fundamentals");
    assert_eq!(handcrafted::projection::sheet_rows(&document, Locale::De)[3].title, "Blatt 4 · Kreiselpumpen");
    let valve = &rows[1];
    assert_eq!((valve.products, valve.first_product.as_deref(), valve.status), (2, Some(PRODUCT), "published"));
    let german = handcrafted::projection::sheet_rows(&document, Locale::De);
    for expected in fixture()["sheetPublications"].as_array().unwrap() {
        let localized = if expected["locale"] == "de" { &german } else { &rows };
        let sheet = expected["sheet"].as_u64().unwrap() as u16;
        let actual = localized.iter().find(|row| row.id == sheet).unwrap();
        assert_eq!(Some(actual.status), expected["status"].as_str(), "sheet {sheet}");
        assert_eq!(actual.edition.as_deref(), expected["edition"].as_str(), "sheet {sheet}");
        assert_eq!(actual.related_draft.as_deref(), expected["draft"].as_str(), "sheet {sheet}");
    }
}

#[semio_framework_async_macros::async_test]
async fn source_record_fields_are_visible_and_editable_in_both_languages() {
    let mut app = context::app_with_registry().await;
    for (locale, title, append) in [(Locale::En, "Source record fields", "Append empty source field"), (Locale::De, "Quelldatensatzfelder", "Leeres Quellfeld anhängen")] {
        let shown = render_in(&mut app, handcrafted::ATTRIBUTES, locale).await;
        assert!(shown.contains(title), "{shown}");
        assert!(shown.contains(append), "{shown}");
        assert!(shown.contains(".records["), "source fields dispatch through the record event: {shown}");
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn every_signature_window_offers_a_text_alternative_and_a_table_twin() {
    let mut app = context::app_with_registry().await;
    for role in [handcrafted::SHEETS, handcrafted::MATRIX] {
        for locale in [Locale::En, Locale::De] {
            let shown = render_in(&mut app, role, locale).await;
            assert!(shown.contains(&format!("{}.text.summary", Surface::Play.body_key(role))), "{role} states itself in words");
            assert!(shown.contains(&format!("{}.table", Surface::Play.body_key(role))), "{role} offers its table twin");
        }
    }
    let curve = render_in(&mut app, handcrafted::CURVE, Locale::En).await;
    assert!(curve.contains(&format!("{}.performance.text", Surface::Play.body_key(handcrafted::CURVE))), "the curve states itself in words: {curve}");
    assert!(curve.contains("table") || curve.contains("Table"), "the curve offers a table twin: {curve}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_status_of_a_variant_is_a_glyph_and_a_word_never_a_colour_alone() {
    let mut app = context::app_with_registry().await;
    let shown = render_in(&mut app, handcrafted::MATRIX, Locale::En).await;
    let report = semio_s_artifact_norm_vdi3805_inferences::evaluate(&app.snapshot().expect("projection"));
    let expected = handcrafted::projection::worst_status(&report, PRODUCT).map_or_else(|| "–".to_owned(), |status| status_word(status, Locale::En));
    assert!(shown.contains(&expected), "the variant states its status as {expected}: {shown}");
    context::close(&mut app);
}
//#endregion 🔖️Rendering

//#region 🔖️Projection
#[test]
fn the_variants_of_a_family_share_the_sheet_and_the_product_group() {
    let document = Vdi3805Snapshot::default();
    let families = handcrafted::projection::families(&document);
    assert_eq!(families.iter().map(|family| (family.sheet, family.group.as_str(), family.members.len())).collect::<Vec<_>>(), vec![(2, "HV", 1), (2, "ACT", 1)]);
    assert_eq!(handcrafted::projection::family_of(&document, PRODUCT).map(|family| family.group), Some("HV".to_owned()));
    let cells = handcrafted::projection::product_cells(&document.catalog.products[0]);
    let kvs = cells.iter().find(|cell| cell.key == "kvsM3S").expect("kvs");
    assert_eq!((kvs.shown(Locale::En), kvs.shown(Locale::De)), ("4.5".to_owned(), "4,5".to_owned()));
    assert_eq!(kvs.shown_label(Locale::En), "kvs [m³/h]");
}

#[test]
fn the_performance_text_names_the_operating_point_and_every_curve() {
    let pump = semio_s_artifact_norm_vdi3805_model::conforming_pump_dataset();
    let product = &pump.catalog.products[0];
    let lines = handcrafted::projection::performance_lines(&pump, product, Locale::De);
    assert!(lines[0].starts_with("Nennbetriebspunkt"), "{lines:?}");
    let document = Vdi3805Snapshot::default();
    let lines = handcrafted::projection::performance_lines(&document, &document.catalog.products[0], Locale::En);
    assert_eq!(lines, vec!["kvs: 4.5 m³/h".to_owned(), "curve-kvs: 2 points, argument 0 … 100 %, value 0 … 4.5 m3/h".to_owned()]);
}
//#endregion 🔖️Projection

//#region 🔖️Commands
async fn set(app: &mut context::NormApp, path: &str, value: &str) {
    context::dispatch(app, Vdi3805Command::SetField(set_field::SetField { path: path.into(), value_json: value.into() })).await;
}

fn product_of(document: &Vdi3805Snapshot, id: &str) -> semio_s_artifact_norm_vdi3805_model::CatalogueProduct {
    document.catalog.products.iter().find(|product| product.id == id).expect("product").clone()
}

#[semio_framework_async_macros::async_test]
async fn the_editor_windows_emit_the_payloads_the_fixture_lists() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let shown = render_in(&mut app, role, Locale::En).await;
        for command in strings(&window["commands"]) {
            assert!(shown.contains(&command), "{role} raises {command}: {shown}");
        }
    }
    let attributes = render_in(&mut app, handcrafted::ATTRIBUTES, Locale::En).await;
    for key in ["dn", "kvsM3S", "pressureClass", "connectionType", "authorityMin", "authorityMax"] {
        assert!(attributes.contains(&format!("catalog.products[id={PRODUCT}].configuration.attributes.{key}")), "the attribute {key} writes its own value path: {attributes}");
    }
    let matrix = render_in(&mut app, handcrafted::MATRIX, Locale::En).await;
    assert!(matrix.contains(&format!("catalog.products[id={PRODUCT}]")) && matrix.contains("catalog.products"), "{matrix}");
    let curve = render_in(&mut app, handcrafted::CURVE, Locale::En).await;
    for index in 0..2 {
        assert!(curve.contains(&format!("curves[id={CURVE}].points[{index}].y")), "point {index} writes its own value path: {curve}");
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_attribute_rows_set_a_number_and_a_text_through_set_field() {
    let mut app = context::app_with_registry().await;
    set(&mut app, &format!("catalog.products[id={PRODUCT}].configuration.attributes.kvsM3S"), "0.0013").await;
    set(&mut app, &format!("catalog.products[id={PRODUCT}].configuration.attributes.pressureClass"), "\"PN25\"").await;
    let after = app.snapshot().expect("projection");
    match product_of(&after, PRODUCT).configuration.attributes {
        semio_s_artifact_norm_vdi3805_model::SheetAttributes::ValveHeating(valve) => assert_eq!((valve.kvs_m3_s, valve.pressure_class.as_str()), (0.0013, "PN25")),
        other => panic!("a heating valve is expected: {other:?}"),
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_variant_matrix_adds_and_removes_a_variant_through_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection").catalog.products.iter().map(|product| product.id.clone()).collect::<Vec<_>>();
    context::dispatch(&mut app, Vdi3805Command::InsertItem(insert_item::InsertItem { path: "catalog.products".into(), index: before.len() as u32, value_json: None })).await;
    let grown = app.snapshot().expect("projection").catalog.products.iter().map(|product| product.id.clone()).collect::<Vec<_>>();
    assert_eq!(grown.len(), before.len() + 1);
    let added = grown.into_iter().find(|id| !before.contains(id)).expect("the new variant");
    context::dispatch(&mut app, Vdi3805Command::RemoveItem(remove_item::RemoveItem { path: format!("catalog.products[id={added}]"), index: 0 })).await;
    let after = app.snapshot().expect("projection").catalog.products.iter().map(|product| product.id.clone()).collect::<Vec<_>>();
    assert_eq!(after, before);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_curve_window_moves_a_point_of_the_characteristic_curve() {
    let mut app = context::app_with_registry().await;
    set(&mut app, &format!("curves[id={CURVE}].points[1].y"), "3.5").await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.curves.get(CURVE).expect("curve").points[1].y, 3.5);
    context::close(&mut app);
}
//#endregion 🔖️Commands

//#region 🔖️ReadOnly
#[semio_framework_async_macros::async_test]
async fn the_read_only_surface_raises_no_document_command_and_keeps_every_window() {
    let mut app = context::app_with_registry().await;
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_vdi3805_inferences::evaluate(&document);
    let picked: Vec<String> = Vec::new();
    for role in handcrafted::SIGNATURE_ROLES {
        for locale in [Locale::En, Locale::De] {
            let windows = TreeWindows::unhosted();
            let node = handcrafted::render(role, &Context { surface: Surface::View, document: &document, report: &report, picked: &picked, locale, windows: &windows }).expect("render");
            let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
            for command in ["setField", "insertItem", "removeItem"] {
                assert!(!shown.contains(command), "the viewer {role} raises no {command}");
            }
            assert!(shown.contains(&Surface::View.body_key(role)), "{role} keys its nodes by the viewer body key");
        }
    }
    context::close(&mut app);
}
//#endregion 🔖️ReadOnly
