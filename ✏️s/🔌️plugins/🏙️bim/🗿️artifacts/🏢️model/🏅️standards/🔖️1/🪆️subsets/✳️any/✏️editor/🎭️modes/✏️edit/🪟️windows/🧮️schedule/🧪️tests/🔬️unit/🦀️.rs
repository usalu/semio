use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::DslValue;
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::bim_window_action;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Phase, ScheduleField, ScheduleGroup, ScheduleKey, ScheduleOp};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Schedule;
#[allow(unused_imports)]
use semio_plugin::TableCell;
#[allow(unused_imports)]
use semio_plugin::UiTreeActionPlacement;
#[allow(unused_imports)]
use semio_plugin::UiTreeItemAction;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_ui_locale::Label;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::{text, row};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::BimScheduleWindowConfig;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::{list_rows, preset_label, table_parts, render, definition, editor_rows, row_kind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::schedule_kit::{preset, PRESETS};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;
use protocol::Inference;
use semio_framework_test_fixtures::fixture_text;

static HOUSE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"));

fn house() -> (ModelSnapshot, ModelInference) {
    let mut snapshot = decode_model_snapshot_json((*HOUSE)).expect("the committed house decodes");
    snapshot.spaces.get_mut("sp-1").expect("the living room").floor_finish = Some("m-wood".into());
    for key in PRESETS {
        snapshot.schedules.cold_insert(format!("sch-{key}"), preset(key, key).expect("the preset exists"));
    }
    let inference = ModelInference::infer(&snapshot).expect("infers");
    (snapshot, inference)
}

fn json(value: &DslValue) -> String {
    semio_framework_pack_json::to_json_string(value)
}

fn config(schedule: &str, editing: bool) -> BimScheduleWindowConfig {
    BimScheduleWindowConfig { schedule: schedule.into(), editing }
}

#[semio_framework_async_macros::async_test]
async fn the_list_has_a_row_per_schedule_with_show_export_and_delete_and_a_row_per_preset() {
    let (snapshot, inference) = house();
    let rows = list_rows(&snapshot, &inference, &BimLabels::NATIVE_EN, false);
    assert_eq!(rows.len(), snapshot.schedules.len() + PRESETS.len());
    let door = rows.iter().map(json).find(|row| row.contains("\"sch-door\"")).expect("the door schedule row");
    for action in ["\"setView\"", "\"exportScheduleCsv\"", "\"deleteSelection\""] {
        assert!(door.contains(action), "a schedule row offers {action}: {door}");
    }
    assert!(door.contains("\"Doors\"") || door.contains("\"door\""), "the row names the schedule");
    for key in PRESETS {
        assert!(rows.iter().map(json).any(|row| row.contains(&format!("preset:{key}")) && row.contains("\"createEntity\"")), "a preset row creates the {key} schedule");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_preset_is_named_in_both_languages_and_the_names_differ() {
    let (english, german): (Vec<String>, Vec<String>) = PRESETS.iter().map(|key| (preset_label(&BimLabels::NATIVE_EN, key), preset_label(&BimLabels::NATIVE_DE, key))).unzip();
    for names in [&english, &german] {
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), PRESETS.len(), "every preset has its own name: {names:?}");
        assert!(names.iter().all(|name| !name.is_empty()));
    }
    assert_eq!(preset_label(&BimLabels::NATIVE_EN, "finish"), "Room finish schedule");
    assert_eq!(preset_label(&BimLabels::NATIVE_DE, "finish"), "Raumbelagsliste");
    assert_ne!(english, german);
}

#[semio_framework_async_macros::async_test]
async fn the_table_keys_item_rows_by_element_group_rows_by_position_and_labels_the_total() {
    let (snapshot, inference) = house();
    let (columns, rows) = table_parts(&snapshot, &snapshot.schedules["sch-wall"], &inference, "sch-wall", &BimLabels::NATIVE_EN, false);
    assert_eq!(columns.len(), snapshot.schedules["sch-wall"].columns.len());
    let ids: Vec<String> = rows.iter().map(|row| json(row)).collect();
    assert!(ids.iter().any(|row| row.contains("\"id\":\"w-south\"")), "an item row is selected by its element id");
    assert!(ids.iter().any(|row| row.contains("\"id\":\"group:")), "a group row is keyed by its position");
    let total = ids.last().expect("rows");
    assert!(total.contains("\"id\":\"total\"") && total.contains("Total"), "the grand total row is labelled in the locale: {total}");
    let (_, german) = table_parts(&snapshot, &snapshot.schedules["sch-wall"], &inference, "sch-wall", &BimLabels::NATIVE_DE, false);
    assert!(json(german.last().expect("rows")).contains("Summe"));
}

#[semio_framework_async_macros::async_test]
async fn headings_and_enumerated_cells_follow_the_locale() {
    let (snapshot, inference) = house();
    let (english, _) = table_parts(&snapshot, &snapshot.schedules["sch-door"], &inference, "sch-door", &BimLabels::NATIVE_EN, false);
    let (german, rows) = table_parts(&snapshot, &snapshot.schedules["sch-door"], &inference, "sch-door", &BimLabels::NATIVE_DE, false);
    assert_ne!(english.iter().map(json).collect::<Vec<_>>(), german.iter().map(json).collect::<Vec<_>>());
    assert!(german.iter().map(json).any(|column| column.contains("Anschlag")), "the swing column speaks German");
    assert!(rows.iter().map(json).any(|row| row.contains("Rechts") || row.contains("Links")), "a swing token shows as a word");
}

#[semio_framework_async_macros::async_test]
async fn the_finish_schedule_shows_the_surface_and_the_material_name_of_every_finished_room() {
    let (snapshot, inference) = house();
    let (columns, rows) = table_parts(&snapshot, &snapshot.schedules["sch-finish"], &inference, "sch-finish", &BimLabels::NATIVE_DE, false);
    assert!(columns.iter().map(json).any(|column| column.contains("Bauteilseite")) && columns.iter().map(json).any(|column| column.contains("Belagsfläche")));
    let text: String = rows.iter().map(json).collect();
    assert!(text.contains("Boden") && text.contains("Decke") && text.contains("Wände"), "the surfaces are words of the locale: {text}");
    assert!(text.contains("Oak"), "the finish shows the name of its material");
}

#[semio_framework_async_macros::async_test]
async fn the_window_renders_the_list_the_table_and_the_editor_in_both_languages() {
    let (snapshot, inference) = house();
    for (labels, locale) in [(&BimLabels::NATIVE_EN, semio_plugin::Locale::En), (&BimLabels::NATIVE_DE, semio_plugin::Locale::De)] {
        assert!(render(&snapshot, &inference, &config("", false), &[], labels, locale, false).is_ok(), "the list");
        assert!(render(&snapshot, &inference, &config("sch-room", false), &[], labels, locale, false).is_ok(), "the table");
        assert!(render(&snapshot, &inference, &config("sch-finish", true), &[], labels, locale, false).is_ok(), "the definition editor");
        assert!(render(&snapshot, &inference, &config("sch-vanished", false), &[], labels, locale, false).is_ok(), "an unknown schedule falls back to the list");
    }
    assert!(matches!(definition().surface_kind, SurfaceKind::Table));
    assert!(render(&ModelSnapshot::default(), &ModelInference::default(), &BimScheduleWindowConfig::default(), &[], &BimLabels::NATIVE_EN, semio_plugin::Locale::En, false).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn the_editor_offers_the_finish_fields_only_to_finish_schedules() {
    let (snapshot, _) = house();
    let finish = editor_rows(&snapshot, "sch-finish", &BimLabels::NATIVE_EN).iter().map(json).collect::<String>();
    let walls = editor_rows(&snapshot, "sch-wall", &BimLabels::NATIVE_EN).iter().map(json).collect::<String>();
    assert!(finish.contains("Finish area") && finish.contains("Surface"));
    assert!(!walls.contains("Finish area"), "a wall schedule does not offer finish fields");
    assert!(editor_rows(&snapshot, "no-such-schedule", &BimLabels::NATIVE_EN).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_row_is_picked_under_the_kind_of_the_elements_it_stands_for_and_never_under_a_fixed_kind() {
    let (snapshot, inference) = house();
    let kind = |key: &str| row_kind(&snapshot, &inference, &format!("sch-{key}"));
    assert_eq!((kind("wall").as_deref(), kind("room").as_deref(), kind("door").as_deref(), kind("window").as_deref()), (Some("wall"), Some("space"), Some("opening"), Some("opening")));
    assert_eq!(kind("material"), None, "a material take-off stands for library entries, which the elements domain does not hold");
    assert_eq!(row_kind(&snapshot, &inference, "sch-nothing"), None);
    for key in ["wall", "room", "material"] {
        assert!(render(&snapshot, &inference, &config(&format!("sch-{key}"), false), &[], &BimLabels::NATIVE_EN, semio_plugin::Locale::En, false).is_ok(), "{key} renders with or without a pick kind");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_cell_of_a_settable_field_is_an_input_and_every_other_cell_is_text() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON");
    let (mut snapshot, _) = house();
    let fields = [("name", ScheduleField::Name), ("number", ScheduleField::Number), ("usage", ScheduleField::Usage), ("type", ScheduleField::Type), ("width", ScheduleField::Width), ("level", ScheduleField::Level), ("length", ScheduleField::Length)];
    for case in fixture["cells"].as_array().expect("cases") {
        let key = case["preset"].as_str().expect("preset");
        let wanted = fields.iter().find(|(name, _)| *name == case["field"].as_str().expect("field")).expect("a known field").1;
        let mut schedule = preset(key, key).expect("the preset exists");
        schedule.columns.truncate(1);
        schedule.columns[0].key = ScheduleKey::field(wanted);
        schedule.group = Vec::new();
        schedule.filter = Vec::new();
        snapshot.schedules.cold_insert("sch-cells".into(), schedule);
        let inference = ModelInference::infer(&snapshot).expect("infers");
        let (_, rows) = table_parts(&snapshot, &snapshot.schedules["sch-cells"], &inference, "sch-cells", &BimLabels::NATIVE_EN, false);
        let first = json(rows.first().expect("an item row"));
        assert_eq!(first.contains(case["action"].as_str().unwrap_or("setField")), case["action"].is_string(), "{case}: {first}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_schedule_kind_has_one_cell_per_header_under_it_also_with_a_removed_column_sorting_and_grouping() {
    let (mut snapshot, _) = house();
    for key in PRESETS {
        for variant in ["removed", "sorted", "grouped", "collapsed"] {
            let mut schedule = preset(key, key).expect("the preset exists");
            match variant {
                "removed" => {
                    schedule.columns.remove(0);
                }
                "sorted" => schedule.sort.iter_mut().for_each(|sort| sort.descending = !sort.descending),
                _ => {
                    schedule.group = vec![ScheduleGroup { key: schedule.columns[0].key.clone() }];
                    schedule.itemize = variant == "grouped";
                }
            }
            snapshot.schedules.cold_insert(format!("sch-{key}-{variant}"), schedule);
        }
    }
    let inference = ModelInference::infer(&snapshot).expect("infers");
    for (id, schedule) in snapshot.schedules.iter() {
        let count = schedule.columns.len();
        let (columns, rows) = table_parts(&snapshot, schedule, &inference, id, &BimLabels::NATIVE_EN, false);
        assert_eq!(columns.len(), count, "{id}: one header per column");
        for (index, column) in columns.iter().enumerate() {
            assert!(json(column).contains(&format!("\"id\":\"c{index}\"")), "{id}: header {index} reads field c{index}");
        }
        for row in &rows {
            let row = json(row);
            for index in 0..count {
                assert!(row.contains(&format!("\"c{index}\":")), "{id}: the row has a cell under header {index}: {row}");
            }
            assert!(!row.contains(&format!("\"c{count}\":")), "{id}: the row has no cell without a header: {row}");
        }
        let table = &inference.schedules[id.as_str()];
        assert_eq!(table.keys, schedule.columns.iter().map(|column| column.key.clone()).collect::<Vec<_>>(), "{id}: the fields are in header order");
        assert!(table.rows.iter().all(|row| row.cells.len() == count), "{id}: the CSV export and the sheet read one cell per column");
    }
}
