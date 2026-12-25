use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_coordination::editor::bim::commands::attach_walls;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::wall_sweeps::top_attach_text;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, kind_holding, property_text, PROJECT_FIELDS, PROJECT_ID};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::{EntityKind, FieldRow};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::{bim_action, tree_item_with_icon, ui_capacity_error, ui_label, ui_text, ui_value_list, ui_value_map, ui_value_text};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
#[allow(unused_imports)]
use semio_plugin::tree_item_desc;
#[allow(unused_imports)]
use semio_plugin::ui_node_list;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::ActionId;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::UiValue;
#[allow(unused_imports)]
use semio_ui_contract as ui;
#[allow(unused_imports)]
use semio_ui_locale::Label;
use crate::editor::bim::panels::properties::*;
use super::{summary_rows, SummaryRow};
use semio_ui_locale::Locale;

fn demo() -> (ModelSnapshot, ModelInference) {
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    (snapshot, inference)
}

fn text(snapshot: &ModelSnapshot, inference: &ModelInference, elements: &[&str], library: &[&str], locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let own = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = render(snapshot, inference, &own(elements), &own(library), semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view), &semio_plugin::TreeWindows::unhosted(), false).expect("the properties panel renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects")
}

#[test]
fn family_house_summary_is_windowed_and_every_kind_remains_reachable() {
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json(include_str!("../../../../../🖼️assets/🏡️house/📸️snapshot.json")).expect("the shipped house decodes");
    let inference = ModelInference::default();
    let rows = summary_rows(&snapshot);
    assert!(rows.len() > semio_ui_contract::UI_FIXED_LIST_ITEMS);
    let mut pages = String::new();
    for offset in (0..rows.len()).step_by(16) {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let mut view = semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
        view.tree_viewport_rows = Some(16);
        view.tree_windows = vec![semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: format!("{ROOT}.summary"), open: Some(true), offset: offset as u32, rows: 16 }];
        let windows = semio_plugin::TreeWindows::for_body(&view, BODY_KEY);
        let node = render(&snapshot, &inference, &[], &[], semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view), &windows, false).expect("the house properties panel renders");
        pages.push_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("the page projects"));
    }
    for row in rows {
        let key = match row { SummaryRow::Empty => "empty", SummaryRow::Schema => "schema", SummaryRow::Entity(kind) => kind.kind };
        assert!(pages.contains(&format!("{ROOT}.summary.{key}")), "missing summary row {key}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_subject_is_the_first_selected_kind_and_only_its_ids() {
    let (snapshot, _) = demo();
    let selection = ["w-south".to_string(), "st-ground".to_string(), "w-east".to_string()];
    let (row, ids) = subject(&snapshot, &selection, &[]).expect("a subject");
    assert_eq!((row.kind, ids), ("wall", vec!["w-south", "w-east"]));
    assert!(subject(&snapshot, &[], &[]).is_none());
    let library = ["wt-300".to_string()];
    assert_eq!(subject(&snapshot, &[], &library).map(|(row, _)| row.kind), Some("wall-type"));
}

#[semio_framework_async_macros::async_test]
async fn a_storey_shows_its_editable_parameters_and_its_inferred_elevations() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &["st-first"], &[], Locale::En);
    for expected in ["Storey First", "Name", "Level", "Height", "Building", "Inferred", "Elevation", "3", "Top elevation", "5.8"] {
        assert!(rendered.contains(expected), "the storey panel shows '{expected}': {rendered}");
    }
}

#[semio_framework_async_macros::async_test]
async fn editable_rows_are_labelled_inputs_and_read_only_rows_are_plain_text() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &["st-first"], &[], Locale::En);
    assert!(rendered.contains("bim-properties.height.input"), "the height is an input control: {rendered}");
    assert!(!rendered.contains("bim-properties.building.input"), "the building reference has no set mutation, so it is read-only text: {rendered}");
}

#[semio_framework_async_macros::async_test]
async fn a_wall_shows_its_axis_read_only_and_the_inferred_length_and_volume() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &["w-south"], &[], Locale::En);
    for expected in ["Wall South", "Axis", "0, 0 → 8, 0", "Length", "Volume", "7.2"] {
        assert!(rendered.contains(expected), "the wall panel shows '{expected}': {rendered}");
    }
}

#[semio_framework_async_macros::async_test]
async fn several_walls_show_a_common_value_or_mixed() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &["w-south", "w-east"], &[], Locale::En);
    assert!(rendered.contains("Wall × 2") && rendered.contains("Mixed"), "{rendered}");
}

