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
use semio_ui_locale::Locale;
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
/// 🧵️ The view of a window this test owns: without a window id every test of the process would share one evaluation, which keeps the document of whoever painted first.
fn host_view(role: &str, locale: Locale) -> ViewModel {
    ViewModel { locale, ..semio_s_plugin_norm_app_surface::headless_view(&Surface::Play.body_key(role)) }
}

async fn render_in(app: &mut context::NormApp, role: &str, locale: Locale) -> String {
    render_with(app, role, host_view(role, locale)).await
}

async fn render_with(app: &mut context::NormApp, role: &str, view: ViewModel) -> String {
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &Surface::Play.body_key(role), &view, app.1.cx()).await.expect("render projection")
}

/// 📜️ Renders a window scrolled to `lists`: a paint is bounded, so the host asks for the rows of the lists it shows.
async fn render_scrolled(app: &mut context::NormApp, role: &str, locale: Locale, lists: &[&str]) -> String {
    let body_key = Surface::Play.body_key(role);
    let tree_windows = lists.iter().map(|list| semio_plugin::TreeWindowRequest { body_key: body_key.clone(), node_key: format!("{body_key}.{list}"), open: Some(true), offset: 0, rows: 8 }).collect();
    render_with(app, role, ViewModel { tree_windows, ..host_view(role, locale) }).await
}

