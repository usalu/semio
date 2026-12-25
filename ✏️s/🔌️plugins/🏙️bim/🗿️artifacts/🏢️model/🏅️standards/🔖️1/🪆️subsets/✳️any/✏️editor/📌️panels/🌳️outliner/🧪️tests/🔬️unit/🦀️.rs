use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::TreeWindows;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, ENTITIES};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::EntityKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::{bim_action, tree_item_with_icon, ui_label, ui_text, ui_value_map, ui_value_text, BIM_EDITOR_CONTROLLER_ID};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_plugin::Buildable;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_plugin::HasBase;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::Trigger;
#[allow(unused_imports)]
use semio_plugin::{row_action, row_target, RowActionPlacement};
#[allow(unused_imports)]
use semio_plugin::UiFixedMap;
#[allow(unused_imports)]
use semio_plugin::UiText;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
#[allow(unused_imports)]
use semio_ui_locale::Label;
use crate::editor::bim::panels::outliner::{movable};
use crate::editor::bim::panels::outliner::*;
use semio_plugin::ViewModel;
use semio_ui_locale::{Locale, Terminology};

fn demo() -> (ModelSnapshot, ModelInference) {
    let snapshot = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    (snapshot, inference)
}

fn text(snapshot: &ModelSnapshot, inference: &ModelInference, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel { tree_viewport_rows: Some(96), ..ViewModel::new(locale, Terminology::Native) };
    let node = render(snapshot, inference, semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view), &view, &TreeWindows::for_body(&view, BODY_KEY), false).expect("the outliner renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects")
}

#[semio_framework_async_macros::async_test]
async fn the_tree_nests_site_building_storeys_and_the_element_groups() {
    let (snapshot, inference) = demo();
    let rendered = text(&snapshot, &inference, Locale::En);
    for expected in ["Demo House", "Plot", "House", "Ground", "First", "+0.00 m", "+3.00 m", "Walls", "South", "East", "8.00 m"] {
        assert!(rendered.contains(expected), "the outliner shows '{expected}': {rendered}");
    }
    let position = |needle: &str| rendered.find(needle).unwrap_or_else(|| panic!("{needle} in the tree"));
    assert!(position("Plot") < position("House") && position("House") < position("Ground") && position("Ground") < position("First"), "storeys follow the hierarchy in level order");
}

#[semio_framework_async_macros::async_test]
async fn the_labels_follow_the_locale() {
    let (snapshot, inference) = demo();
    let german = text(&snapshot, &inference, Locale::De);
    assert!(german.contains("Wände") && !german.contains("Walls"), "{german}");
}

#[semio_framework_async_macros::async_test]
async fn an_empty_model_says_it_is_empty_and_offers_no_add_row() {
    let rendered = text(&ModelSnapshot::default(), &ModelInference::default(), Locale::En);
    assert!(rendered.contains("The model is empty") && !rendered.contains("Add Site"), "{rendered}");
}

#[semio_framework_async_macros::async_test]
async fn a_huge_group_stays_closed_and_an_opened_one_materialises_only_the_requested_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let (mut snapshot, inference) = demo();
    let template = snapshot.walls["w-south"].clone();
    for index in 0..600 {
        snapshot.walls.cold_insert(format!("bulk-{index:04}"), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Wall { name: format!("Bulk {index:04}"), ..template.clone() });
    }
    assert_eq!(text(&snapshot, &inference, Locale::En).matches("Bulk ").count(), 0, "a group over the open limit is not built until the host opens it");
    let group = ["bim-outliner.model", "site-1", "bldg-1", "st-ground", "st-ground::wall"].join(semio_ui_contract::TREE_WINDOW_PATH_SEPARATOR);
    let mut view = ViewModel::new(Locale::En, Terminology::Native);
    view.tree_windows = vec![semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: group, open: Some(true), offset: 100, rows: 20 }];
    let windows = TreeWindows::for_body(&view, BODY_KEY);
    let node = render(&snapshot, &inference, semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view), &view, &windows, false).expect("renders");
    let rendered = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects");
    let materialised = rendered.matches("Bulk ").count();
    assert!((1..=60).contains(&materialised), "{materialised} of 600 rows were built for a 20-row request");
}