#[semio_framework_async_macros::async_test]
async fn a_single_section_leaves_out_what_its_kind_does_not_own_and_rounds_its_plane() {
    let (mut snapshot, inference) = demo();
    snapshot.views.get_mut("v-section-a").expect("the section").plane.as_mut().expect("a plane").start.x = 3.101_999_999_999_988_8;
    let rendered = text(&snapshot, &inference, &["v-section-a"], &[], Locale::En);
    for absent in ["Mixed", "bim-properties.storey", "bim-properties.camera", "bim-properties.cut_height"] {
        assert!(!rendered.contains(absent), "the section panel has no '{absent}': {rendered}");
    }
    assert!(rendered.contains("3.102") && !rendered.contains("3.1019999"), "{rendered}");
}

#[semio_framework_async_macros::async_test]
async fn a_library_type_is_shown_when_no_element_is_selected_and_the_german_panel_is_german() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &[], &["wt-300"], Locale::De);
    assert!(rendered.contains("Wandtyp Brick 300") && rendered.contains("Schichten"), "{rendered}");
}

#[semio_framework_async_macros::async_test]
async fn nothing_selected_summarises_the_model_per_kind() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, &[], &[], Locale::En);
    for expected in ["Nothing selected", "Walls", "4", "Storeys", "2"] {
        assert!(rendered.contains(expected), "the summary shows '{expected}': {rendered}");
    }
}

fn with_roof() -> ModelSnapshot {
    let (mut snapshot, _) = demo();
    for (kind, id, parent) in [("roof-type", "rf-1", ""), ("roof", "roof-1", "st-ground")] {
        let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of(kind).and_then(|row| row.create).expect("a creatable kind");
        let mutation = create(&snapshot, id, parent, "Sample").expect("creates");
        snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &mutation).expect("applies");
    }
    snapshot
}

fn inferred(snapshot: &ModelSnapshot) -> ModelInference {
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, snapshot, Clone::clone)
}

fn with_conditions() -> ModelSnapshot {
    let (snapshot, _) = demo();
    let create = semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of("space").and_then(|row| row.create).expect("a creatable kind");
    let snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &create(&snapshot, "sp-a", "st-ground", "Sample").expect("creates")).expect("applies");
    let record = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::SpaceConditions { occupancy: Some("Office".into()), heating_setpoint: Some(21.0), cooling_setpoint: Some(26.0), ..semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::SpaceConditions::empty() };
    semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::SetSpaceConditions(semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_space_conditions::SetSpaceConditions::stating("sp-a", &record))).expect("applies")
}

#[semio_framework_async_macros::async_test]
async fn a_space_with_conditions_states_their_summary_in_both_languages() {
    let snapshot = with_conditions();
    let inference = inferred(&snapshot);
    for (locale, label) in [(Locale::En, "Conditions"), (Locale::De, "Bedingungen")] {
        let rendered = text(&snapshot, &inference, &["sp-a"], &[], locale);
        assert!(rendered.contains("bim-properties.inferred.conditions") && rendered.contains(label) && rendered.contains("21"), "{rendered}");
    }
    assert!(!text(&snapshot, &inference, &["st-ground"], &[], Locale::En).contains("bim-properties.inferred.conditions"));
}

#[path = "occurrence.rs"]
mod occurrence_property_tests;

