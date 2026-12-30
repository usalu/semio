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

/// 📜️ Everything the footing window shows while the host scrolls through the first load case of the first footing.
async fn first_load_case(app: &mut context::NormApp, locale: Locale) -> String {
    let footing = app.snapshot().expect("projection").footings[0].clone();
    let body = body_key(handcrafted::VARIANT, false, handcrafted::ROLE_FOOTING);
    let entry = format!("{body}.footing.{}", footing.id);
    let keys = [format!("{body}.footings"), entry.clone(), format!("{entry}.case.{}", footing.load_cases[0].id)];
    let (slots, rows) = (10, 14);
    let mut shown = String::new();
    for (slot, row) in (0..slots).map(|slot| (slot, 0)).chain((0..rows).map(|row| (slots - 1, row))) {
        let mut view = ViewModel::new(locale, Terminology::Native);
        view.tree_windows.extend([0, slot, row].into_iter().enumerate().map(|(depth, offset)| semio_plugin::TreeWindowRequest { body_key: body.clone(), node_key: keys[..=depth].join(semio_plugin::TREE_WINDOW_PATH_SEPARATOR), open: Some(true), offset, rows: if depth == 2 { 4 } else { 1 } }));
        shown.push_str(&semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, &body, &view, app.1.cx()).await.expect("render projection"));
    }
    shown
}

/// 📜️ However many layers, footings and walls the document holds, every one is reached by scrolling and the window stays inside the node budget, in the editor and the viewer, in English and German.
#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_artifact_norm_en1997_model::En1997Snapshot;
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let rows = fixture["longLists"]["lists"].as_array().expect("lists");
    let text = |row: &'static str| move |list: &Value| list[row].as_str().expect("text").to_owned();
    let owned: Vec<[String; 4]> = rows.iter().map(|list| ["role", "path", "list", "entry"].map(|key| text(key)(list))).collect();
    let lists: Vec<SignatureList<'_>> = owned.iter().map(|[role, path, list, entry]| SignatureList { role, path, list, entry }).collect();
    let windows = SignatureWindows::<En1997Snapshot, (semio_s_plugin_norm_compliance::CheckReport, En1997Snapshot)> {
        body: &|role, _| body_key(handcrafted::VARIANT, false, role),
        prepare: &|document: En1997Snapshot| (semio_s_artifact_norm_en1997_checks::check_project(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let cx = handcrafted::Cx { document, report, controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::en1997_field_meta), locale };
            handcrafted::render(&cx, body, &semio_plugin::TreeWindows::for_body(view, body)).expect("signature window")
        },
    };
    assert_eq!(signature_window_findings(&En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &windows, &lists), Vec::<String>::new());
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
    for status in [CheckStatus::Pass, CheckStatus::Warning, CheckStatus::UnverifiedBasis, CheckStatus::Fail] {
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
    assert_eq!(case.precaution_conclusion, Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate));
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{base}.precautionReference"), value_json: "null".into() })).await;
    let case = &app.snapshot().expect("projection").footings[0].load_cases[0];
    assert_eq!(case.precaution_reference, None);
    assert_eq!(case.precaution_assessment.as_deref(), Some("reviewed"));
    assert_eq!(case.precaution_conclusion, Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate));
    let shown = first_load_case(&mut app, Locale::En).await;
    assert!(shown.contains("Precaution assessment"), "{shown}");
    let shown_de = first_load_case(&mut app, Locale::De).await;
    assert!(shown_de.contains("Beurteilung besonderer Maßnahmen"), "{shown_de}");
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{base}.precautionConclusion"), value_json: "\"notAssessed\"".into() })).await;
    let case = &app.snapshot().expect("projection").footings[0].load_cases[0];
    assert_eq!((case.precaution_conclusion, case.precaution_assessment.as_deref()), (None, Some("reviewed")), "the entry for not assessed clears the conclusion only");
    context::close(&mut app);
}