/// ⏳️ Repaints until the live evaluation puts `word` on the window, the way the host repaints while an evaluation is pending.
async fn render_until(app: &mut context::NormApp, role: &str, locale: Locale, word: &str) -> String {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let shown = render_in(app, role, locale).await;
        if shown.contains(word) || std::time::Instant::now() > deadline {
            return shown;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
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
async fn extension_fields_are_added_changed_and_removed_in_both_languages() {
    let mut app = context::app_with_registry().await;
    let row = app.snapshot().expect("projection").catalog.product_paths()[0].clone();
    set(&mut app, "catalog.extensions.fields", "\"supplier.region\"").await;
    set(&mut app, "catalog.extensions.fields.supplier.region", "\"DE\"").await;
    set(&mut app, &format!("{row}.records[0].extensions.fields.finish"), "\"nickel\"").await;
    for (locale, words) in [(Locale::En, ["Extension fields", "Remove extension field", "Add extension field by name", "Catalogue · supplier.region"]), (Locale::De, ["Erweiterungsfelder", "Erweiterungsfeld entfernen", "Erweiterungsfeld nach Namen hinzufügen", "Katalog · supplier.region"])] {
        let shown = render_scrolled(&mut app, handcrafted::ATTRIBUTES, locale, &["extensions", "remove-extension", "new-extension"]).await;
        for word in words {
            assert!(shown.contains(word), "{word}: {shown}");
        }
        assert!(shown.contains("catalog.extensions.fields.supplier.region"), "{shown}");
        assert!(shown.contains(&format!("{row}.records[0].extensions.fields.finish")), "{shown}");
    }
    let document = app.snapshot().expect("projection");
    assert_eq!(document.catalog.extensions.fields.get("supplier.region").map(String::as_str), Some("DE"));
    assert_eq!(document.catalog.products[0].records[0].extensions.fields.get("finish").map(String::as_str), Some("nickel"));
    set(&mut app, "catalog.extensions.fields.supplier.region", "null").await;
    assert!(app.snapshot().expect("projection").catalog.extensions.fields.is_empty());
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
    let report = semio_s_artifact_norm_vdi3805_inferences::evaluate(&app.snapshot().expect("projection"));
    let expected = handcrafted::projection::worst_status(&report, PRODUCT).map_or_else(|| "–".to_owned(), |status| status_word(status, Locale::En));
    let shown = render_until(&mut app, handcrafted::MATRIX, Locale::En, &expected).await;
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
    assert_eq!((kvs.stored_label(Locale::En), kvs.stored_label(Locale::De)), ("kvs [m³/s] = 4.5 m³/h".to_owned(), "kvs [m³/s] = 4,5 m³/h".to_owned()));
}

/// 👁️ No window shows a stored code, an attribute key without its name or a decimal sign of the other language; every choice offers its list, and the current one is in it.
#[test]
fn every_attribute_of_every_sheet_is_shown_by_its_name() {
    use handcrafted::projection::{counted, product_cells, Raw};
    let mut choices = std::collections::BTreeSet::new();
    for sheet in [2, 3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60] {
        for product in semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(sheet).catalog.products {
            for cell in product_cells(&product) {
                for locale in [Locale::En, Locale::De] {
                    let label = cell.name(locale).split('`').step_by(2).collect::<String>();
                    assert!(!label.contains('_') || label.contains("Φ_N"), "sheet {sheet}: {label}");
                    let shown = cell.shown(locale);
                    assert!(!(shown.replace(',', ".").parse::<f64>().is_ok() && shown.contains(if locale == Locale::De { '.' } else { ',' })), "sheet {sheet}: {label} {shown}");
                    if let Some((code, name)) = cell.choices().into_iter().find(|(code, _)| cell.raw == Raw::Text((*code).to_owned())) {
                        assert_eq!(shown, name.resolve(&locale));
                        choices.insert((cell.record_key.clone(), code));
                    }
                }
                assert!(cell.choices().is_empty() || choices.iter().any(|(key, _)| *key == cell.record_key), "sheet {sheet}: {}", cell.key);
            }
        }
    }
    assert!(choices.iter().any(|(key, code)| key == "connection_type" && *code == "flange") && choices.iter().any(|(key, _)| key == "fuel_type"), "{choices:?}");
    assert_eq!([0, 1, 2].map(|number| counted(Locale::De, number, ("variant", "variants"), ("Variante", "Varianten"))), ["0 Varianten", "1 Variante", "2 Varianten"]);
}

#[test]
fn the_performance_text_names_the_operating_point_and_every_curve() {
    let pump = semio_s_artifact_norm_vdi3805_model::conforming_pump_dataset();
    let product = &pump.catalog.products[0];
    let lines = handcrafted::projection::performance_lines(&pump, product, Locale::De);
    assert!(lines[0].starts_with("Nennbetriebspunkt"), "{lines:?}");
    let document = Vdi3805Snapshot::default();
    let lines = handcrafted::projection::performance_lines(&document, &document.catalog.products[0], Locale::En);
    assert_eq!(lines, vec!["kvs: 4.5 m³/h".to_owned(), "curve-kvs: 2 points, argument 0 … 100 %, value 0 … 4.5 m³/h".to_owned()]);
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

/// 🔀️ The attribute kind follows from the sheet: no picker offers another one, and after a change of the sheet one action reads the attributes again.
#[semio_framework_async_macros::async_test]
async fn the_attributes_of_another_sheet_are_read_again_by_one_action() {
    let mut app = context::app_with_registry().await;
    let kind = format!("catalog.products[id={PRODUCT}].configuration.attributes.kind");
    let labels = [(Locale::En, "Read attributes from the native records"), (Locale::De, "Attribute aus den nativen Datensätzen lesen")];
    for (locale, label) in labels {
        assert!(!render_in(&mut app, handcrafted::ATTRIBUTES, locale).await.contains(label), "a fitting kind needs no action");
    }
    set(&mut app, &format!("catalog.products[id={PRODUCT}].sheet"), "6").await;
    for (locale, label) in labels {
        let shown = render_in(&mut app, handcrafted::ATTRIBUTES, locale).await;
        assert!(shown.contains(label) && shown.contains(&kind) && shown.contains("radiator"), "{shown}");
    }
    set(&mut app, &kind, "\"radiator\"").await;
    assert_eq!(product_of(&app.snapshot().expect("projection"), PRODUCT).configuration.attributes.kind(), "radiator");
    for (locale, label) in labels {
        assert!(!render_in(&mut app, handcrafted::ATTRIBUTES, locale).await.contains(label), "the action goes once the kind fits");
    }
    context::close(&mut app);
}

#[test]
fn the_attribute_kind_is_shown_with_its_label_and_offers_no_choice() {
    use crate::field_meta::vdi3805_field_meta;
    let attributes = format!("catalog.products[id={PRODUCT}].configuration.attributes");
    let kind = vdi3805_field_meta(&format!("{attributes}.kind")).expect("kind");
    assert!(kind.read_only);
    assert_eq!((kind.label(Locale::En), kind.label(Locale::De)), ("Attribute kind", "Attributart"));
    let choices = kind.choices().expect("labels of the kinds");
    for attributes in std::iter::once(semio_s_artifact_norm_vdi3805_model::conforming_valve_dataset()).chain([3, 4, 6, 7].map(semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset)).flat_map(|document| document.catalog.products).map(|product| product.configuration.attributes) {
        assert!(choices.iter().any(|choice| choice.value == attributes.kind() && !choice.label_en.is_empty() && !choice.label_de.is_empty()), "{}", attributes.kind());
    }
    assert!(vdi3805_field_meta(&format!("{attributes}.unlisted")).and_then(|field| field.choices()).is_none(), "a field without its own entry inherits no picker");
}

#[semio_framework_async_macros::async_test]
async fn the_sheet_selector_sets_and_clears_the_edition_of_the_selected_sheet() {
    use semio_s_artifact_norm_vdi3805_model::EditionProfileChoice;
    let mut app = context::app_with_registry().await;
    for (token, choice) in [("legacy", Some(EditionProfileChoice::Legacy)), ("", None), ("current", Some(EditionProfileChoice::Current))] {
        set(&mut app, "editionProfile.2", &format!("\"{token}\"")).await;
        assert_eq!(app.snapshot().expect("projection").edition_profile.get("2").copied(), choice);
        for (locale, heading) in [(Locale::En, "Edition profile"), (Locale::De, "Ausgabenprofil")] {
            let shown = render_in(&mut app, handcrafted::SHEETS, locale).await;
            assert!(shown.contains(heading) && shown.contains("editionProfile.2"), "{shown}");
            assert_eq!(shown.contains(".edition.clear"), choice.is_some(), "{shown}");
        }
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
    let product = app.snapshot().expect("projection").catalog.products.into_iter().find(|product| product.id == added).expect("added product");
    assert_eq!(product.identity.article_number, added);
    context::dispatch(&mut app, Vdi3805Command::RemoveItem(remove_item::RemoveItem { path: format!("catalog.products[id={added}]"), index: 0 })).await;
    let after = app.snapshot().expect("projection").catalog.products.iter().map(|product| product.id.clone()).collect::<Vec<_>>();
    assert_eq!(after, before);
    context::close(&mut app);
}

/// ➕️ The action of an empty sheet adds a product of that sheet with the attributes the sheet lists.
#[semio_framework_async_macros::async_test]
async fn a_product_is_added_to_the_selected_sheet() {
    let mut app = context::app_with_registry().await;
    let held = app.snapshot().expect("projection").catalog.products.len();
    context::dispatch(&mut app, Vdi3805Command::InsertItem(insert_item::InsertItem { path: "catalog.products".into(), index: held as u32, value_json: Some("{\"sheet\":4}".into()) })).await;
    let document = app.snapshot().expect("projection");
    let added = document.catalog.products.last().expect("the added product");
    assert_eq!((document.catalog.products.len(), added.sheet.0, added.configuration.attributes.kind()), (held + 1, 4, "pumpHeating"));
    assert_eq!(handcrafted::projection::sheet_rows(&document, Locale::En)[3].first_product.as_ref(), Some(&added.id));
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
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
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

//#region 🔖️WindowSize
/// 📚️ The products of every sheet with an example, a pump with twelve curves, a pump with one curve of 60 points, and a valve with 60 more records, extension fields and variants: longer than any window shows at once.
fn richest() -> Vdi3805Snapshot {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, conforming_pump_dataset, CurvePoint, SheetAttributes};
    let mut document = Vdi3805Snapshot::default();
    for source in [3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60].map(conforming_blatt_dataset) {
        document.catalog.products.extend(source.catalog.products);
    }
    let pump = conforming_pump_dataset();
    let (row, curve) = (pump.catalog.products[0].clone(), pump.curves.get("curve-qh").expect("curve").clone());
    let named = |id: &str, curves: Vec<String>| {
        let mut row = row.clone();
        row.id = id.into();
        if let SheetAttributes::PumpHeating(attributes) = &mut row.configuration.attributes {
            attributes.qh_curve_ref = curves.first().cloned();
        }
        row.configuration.function_refs = curves;
        row
    };
    let many: Vec<String> = (1..=12).map(|number| format!("qh-{number}")).collect();
    for id in many.iter().map(String::as_str).chain(["curve-qh", "qh-long"]) {
        let mut held = curve.clone();
        held.id = id.into();
        if id == "qh-long" {
            held.points = (0..60).map(|index| CurvePoint { x: f64::from(index), y: 80.0 - f64::from(index) }).collect();
        }
        document.curves.cold_insert(id.into(), held);
    }
    document.catalog.products.extend([named("PMP-MANY", many), named("PMP-LONG", vec!["qh-long".into()])]);
    let (variant, record) = (document.catalog.products[0].clone(), document.catalog.products[0].records[0].clone());
    for index in 0..60 {
        let mut variant = variant.clone();
        variant.id = format!("VLV-{index}");
        document.catalog.products.push(variant);
        document.catalog.products[0].records.push(record.clone());
        document.catalog.products[0].extensions.fields.cold_insert(format!("supplier-{index}"), "value".into());
    }
    document
}

fn node_count(node: &semio_plugin::BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 📑️ Every section of a window that arrives in parts, with the number of all its rows.
fn totals(node: &semio_plugin::BuiltNode, found: &mut std::collections::BTreeMap<String, u32>) {
    if let semio_plugin::Component::TreeSection(props) = &node.component {
        found.extend(props.window.as_ref().map(|window| (node.key.as_str().to_owned(), window.total)));
    }
    node.children.iter().for_each(|child| totals(child, found));
}

/// 📏️ Whatever the height of the view, with the sections as they open and with all of them open, every window of editor and viewer stays within the 128 nodes of a surface (its root and wrapper included) and still states how many rows it has.
#[test]
fn every_window_is_drawn_at_every_viewport_height() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let demo = semio_s_artifact_norm_vdi3805_io::text::snapshot::decode_vdi3805_dsl(semio_s_artifact_norm_vdi3805_examples::demo::PRIMARY_TEXT).expect("demo");
    let empty_sheet = semio_os_kernel::wire::encode_scoped_identity(&[handcrafted::projection::SHEET, &handcrafted::projection::sheet_id(11)]).expect("address");
    let mut wrong = Vec::new();
    for (name, document, picks) in [("demo", demo, vec![None, Some(empty_sheet.clone())]), ("richest", richest(), vec![None, Some(empty_sheet), Some("PMP-50".to_owned()), Some("PMP-MANY".to_owned()), Some("PMP-LONG".to_owned()), Some("HP-12".to_owned())])] {
        let report = semio_s_artifact_norm_vdi3805_inferences::evaluate(&document);
        for picked in picks.into_iter().map(|pick| pick.into_iter().collect::<Vec<_>>()) {
            let shown = handcrafted::projection::focus(&document, &picked).product.and_then(|id| handcrafted::projection::product(&document, &id));
            for (role, surface) in handcrafted::SIGNATURE_ROLES.into_iter().flat_map(|role| [(role, Surface::Play), (role, Surface::View)]) {
                let body_key = surface.body_key(role);
                let stated = match (role, shown) {
                    (handcrafted::SHEETS, _) => Some(("list", semio_s_artifact_norm_vdi3805_model::SHEET_ENTRIES.len())),
                    (handcrafted::ATTRIBUTES, Some(product)) => Some(("records", product.records.iter().map(|record| record.fields.len().saturating_sub(usize::from(!surface.editable()))).sum())),
                    (handcrafted::MATRIX, Some(product)) => handcrafted::projection::family_of(&document, &product.id).map(|family| ("matrix", family.members.len())),
                    _ => None,
                };
                for locale in [Locale::En, Locale::De] {
                    let mut known = std::collections::BTreeMap::new();
                    for rows in [40, 100, 200] {
                        let mut view = ViewModel { tree_viewport_rows: Some(rows), ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
                        for state in ["as it opens", "all open"] {
                            let tree = handcrafted::render(role, &Context { surface, document: &document, report: &report, picked: &picked, locale, windows: &TreeWindows::for_body(&view, &body_key) }).expect("window");
                            let (count, mut found) = (node_count(&tree), std::collections::BTreeMap::new());
                            totals(&tree, &mut found);
                            semio_plugin::retire_unplaced(tree);
                            view.tree_windows = found.keys().map(|key| semio_plugin::TreeWindowRequest { body_key: body_key.clone(), node_key: key.clone(), open: Some(true), offset: 0, rows }).collect();
                            let named = stated.is_none_or(|(section, total)| found.get(&format!("{body_key}.{section}")).is_some_and(|held| *held as usize == total));
                            let kept = found.iter().all(|(key, total)| *known.entry(key.clone()).or_insert(*total) == *total);
                            if count + 2 > 128 || !named || !kept {
                                wrong.push(format!("{name} {picked:?} {surface:?} {role} {locale:?} at {rows} rows, {state}: {count} nodes, {stated:?}, {found:?}"));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
//#endregion 🔖️WindowSize

/// 🔬️ Every stored number and the field path it is edited at, with list rows and map keys as the wildcard.
fn stored_numbers(path: &str, value: &semio_framework_value::DslValue, out: &mut Vec<(String, f64)>) {
    use semio_framework_value::DslValue;
    match value {
        DslValue::Object(fields) => {
            let keyed = matches!(path, "geometry" | "curves");
            fields.iter().for_each(|(key, child)| stored_numbers(&if path.is_empty() { key.clone() } else if keyed { format!("{path}[]") } else { format!("{path}.{key}") }, child, out));
        }
        DslValue::Array(rows) => rows.iter().for_each(|row| stored_numbers(&format!("{path}[]"), row, out)),
        DslValue::Number(number) => out.push((path.to_owned(), number.as_f64())),
        _ => {}
    }
}

#[test]
fn no_number_of_an_example_is_shown_with_a_visible_rounding_error() {
    use semio_framework_value::ToValue;
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, conforming_valve_dataset};
    let documents = std::iter::once(conforming_valve_dataset()).chain([3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60].map(conforming_blatt_dataset));
    for document in documents {
        let mut numbers = Vec::new();
        stored_numbers("", &document.to_value(), &mut numbers);
        assert!(!numbers.is_empty());
        for (path, stored) in numbers {
            let precision = usize::from(crate::field_meta::vdi3805_field_meta(&path).expect("field").precision);
            let shown: f64 = format!("{stored:.precision$}").parse().expect("number");
            assert!((shown - stored).abs() <= 1e-3 * stored.abs(), "{path}: {stored} is shown as {shown}");
        }
    }
}