#[semio_framework_async_macros::async_test]
async fn a_movable_row_offers_the_storey_move_in_its_menu_and_a_storey_row_takes_the_drop_in_both_languages() {
    let (snapshot, inference) = demo();
    let english = text(&snapshot, &inference, Locale::En);
    let german = text(&snapshot, &inference, Locale::De);
    for (rendered, above, below) in [(&english, "Move to Storey Above", "Move to Storey Below"), (&german, "Ins Geschoss darüber verschieben", "Ins Geschoss darunter verschieben")] {
        assert!(rendered.contains(above) && rendered.contains(below), "the menu of a wall row names both moves: {rendered}");
        assert!(rendered.contains(DRAG_ELEMENT_MIME), "the wall rows carry their drag payload: {rendered}");
    }
}

#[semio_framework_async_macros::async_test]
async fn only_kinds_with_a_writable_storey_field_are_movable() {
    for kind in ["wall", "column", "beam", "slab", "roof", "stair", "railing", "space", "curtain-wall"] {
        assert!(movable(kind_of(kind).unwrap_or_else(|| panic!("no kind {kind}"))), "{kind} can change its storey");
    }
    for kind in ["storey", "building", "site", "opening", "wall-type"] {
        assert!(!kind_of(kind).is_some_and(movable), "{kind} cannot");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_panel_holds_only_the_entity_tree_without_add_rows_or_conditions_rows() {
    let (snapshot, inference) = demo();
    for locale in [Locale::En, Locale::De] {
        let rendered = text(&snapshot, &inference, locale);
        for forbidden in ["bim-outliner.add", "Add ", "hinzufügen", "::conditions"] {
            assert!(!rendered.contains(forbidden), "'{forbidden}' is no entity: {rendered}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_wall_sweep_hangs_under_its_wall_and_makes_no_storey_group() {
    let (snapshot, _) = demo();
    let create = kind_of("wall-sweep").and_then(|row| row.create).expect("wall sweep create");
    let snapshot = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation(&snapshot, &create(&snapshot, "sw-1", "w-south", "Baseboard").expect("creates")).expect("applies");
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, Clone::clone);
    for locale in [Locale::En, Locale::De] {
        let rendered = text(&snapshot, &inference, locale);
        assert!(!rendered.contains("Wall sweeps") && !rendered.contains("Wandprofile"), "{rendered}");
    }
    assert!(!kind_of("wall-sweep").is_some_and(movable), "a sweep follows its wall and has no storey of its own");
}

#[semio_framework_async_macros::async_test]
async fn zone_totals_are_left_out_while_the_model_is_being_checked() {
    let (mut snapshot, mut inference) = demo();
    snapshot.zones.cold_insert("zone-law".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Zone { name: "Law Zone".into(), category: "tenant".into(), occupancy_density: 0.0 });
    let totals = inference.zone_totals.entry("zone-law".into()).or_default();
    (totals.spaces, totals.net_area) = (3, 42.5);
    let view = ViewModel { tree_viewport_rows: Some(96), ..ViewModel::new(Locale::En, Terminology::Native) };
    let labels = semio_s_artifact_bim_model_tests::editor::bim::terminology::bim_labels(&view);
    for (checking, shown) in [(false, true), (true, false)] {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let node = render(&snapshot, &inference, labels, &view, &TreeWindows::for_body(&view, BODY_KEY), checking).expect("the outliner renders");
        let rendered = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projects");
        assert!(rendered.contains("Law Zone") && rendered.contains("3 · 42.50 m²") == shown, "checking {checking}: {rendered}");
    }
}