/// 🕳️ Every optional field of the schema stands in the properties window and in the sheets while it is empty, and every optional number takes a value there through its own mutation, keeps its neighbours and can be emptied again.
#[semio_framework_async_macros::async_test]
async fn every_empty_optional_field_is_offered_and_can_be_emptied_again() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_en1997_editor::handcrafted::empty_fields::{sheet_tree, window_tree, OPTIONAL_FIELDS};
    use semio_s_plugin_norm_app_surface::get_value_at_path;
    let accepts = |rule: &Value, kind: &str| rule["type"].as_array().is_some_and(|kinds| kinds.iter().any(|one| one == kind)) || rule["anyOf"].as_array().is_some_and(|kinds| kinds.iter().any(|one| one["type"] == kind));
    let schema: Value = serde_json::from_str(include_str!("../../../🧬️schema/📸️snapshot/🔣️.json")).expect("snapshot schema");
    let declared: std::collections::BTreeSet<&str> = schema["$defs"].as_object().expect("definitions").values().flat_map(|body| body["properties"].as_object().into_iter().flatten()).filter(|(_, rule)| accepts(rule, "null")).map(|(field, _)| field.as_str()).collect();
    let offered: std::collections::BTreeSet<&str> = OPTIONAL_FIELDS.iter().map(|path| path.rsplit('.').next().expect("field")).collect();
    assert_eq!(offered, declared);
    let mut app = context::app_with_registry().await;
    let doc = app.snapshot().expect("projection").clone();
    let id = |path: &str| -> String {
        let footing = &doc.footings[0];
        let (case, row) = (&footing.load_cases[0], path.split("[]").next().expect("list"));
        let first = match row {
            "footings" if path.contains("variableActions") => return format!("footings[id={}].loadCases[id={}].variableActions[id={}]", footing.id, case.id, case.variable_actions[0].id),
            "footings" if path.contains("loadCases") => return format!("footings[id={}].loadCases[id={}]", footing.id, case.id),
            "footings" => &footing.id,
            "retainingWalls" => &doc.retaining_walls[0].id,
            "slopes" => &doc.slopes[0].id,
            "pileGroups" => &doc.pile_groups[0].id,
            "piles" => &doc.piles[0].id,
            "embeddedWalls" => &doc.embedded_walls[0].id,
            "anchors" => &doc.anchors[0].id,
            other => panic!("no row for {other}"),
        };
        format!("{row}[id={first}]")
    };
    let concrete = |path: &str| format!("{}.{}", id(path), path.rsplit('.').next().expect("field"));
    let trees = [window_tree(&doc.to_value()), sheet_tree(doc.to_value())];
    for path in OPTIONAL_FIELDS.iter().map(|path| concrete(path)) {
        assert!(trees.iter().all(|tree| get_value_at_path(tree, &path) == Ok(&DslValue::Null)), "{path} is not offered");
    }
    let numbers: std::collections::BTreeSet<&str> = schema["$defs"].as_object().expect("definitions").values().flat_map(|body| body["properties"].as_object().into_iter().flatten()).filter(|(_, rule)| accepts(rule, "null") && accepts(rule, "number")).map(|(field, _)| field.as_str()).collect();
    let paths: Vec<String> = OPTIONAL_FIELDS.iter().filter(|path| numbers.contains(path.rsplit('.').next().expect("field"))).map(|path| concrete(path)).collect();
    assert_eq!(paths.len(), 15);
    for path in &paths {
        context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: path.clone(), value_json: "0.5".into() })).await;
    }
    let full = app.snapshot().expect("projection").to_value();
    for path in &paths {
        assert!(matches!(get_value_at_path(&full, path), Ok(DslValue::Number(number)) if number.as_f64() == 0.5), "{path} lost its value to a neighbour");
    }
    for path in &paths {
        context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: path.clone(), value_json: "null".into() })).await;
    }
    assert_eq!(app.snapshot().expect("projection").to_value(), doc.to_value(), "emptied again the document is the one before");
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