#[semio_framework_async_macros::async_test]
async fn walls_selected_with_a_roof_offer_to_attach_and_an_attached_wall_offers_to_free_its_top() {
    let snapshot = with_roof();
    let inference = inferred(&snapshot);
    let alone = text(&snapshot, &inference, &["w-south"], &[], Locale::En);
    assert!(!alone.contains("bim-properties.action.attach") && !alone.contains("bim-properties.action.free-top"), "{alone}");
    for (locale, attach, free) in [(Locale::En, "Attach to roof", "Free the top"), (Locale::De, "An Dach anbinden", "Oberkante lösen")] {
        let with_roof = text(&snapshot, &inference, &["w-south", "roof-1"], &[], locale);
        assert!(with_roof.contains("bim-properties.action.attach") && with_roof.contains(attach), "{with_roof}");
        assert!(!with_roof.contains("bim-properties.action.free-top"), "a free top has nothing to free");
        let attached = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation::SetWallTop(semio_s_artifact_bim_model_mut_any_174::standards::v1::subsets::any::schema::mutations::set_wall_top::SetWallTop { id: "w-south".into(), top: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TopConstraint::Roof { roof: "roof-1".into(), offset: 0.0 } })).expect("attaches");
        let rendered = text(&attached, &inferred(&attached), &["w-south"], &[], locale);
        assert!(rendered.contains("bim-properties.action.free-top") && rendered.contains(free), "{rendered}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_wall_depth_rows_are_labelled_in_both_languages() {
    let snapshot = with_roof();
    let inference = inferred(&snapshot);
    let wall = text(&snapshot, &inference, &["w-south"], &[], Locale::En);
    assert!(wall.contains("bim-properties.top_attach.input") && wall.contains("Top attached to") && wall.contains("Base follows slab"), "{wall}");
    assert!(wall.contains("Top elevation"), "the inferred top shows: {wall}");
    let german = text(&snapshot, &inference, &["w-south"], &[], Locale::De);
    assert!(german.contains("Oberkante angebunden an") && german.contains("Fuß folgt Decke"), "{german}");
}

/// 🎯️ LAW: a reference field whose library outgrows a select (33 storeys) is a windowed picker spanning
/// every choice; each row names the same `setField` action with the choice as its `value`.
#[semio_framework_async_macros::async_test]
async fn a_storey_reference_beyond_the_select_capacity_is_a_picker_reaching_every_storey() {
    let extra: String = (0..40).map(|index| format!(" st-x{index}={{ building=bldg-1 name=Extra{index} level={} height=3 }}", index + 2)).collect();
    let text = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::BIM_EXAMPLE_TEXT.replacen("st-ground={ building=bldg-1 name=Ground level=0 height=3 }", &format!("st-ground={{ building=bldg-1 name=Ground level=0 height=3 }}{extra}"), 1);
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&text).expect("the widened demo parses");
    let inference = ModelInference::default();
    let key = format!("{ROOT}.storey");
    let total = 1 + snapshot.storeys.len();
    let mut reached = std::collections::BTreeSet::new();
    for offset in (0..total as u32).step_by(16) {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let mut view = semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
        view.tree_windows = vec![semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key.clone(), open: Some(true), offset, rows: 16 }];
        let windows = semio_plugin::TreeWindows::for_body(&view, BODY_KEY);
        let node = render(&snapshot, &inference, &["w-south".to_string()], &[], semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view), &windows, false).expect("the properties panel renders");
        let tree: serde_json::Value = serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects")).expect("JSON");
        fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
            if node["key"].as_str() == Some(key) { return Some(node); }
            node["children"].as_array()?.iter().find_map(|child| find(child, key))
        }
        let picker = find(&tree, &key).expect("the storey picker");
        assert_eq!(picker["component"]["type"].as_str(), Some("treeItem"), "{picker}");
        assert_eq!(picker["component"]["window"]["total"].as_u64(), Some(total as u64));
        for row in picker["children"].as_array().expect("open picker rows") {
            let target = &row["component"]["target"];
            assert_eq!(target["activation"].as_str(), Some("setField"), "{target}");
            let option = row["key"].as_str().and_then(|row_key| row_key.strip_prefix(&format!("{key}.option."))).expect("option row key");
            assert_eq!(target["args"]["value"].as_str(), Some(option), "{target}");
            assert_eq!(target["args"]["field"].as_str(), Some("storey"));
            reached.insert(option.to_owned());
        }
    }
    assert!(reached.contains("") && reached.contains("st-x39") && reached.contains("st-ground"), "{reached:?}");
    assert_eq!(reached.len(), total, "every storey and the empty choice are reachable");
}

#[test]
fn choices_show_their_name_and_a_running_number_only_where_names_repeat() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️choice-labels.json")).expect("the fixture is JSON");
    for case in cases.as_array().expect("cases") {
        let strings = |key: &str| case[key].as_array().expect("a list").iter().map(|value| value.as_str().expect("a string").to_string()).collect::<Vec<_>>();
        let choices: Vec<(String, String)> = strings("names").into_iter().enumerate().map(|(index, name)| (format!("id-{index}"), name)).collect();
        let labelled = choice_labels(&choices);
        assert_eq!(labelled.iter().map(|(_, label)| label.clone()).collect::<Vec<_>>(), strings("labels"), "{case}");
        assert!(labelled.iter().zip(&choices).all(|(labelled, choice)| labelled.0 == choice.0), "the values stay the ids");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_choice_over_the_storeys_names_both_without_their_ids() {
    let (snapshot, inference) = demo();
    for locale in [Locale::En, Locale::De] {
        let rendered = text(&snapshot, &inference, &["w-south"], &[], locale);
        for (id, storey) in &snapshot.storeys {
            assert!(rendered.contains(&storey.name) && !rendered.contains(&format!("({id})")), "{}: {rendered}", storey.name);
        }
        assert!(!rendered.contains("(wt-"), "{rendered}");
    }
}
