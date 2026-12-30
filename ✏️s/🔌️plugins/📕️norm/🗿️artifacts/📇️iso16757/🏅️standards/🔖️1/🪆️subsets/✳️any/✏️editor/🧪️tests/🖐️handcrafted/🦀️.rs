//! 🖐️ The handcrafted workspace of ISO 16757: the app definition against the language-agnostic fixture `🔣️.json`, the layout of every mode and device, the signature windows rendered in English and German, the read-only surface, and every command the editor windows raise driven through the event-sourced commands.

use crate::commands::{insert_item, remove_item, set_field};
use crate::handcrafted::{self, Context, Surface};
use crate::unit_tests::context;
use crate::*;
use semio_plugin::{TreeWindows, ViewModel, WindowLayoutNode};
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_ui_locale::{Locale, Terminology};
use serde_json::Value;

const PRODUCT: &str = "product-cv";
const OBJECT: &str = "geom-valve-50";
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
    format!("norm-iso16757-{role}")
}

//#region 🔖️Fixture
#[test]
fn the_workspace_agrees_with_the_fixture() {
    assert_eq!(handcrafted::workspace().disagreement(&summaries(&fixture())), None);
}

#[semio_framework_async_macros::async_test]
async fn the_app_definition_declares_the_fixture_modes_windows_and_layouts() {
    let fixture = fixture();
    let definition = create_iso16757_app();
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
    assert!(definition.named_layouts.iter().all(|layout| layout.id.starts_with("iso16757-")), "no shared dock layout is declared");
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
async fn every_signature_window_offers_a_text_alternative_and_a_table_twin() {
    let mut app = context::app_with_registry().await;
    for role in [handcrafted::CLASSES, handcrafted::GEOMETRY, handcrafted::PORTS] {
        for locale in [Locale::En, Locale::De] {
            let shown = render_in(&mut app, role, locale).await;
            assert!(shown.contains(&format!("{}.text.summary", Surface::Play.body_key(role))), "{role} states itself in words");
            assert!(shown.contains(&format!("{}.table", Surface::Play.body_key(role))), "{role} offers its table twin");
        }
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_editor_windows_raise_the_commands_the_fixture_lists() {
    let fixture = fixture();
    let mut app = context::app_with_registry().await;
    for window in fixture["signatureWindows"].as_array().expect("windows") {
        let role = window["role"].as_str().expect("role");
        let shown = render_in(&mut app, role, Locale::En).await;
        for command in strings(&window["commands"]).into_iter().filter(|command| command != "removeItem") {
            assert!(shown.contains(&command), "{role} raises {command}: {shown}");
        }
    }
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_read_only_surface_raises_no_document_command_and_keeps_every_window() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut app = context::app_with_registry().await;
    let document = app.snapshot().expect("projection");
    let report = semio_s_artifact_norm_iso16757_inferences::evaluate(&document);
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

#[semio_framework_async_macros::async_test]
async fn the_symbolic_preview_is_a_second_diagram_of_the_same_object() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut app = context::app_with_registry().await;
    let mut document = app.snapshot().expect("projection");
    let object = document.geometry.objects.get_mut(OBJECT).expect("object");
    object.symbolic = object.shape.clone();
    object.parameter_bindings.cold_clear();
    let report = semio_s_artifact_norm_iso16757_inferences::evaluate(&document);
    let detailed = semio_s_artifact_norm_iso16757_scene::diagrams::preview(&document, &report, OBJECT, false).expect("detailed preview");
    let symbolic = semio_s_artifact_norm_iso16757_scene::diagrams::preview(&document, &report, OBJECT, true).expect("symbolic preview");
    assert_ne!(detailed.id, symbolic.id);
    let picked = vec![PRODUCT.to_owned()];
    for (locale, title, explanation) in [
        (Locale::En, "Symbolic geometry on the XY plane", "The represented symbol extends outside the XY plane."),
        (Locale::De, "Symbolgeometrie in der XY-Ebene", "Das dargestellte Symbol ragt aus der XY-Ebene."),
    ] {
        let windows = TreeWindows::unhosted();
        let context = Context { surface: Surface::Play, document: &document, report: &report, picked: &picked, locale, windows: &windows };
        let node = handcrafted::render(handcrafted::GEOMETRY, &context).expect("geometry window");
        let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("geometry projection");
        assert!(shown.contains(title) && shown.contains(explanation));
        assert!(shown.contains(&format!("geometry.objects.{OBJECT}.symbolic.parameters.depth")));
    }
    context::close(&mut app);
}
//#endregion 🔖️Rendering

//#region 🔖️Commands
async fn set(app: &mut context::NormApp, path: &str, value: &str) {
    context::dispatch(app, Iso16757Command::SetField(set_field::SetField { path: path.into(), value_json: value.into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn the_catalogue_edits_manufacturer_identity() {
    let mut app = context::app_with_registry().await;
    let shown = render_in(&mut app, handcrafted::CLASSES, Locale::En).await;
    assert!(shown.contains("catalogue.manufacturer.id"));
    assert!(shown.contains("catalogue.manufacturer.names.preferred.text"));
    set(&mut app, "catalogue.manufacturer.id", "\"mfg-new\"").await;
    set(&mut app, "catalogue.manufacturer.names.preferred.text", "\"New Manufacturer\"").await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.catalogue.manufacturer.id, "mfg-new");
    assert_eq!(after.catalogue.manufacturer.names.preferred.text, "New Manufacturer");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_class_hierarchy_renames_a_product_and_selects_a_class_through_set_field() {
    let mut app = context::app_with_registry().await;
    set(&mut app, &format!("catalogue.products[id={PRODUCT}].names.preferred.text"), "\"Renamed valve\"").await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.catalogue.products.iter().find(|product| product.id == PRODUCT).expect("product").names.preferred.text, "Renamed valve");
    set(&mut app, &format!("catalogue.products[id={PRODUCT}].names.alternatives[0].text"), "\"Umbenanntes Ventil\"").await;
    for role in [handcrafted::CLASSES, handcrafted::SHEET] {
        let shown = render_in(&mut app, role, Locale::De).await;
        assert!(shown.contains("Umbenanntes Ventil") && shown.contains("names.alternatives[0].text"), "{role}: {shown}");
        assert!(!shown.contains(&format!("{}.edit.use-class", Surface::Play.body_key(role))) && !shown.contains(".selection.use-"), "{role} offers a selection that already holds");
    }
    set(&mut app, "selection.classId", "\"class-valve\"").await;
    assert_eq!(app.snapshot().expect("projection").selection.class_id.as_str(), "class-valve");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_class_hierarchy_adds_and_removes_a_product_class_through_insert_item_and_remove_item() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection").catalogue.product_classes.iter().map(|class| class.id.clone()).collect::<Vec<_>>();
    context::dispatch(&mut app, Iso16757Command::InsertItem(insert_item::InsertItem { path: "catalogue.productClasses".into(), index: before.len() as u32, value_json: None })).await;
    let grown = app.snapshot().expect("projection").catalogue.product_classes.iter().map(|class| class.id.clone()).collect::<Vec<_>>();
    assert_eq!(grown.len(), before.len() + 1);
    let added = grown.into_iter().find(|id| !before.contains(id)).expect("the new class");
    context::dispatch(&mut app, Iso16757Command::RemoveItem(remove_item::RemoveItem { path: format!("catalogue.productClasses[id={added}]"), index: 0 })).await;
    let after = app.snapshot().expect("projection").catalogue.product_classes.iter().map(|class| class.id.clone()).collect::<Vec<_>>();
    assert_eq!(after, before);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_geometry_window_resizes_the_body_and_the_ports_window_moves_a_port() {
    let mut app = context::app_with_registry().await;
    set(&mut app, &format!("geometry.objects.{OBJECT}.shape.parameters.width"), "0.3").await;
    set(&mut app, &format!("geometry.objects.{OBJECT}.ports[id=port-in].position[1]"), "0.2").await;
    let after = app.snapshot().expect("projection");
    let object = after.geometry.objects.get(OBJECT).expect("object");
    assert_eq!(object.ports.iter().find(|port| port.id == "port-in").expect("port").position[1], 0.2);
    match object.shape.as_ref().expect("shape") {
        semio_s_artifact_norm_iso16757_model::part_2::GeometryNode::Primitive { parameters, .. } => assert_eq!(parameters.get("width").copied(), Some(0.3)),
        other => panic!("a primitive body is expected: {other:?}"),
    }
    context::close(&mut app);
}
//#endregion 🔖️Commands

#[semio_framework_async_macros::async_test]
async fn the_ports_window_edits_each_direction_component() {
    let fixture: Value = serde_json::from_str(include_str!("port-direction.json")).unwrap();
    let object = fixture["geometry"].as_str().unwrap();
    let port = fixture["port"].as_str().unwrap();
    let mut app = context::app_with_registry().await;
    for (locale, title) in [(Locale::En, "Direction"), (Locale::De, "Richtung")] {
        let shown = render_in(&mut app, handcrafted::PORTS, locale).await;
        for component in fixture["directions"].as_array().unwrap() {
            let axis = component["axis"].as_str().unwrap();
            assert!(shown.contains(&format!("direction.{axis}")), "{shown}");
            assert!(shown.contains(&format!("{title} {axis}")), "{shown}");
        }
    }
    for component in fixture["directions"].as_array().unwrap() {
        let index = component["index"].as_u64().unwrap() as usize;
        let value = component["value"].as_f64().unwrap();
        set(&mut app, &format!("geometry.objects.{object}.ports[id={port}].direction[{index}]"), &value.to_string()).await;
    }
    let document = app.snapshot().unwrap();
    let direction = document.geometry.objects.get(object).unwrap().ports.iter().find(|item| item.id == port).unwrap().direction;
    for component in fixture["directions"].as_array().unwrap() {
        assert_eq!(direction[component["index"].as_u64().unwrap() as usize], component["value"].as_f64().unwrap());
    }
    context::close(&mut app);
}

/// 📦️ `shown` followed by the texts of its packed scene documents: the settings of a draft editor travel as bytes.
fn unpacked(shown: &str) -> String {
    shown.split("\"bytes\":[").skip(1).fold(shown.to_owned(), |text, rest| {
        let bytes: Vec<u8> = rest.split(']').next().unwrap_or_default().split(',').filter_map(|byte| byte.parse().ok()).collect();
        text + &String::from_utf8_lossy(&bytes)
    })
}

#[semio_framework_async_macros::async_test]
async fn symbolic_geometry_draft_imports_and_removes_a_symbol() {
    let mut app = context::app_with_registry().await;
    for (locale, title) in [(Locale::En, "Save symbolic geometry"), (Locale::De, "Symbolgeometrie speichern")] {
        let shown = unpacked(&render_in(&mut app, handcrafted::GEOMETRY, locale).await);
        assert!(shown.contains(title), "{shown}");
        assert!(shown.contains("symbolicDraft"), "{shown}");
    }
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../📐️symbolic-draft/cases.json")).unwrap();
    let path = format!("geometry.objects.{OBJECT}.symbolicDraft");
    let body_before = app.snapshot().unwrap().geometry.objects.get(OBJECT).unwrap().shape.clone();
    set(&mut app, &path, &cases[0]["value"].to_string()).await;
    let changed = app.snapshot().unwrap();
    let object = changed.geometry.objects.get(OBJECT).unwrap();
    assert!(object.symbolic.is_some());
    assert_eq!(object.shape, body_before);
    set(&mut app, &path, "null").await;
    assert!(app.snapshot().unwrap().geometry.objects.get(OBJECT).unwrap().symbolic.is_none());
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn decimal_selection_condition_is_visible_and_undoable_in_both_languages() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    let property = before.catalogue.property_definitions.iter().find(|entry| entry.data_type == "decimal").unwrap().id.clone();
    let text = format!("ID = browser-condition\nProperty ID = {property}\nOperator = equal\nValue = 2.5");
    context::dispatch(&mut app, Iso16757Command::SetField(set_field::SetField { path: "selection.conditionDraft".into(), value_json: text })).await;
    let after = app.snapshot().expect("projection");
    assert!(after.selection.constraints.iter().any(|entry| entry.id == "browser-condition" && entry.property_id == property));
    for (locale, title, action) in [(Locale::En, "Selection conditions", "Remove condition"), (Locale::De, "Auswahlbedingungen", "Bedingung entfernen")] {
        let shown = render_in(&mut app, handcrafted::SHEET, locale).await;
        assert!(shown.contains(title) && shown.contains(action) && shown.contains(&property), "{shown}");
    }
    context::dispatch(&mut app, Iso16757Command::RemoveItem(remove_item::RemoveItem { path: "selection.constraints[id=browser-condition]".into(), index: 0 })).await;
    assert_eq!(app.snapshot().expect("after removal"), before);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("undo removal"), after);
    context::close(&mut app);
}

#[test]
fn a_selected_geometry_object_or_variant_shows_its_own_geometry() {
    let mut document = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::reference_fixture();
    let mut other = document.geometry.objects.get(OBJECT).expect("object").clone();
    other.id = "geom-other".into();
    document.geometry.objects.cold_insert(other.id.clone(), other);
    let mut second = document.catalogue.products.iter().find(|product| product.id == PRODUCT).expect("product").clone();
    second.id = "product-other".into();
    second.variants.truncate(1);
    second.variants[0].geometry_id = Some("geom-other".into());
    document.catalogue.products.push(second);
    let focus = |id: &str| handcrafted::projection::focus(&document, &[id.to_owned()]);
    for id in ["geom-other", "geom-other:port-port-in", "product-other"] {
        let found = focus(id);
        assert_eq!((found.product.as_deref(), found.geometry.as_deref()), (Some("product-other"), Some("geom-other")), "{id}");
    }
    let found = focus(OBJECT);
    assert_eq!((found.product.as_deref(), found.geometry.as_deref()), (Some(PRODUCT), Some(OBJECT)));
    document.catalogue.products.retain(|product| product.id != "product-other");
    assert_eq!(handcrafted::projection::focus(&document, &["geom-other".to_owned()]).geometry.as_deref(), Some("geom-other"), "an object no product names is still shown");
}