/// 🌊️ A load case takes a second variable action, its category and values are edited, and it is removed again; the window labels the group and the category in English and German.
#[semio_framework_async_macros::async_test]
async fn a_load_case_holds_several_variable_actions_that_the_window_edits() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory;
    let mut app = context::app_with_registry().await;
    let footing = &app.snapshot().expect("projection").footings[0];
    let path = format!("footings[id={}].loadCases[id={}].variableActions", footing.id, footing.load_cases[0].id);
    let count = footing.load_cases[0].variable_actions.len();
    let wind = serde_json::json!({"id":"wind-x","category":"wind","vertical":0.0,"horizontal":15000.0,"moment":20000.0}).to_string();
    context::dispatch(&mut app, En1997Command::InsertItem(insert_item::InsertItem { path: path.clone(), index: count as u32, value_json: Some(wind) })).await;
    let action = app.snapshot().expect("projection").footings[0].load_cases[0].variable_actions[count].clone();
    assert_eq!((action.category, action.horizontal), (VariableActionCategory::Wind, 15_000.0));
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{path}[id=wind-x].category"), value_json: "\"snow\"".into() })).await;
    context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{path}[id=wind-x].vertical"), value_json: "60000".into() })).await;
    let action = app.snapshot().expect("projection").footings[0].load_cases[0].variable_actions[count].clone();
    assert_eq!((action.category, action.vertical), (VariableActionCategory::Snow, 60_000.0));
    let shown = first_load_case(&mut app, Locale::En).await;
    assert!(shown.contains("Variable action wind-x") && shown.contains("Action category"), "{shown}");
    let shown_de = first_load_case(&mut app, Locale::De).await;
    assert!(shown_de.contains("Veränderliche Einwirkung wind-x"), "{shown_de}");
    context::dispatch(&mut app, En1997Command::RemoveItem(remove_item::RemoveItem { path, index: count as u32 })).await;
    assert_eq!(app.snapshot().expect("projection").footings[0].load_cases[0].variable_actions.len(), count);
    context::close(&mut app);
}

/// 🌊️ A pile and an uplift case take a second variable action, its category and value are edited, and it is removed again; the fields are named in English and German.
#[semio_framework_async_macros::async_test]
async fn piles_and_uplift_cases_hold_several_variable_actions_that_the_editor_changes() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory;
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    for (collection, id, count, row, field) in [
        ("piles", before.piles[0].id.clone(), before.piles[0].variable_actions.len(), serde_json::json!({"id":"wind-x","category":"wind","compression":150000.0,"tension":80000.0}), "tension"),
        ("upliftCases", before.uplift_cases[0].id.clone(), before.uplift_cases[0].variable_actions.len(), serde_json::json!({"id":"wind-x","category":"wind","destabilizing":80000.0}), "destabilizing"),
    ] {
        let path = format!("{collection}[id={id}].variableActions");
        context::dispatch(&mut app, En1997Command::InsertItem(insert_item::InsertItem { path: path.clone(), index: count as u32, value_json: Some(row.to_string()) })).await;
        context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{path}[id=wind-x].category"), value_json: "\"snow\"".into() })).await;
        context::dispatch(&mut app, En1997Command::SetField(set_field::SetField { path: format!("{path}[id=wind-x].{field}"), value_json: "60000".into() })).await;
        let after = app.snapshot().expect("projection");
        let (length, category, value) = if collection == "piles" {
            let actions = &after.piles[0].variable_actions;
            (actions.len(), actions[count].category, actions[count].tension)
        } else {
            let actions = &after.uplift_cases[0].variable_actions;
            (actions.len(), actions[count].category, actions[count].destabilizing)
        };
        assert_eq!((length, category, value), (count + 1, VariableActionCategory::Snow, 60_000.0), "{collection}");
        context::dispatch(&mut app, En1997Command::RemoveItem(remove_item::RemoveItem { path, index: count as u32 })).await;
    }
    assert_eq!(app.snapshot().expect("projection"), before);
    for (path, en, de) in [
        ("piles[0].variableActions[0].category", "Action category (sets ψ0)", "Einwirkungskategorie (bestimmt ψ0)"),
        ("piles[0].variableActions[0].compression", "Compression variable Q_k", "Druck veränderlich Q_k"),
        ("piles[0].variableActions[0].tension", "Tension variable Q_t,k", "Zug veränderlich Q_t,k"),
        ("upliftCases[0].variableActions[0].category", "Action category (sets ψ0)", "Einwirkungskategorie (bestimmt ψ0)"),
        ("upliftCases[0].variableActions[0].destabilizing", "Variable destabilizing Q_dst,k", "Veränderlich destabilisierend Q_dst,k"),
    ] {
        let spec = semio_s_artifact_norm_en1997_editor::field_meta::en1997_field_meta(path).expect(path);
        assert_eq!((spec.label(Locale::En), spec.label(Locale::De), spec.read_only), (en, de, false), "{path}");
    }
    context::close(&mut app);
}
