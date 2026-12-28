extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
use semio_s_artifact_cad_cad_panels::inspection::*;
use semio_s_artifact_cad_cad_picking;
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::typology_label, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_pane_suffix, entry_number, entry_text, euler_degrees, quat_of_euler, ui_label, ui_value_map, ui_value_text, CadPlayView};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_cad_cad_inferences::object_scale_json;
use semio_s_artifact_cad_cad_model::{snapshot::CadNode, snapshot::CadPaneId};
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::cad_labels;
use crate::context::*;
use semio_s_artifact_cad_cad_editor::forest_working_scene;
use semio_s_artifact_cad_cad_kit::CadPlayRuntime;
use semio_s_artifact_cad_cad_inferences::CAD_EXAMPLE_FOREST_LEFT;
use semio_s_artifact_cad_cad_inferences::{default_document, forest_play_scene, CAD_MODEL_DEFINITION_ENERGY};
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;
use semio_plugin::ViewModel;

fn projected(panel: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(panel)).expect("CAD panel projection")
}

fn forest_object_panel(view_state: &ViewModel, ids: &[&str]) -> String {
    let view = view_with_interaction(forest_play_scene(), CadPlayRuntime::default(), selecting(ids));
    projected(build_properties_panel(&view, cad_labels(view_state), None, &TreeWindows::unhosted()).expect("CAD properties panel assembly"))
}

#[semio_framework_async_macros::async_test]
async fn summary_counts_every_pane_object_without_a_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let expected: usize = CadPaneId::all().into_iter().map(|pane| forest_view().panes.pane(pane).objects.len()).sum();
    assert!(expected > 20, "the forest document lists objects in every pane");
    let json = projected(build_properties_panel(&view(scene, CadPlayRuntime::default()), cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), Some("dislocate"), &TreeWindows::unhosted()).expect("summary"));
    assert!(json.contains(&format!("Objects: {expected}")), "{json}");
    assert!(json.contains("Utility: dislocate"));
    let empty = projected(build_properties_panel(&view(default_document(), CadPlayRuntime::default()), cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), None, &TreeWindows::unhosted()).expect("summary"));
    assert!(empty.contains("Objects: 0"));
}

#[semio_framework_async_macros::async_test]
async fn installed_shape_geometry_stat_projects_native_shape_census() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔌️shape-geometry-contribution.json")).expect("shape contribution fixture");
    let enabled = semio_s_artifact_cad_cad_inferences::accepted_cad_computer_stat_ids(fixture["enabledContributions"].as_str().expect("enabled contribution JSON"));
    let disabled = semio_s_artifact_cad_cad_inferences::accepted_cad_computer_stat_ids(fixture["disabledContributions"].as_str().expect("disabled contribution JSON"));
    let module_id = fixture["moduleId"].as_str().expect("module id");
    let stat_id = fixture["statId"].as_str().expect("stat id");
    assert!(enabled.iter().any(|entry| entry == &(module_id.to_string(), stat_id.to_string())));
    assert!(disabled.is_empty());

    let labels = cad_labels(&ViewModel::new(Locale::En, Terminology::Native));
    let active_view = view(forest_play_scene(), CadPlayRuntime::default());
    let expected_shape_objects = active_view.panes.pane(CadPaneId::Shape).objects.len();
    let expected_metrics = aec_stats::measure_shape_geometry(&active_view).expect("forest Shape geometry measurements");
    let active = projected(build_properties_panel_with_computers(&active_view, labels, None, &TreeWindows::unhosted(), &enabled).expect("enabled shape stat panel"));
    let inactive = projected(build_properties_panel_with_computers(&view(forest_play_scene(), CadPlayRuntime::default()), labels, None, &TreeWindows::unhosted(), &disabled).expect("disabled shape stat panel"));
    assert!(active.contains("cad-play-inspector.computer.spatial.shape.geometry.objectCount"), "{active}");
    assert!(active.contains(&format!("Shape Objects: {expected_shape_objects}")), "{active}");
    for (key, value, unit, decimals) in [
        ("solidCount", expected_metrics[0], "", 0),
        ("totalVolume", expected_metrics[1], "m³", 3),
        ("totalSurfaceArea", expected_metrics[2], "m²", 3),
        ("sizeX", expected_metrics[3], "m", 3),
        ("sizeY", expected_metrics[4], "m", 3),
        ("sizeZ", expected_metrics[5], "m", 3),
    ] {
        assert!(active.contains(&format!("cad-play-inspector.computer.spatial.shape.geometry.{key}")), "{active}");
        assert!(active.contains(&entry_text(value, decimals, unit, Locale::En)), "{active}");
    }
    assert!(!inactive.contains("cad-play-inspector.computer.spatial.shape.geometry."), "{inactive}");
}

#[semio_framework_async_macros::async_test]
async fn live_object_selection_renders_its_fields() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let object = &working.building_objects[0];
    let json = forest_object_panel(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &[object.id.as_str()]);
    assert!(json.contains(&object.id), "{json}");
    assert!(json.contains(&semio_s_artifact_cad_cad_kit::editor::cad::terminology::object_name(object, None)));
    assert!(json.contains("cad-play-inspector.object.origin"));
    assert!(json.contains("cad-play-inspector.object.primitives"));
    assert!(json.contains("building"), "the pane row names the object's home pane");
    assert!(!json.contains("Objects:"), "a live selection replaces the summary");
}

#[semio_framework_async_macros::async_test]
async fn multi_selection_inspector_titles_the_count() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let ids: Vec<&str> = working.building_objects.iter().take(3).map(|object| object.id.as_str()).collect();
    let json = forest_object_panel(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &ids);
    assert!(json.contains("3 Objects"), "{json}");
    assert!(json.contains(IDS_SECTION), "the ids are a section of their own, closed until it is opened: {json}");
}

#[semio_framework_async_macros::async_test]
async fn unknown_selection_ids_fall_back_to_the_summary() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = forest_object_panel(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &["object-that-was-deleted"]);
    assert!(json.contains("Objects:"), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn selected_reference_renders_fields_and_bounded_patch_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let reference = scene.references_by_model_definition_id.get(CAD_MODEL_DEFINITION_ENERGY).and_then(|references| references.first()).expect("energy reference").clone();
    let runtime = CadPlayRuntime { selected_reference_model_definition_id: Some(CAD_MODEL_DEFINITION_ENERGY.into()), selected_reference_id: Some(reference.id.clone()), ..CadPlayRuntime::default() };
    assert_eq!(scene.id, CAD_EXAMPLE_FOREST_LEFT);
    let json = projected(build_properties_panel(&view(scene, runtime), cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), None, &TreeWindows::unhosted()).expect("reference section"));
    assert!(json.contains(&reference.source_url), "{json}");
    assert!(json.contains("cad-play-inspector.reference.width.grow"));
    assert!(json.contains("cad-play-inspector.reference.origin.x.plus"));
    assert!(json.contains("patchCadPlayReference"));
    assert!(json.contains(if reference.locked { "Unlock" } else { "Lock" }));
}

#[semio_framework_async_macros::async_test]
async fn selected_node_renders_read_only_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let node = scene.nodes.first().expect("forest node").clone();
    let runtime = CadPlayRuntime { selected_node_ids: vec![node.id.clone()], ..CadPlayRuntime::default() };
    let json = projected(build_properties_panel(&view(scene, runtime), cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), None, &TreeWindows::unhosted()).expect("node section"));
    assert!(json.contains(&node.label), "{json}");
    assert!(json.contains("cad-play-inspector.node.id"));
}

//#region 🪟️WindowLaws
/// 🪟️ The selected-id list is a windowed section of its OWN, keyed by the RAW object id: a wide
/// selection stamps its whole extent, materialises exactly the host's slice, and never pushes the
/// object's own (author-fixed) field group out of the panel.
#[semio_framework_async_macros::async_test]
async fn a_wide_selection_windows_its_ids_by_raw_id_without_starving_the_field_group() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let ids: Vec<&str> = working.building_objects.iter().map(|object| object.id.as_str()).collect();
    assert!(ids.len() >= 4, "this law needs a multi-object pane, found {}", ids.len());
    let (offset, rows) = (1u32, 2u32);
    let view_state = ViewModel {
        tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: CAD_PLAY_BODY_PROPERTIES.into(), node_key: IDS_SECTION.into(), open: Some(true), offset, rows }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let view = view_with_interaction(forest_play_scene(), CadPlayRuntime::default(), selecting(&ids));
    let panel = build_properties_panel(&view, cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), None, &TreeWindows::for_body(&view_state, CAD_PLAY_BODY_PROPERTIES)).expect("CAD properties panel assembly");

    let section = panel.children.iter().find(|child| child.key.as_str() == IDS_SECTION).expect("the ids section");
    let semio_plugin::Component::TreeSection(props) = &section.component else { panic!("the ids block is a tree section") };
    let window = props.window.expect("the ids section stamps its window");
    assert_eq!(window.total as usize, ids.len(), "the ids section reports the WHOLE selection");
    assert_eq!(window.offset, offset, "and where the materialised slice starts");
    let keys: Vec<String> = section.children.iter().map(|row| row.key.as_str().to_string()).collect();
    let expected: Vec<String> = ids[offset as usize..(offset + rows) as usize].iter().map(|id| format!("cad-play-inspector.ids.{id}")).collect();
    assert_eq!(keys, expected, "exactly the requested slice, keyed by the RAW object id — never renumbered by the offset");

    let fields = panel.children.iter().find(|child| child.key.as_str() == "cad-play-inspector.object").expect("the object field group");
    assert_eq!(fields.children.len(), 2, "name and type stay complete however wide the selection is");
    let json = projected(panel);
    assert!(!json.contains(".more"), "no continuation row: {json}");
    assert!(!json.contains("\"+"), "no `+N` label: {json}");
}
//#endregion 🪟️WindowLaws

#[semio_framework_async_macros::async_test]
async fn cad_labels_resolve_native_by_default() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let json = forest_object_panel(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &[working.objects[0].id.as_str()]);
    assert!(json.contains("\"Object\""), "{json}");
    assert!(!json.contains("Building component"));
}

#[semio_framework_async_macros::async_test]
async fn cad_labels_resolve_reuse_terminology_in_english() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = ViewModel { terminology: Terminology::Reuse, locale: Locale::En, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let json = forest_object_panel(&view_state, &[working.objects[0].id.as_str()]);
    assert!(json.contains("Building component"), "{json}");
    assert!(!json.contains("\"Object\""));
}

#[semio_framework_async_macros::async_test]
async fn cad_labels_resolve_reuse_terminology_in_german() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = ViewModel { terminology: Terminology::Reuse, locale: Locale::De, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    assert!(forest_object_panel(&view_state, &[working.objects[0].id.as_str()]).contains("Baukomponente"));
}

#[semio_framework_async_macros::async_test]
async fn cad_labels_resolve_native_terminology_in_german() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = ViewModel { terminology: Terminology::Native, locale: Locale::De, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let json = forest_object_panel(&view_state, &[working.objects[0].id.as_str()]);
    assert!(json.contains("\"Objekt\""), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn cad_labels_resolve_reuse_terminology_for_primitive() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = ViewModel { terminology: Terminology::Reuse, locale: Locale::De, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let json = forest_object_panel(&view_state, &[working.objects[0].id.as_str()]);
    assert!(json.contains("Bauteil"), "{json}");
}

//#region 🔢️EntryLaws
/// ⚖️ LAW: numbers are written and read per language and rotations become degrees and back as the shared fixture says.
#[test]
fn entries_and_angles_follow_the_shared_fixture() {
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../🧫️fixtures/🔢️entries/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let rows = |key: &str| fixture.get(key).and_then(semio_framework_value::DslValue::as_array).expect("rows").to_vec();
    let text = |row: &semio_framework_value::DslValue, key: &str| row.get(key).and_then(semio_framework_value::DslValue::as_str).expect("text").to_string();
    let number = |row: &semio_framework_value::DslValue, key: &str| row.get(key).and_then(semio_framework_value::DslValue::as_f64);
    let numbers = |row: &semio_framework_value::DslValue, key: &str| row.get(key).and_then(semio_framework_value::DslValue::as_array).expect("numbers").iter().filter_map(semio_framework_value::DslValue::as_f64).collect::<Vec<_>>();
    for row in rows("written") {
        let (value, decimals, unit) = (number(&row, "value").expect("value"), number(&row, "decimals").expect("decimals") as usize, text(&row, "unit"));
        assert_eq!(entry_text(value, decimals, &unit, Locale::En), text(&row, "en"));
        assert_eq!(entry_text(value, decimals, &unit, Locale::De), text(&row, "de"));
    }
    for row in rows("read") {
        assert_eq!(entry_number(&text(&row, "text")), number(&row, "number"), "{}", text(&row, "text"));
    }
    for row in rows("angles") {
        let (degrees, wanted) = (numbers(&row, "degrees"), numbers(&row, "quaternion"));
        let turned = quat_of_euler([degrees[0], degrees[1], degrees[2]]);
        assert!(turned.iter().zip(&wanted).all(|(found, wanted)| (found - wanted).abs() < 1e-9), "{degrees:?}: {turned:?}");
        assert!(euler_degrees(turned).iter().zip(&degrees).all(|(found, wanted)| (found - wanted).abs() < 1e-9), "{degrees:?}: {:?}", euler_degrees(turned));
    }
}

#[semio_framework_async_macros::async_test]
async fn an_object_shows_its_fields_in_order_with_the_decimal_mark_of_the_language() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let object = &working.building_objects[0];
    for locale in [Locale::En, Locale::De] {
        let json = forest_object_panel(&ViewModel::new(locale, semio_ui_locale::Terminology::Native), &[object.id.as_str()]);
        for key in ["object.label", "object.typology", "object.origin.x", "object.orientation.z", "object.scale.y", "object.hidden", "object.locked", "object.primitives"] {
            assert!(json.contains(&format!("cad-play-inspector.{key}")), "{key}: {json}");
        }
        assert!(json.contains(&entry_text(object.origin[0], 3, "m", locale)), "{json}");
        let order: Vec<usize> = [".object\"", ".placement", ".styling", ".state", ".details"].iter().map(|key| json.find(&format!("cad-play-inspector{key}")).unwrap_or_else(|| panic!("{key} missing"))).collect();
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn several_objects_show_what_they_share_and_say_mixed_where_they_differ() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let ids: Vec<&str> = working.building_objects.iter().take(3).map(|object| object.id.as_str()).collect();
    for (locale, mixed) in [(Locale::En, "Mixed"), (Locale::De, "Verschieden")] {
        let json = forest_object_panel(&ViewModel::new(locale, semio_ui_locale::Terminology::Native), &ids);
        assert!(json.contains(mixed), "{json}");
        assert!(!json.contains("cad-play-inspector.measured"), "measures belong to one object");
    }
}

#[semio_framework_async_macros::async_test]
async fn an_object_is_measured_once_however_often_the_panel_is_drawn() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let (first, second) = (&working.building_objects[0], &working.building_objects[1]);
    let view_state = ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    let before = cad_measures_computed();
    for _ in 0..3 {
        forest_object_panel(&view_state, &[first.id.as_str()]);
    }
    assert_eq!(cad_measures_computed(), before + 1);
    forest_object_panel(&view_state, &[first.id.as_str(), second.id.as_str()]);
    assert_eq!(cad_measures_computed(), before + 1, "a selection that shows no measures takes none");
}
//#endregion 🔢️EntryLaws

/// ⚖️ LAW: a selected face of an object shows what it is, whose it is and its measures instead of the document summary; two
/// selected faces show their count and total area.
#[semio_framework_async_macros::async_test]
async fn a_selected_component_shows_its_measures() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let object = &working.building_objects[0];
    let english = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let one = format!("{}.face.0", object.id);
    let json = forest_object_panel(&english, &[one.as_str()]);
    for row in ["cad-play-inspector.component.kind", "cad-play-inspector.component.position", "cad-play-inspector.component.area", "Face"] {
        assert!(json.contains(row), "{row}: {json}");
    }
    assert!(!json.contains("Objects:"), "a component selection replaces the summary");
    let two = format!("{}.face.1", object.id);
    let both = forest_object_panel(&english, &[one.as_str(), two.as_str()]);
    assert!(both.contains("cad-play-inspector.component.count.face") && both.contains("cad-play-inspector.component.area"), "{both}");
}


#[semio_framework_async_macros::async_test]
async fn aec_estimates_require_the_exact_installed_roster_and_localize_the_authored_fields() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧫️fixtures/🔌️aec-contributions.json")).expect("AEC contribution fixture");
    let view = view(default_document(), CadPlayRuntime::default());
    let render = |locale, active: &[(String, String)]| {
        let labels = cad_labels(&ViewModel::new(locale, Terminology::Native));
        projected(build_properties_panel_with_computers(&view, labels, None, &TreeWindows::unhosted(), active).expect("AEC panel"))
    };
    for (index, row) in fixture.iter().enumerate() {
        let id = row["id"].as_str().unwrap();
        let name = row["module"].as_str().unwrap();
        let expected = (name.to_owned(), id.to_owned());
        let other = &fixture[(index + 1) % fixture.len()];
        let other_id = other["id"].as_str().unwrap();
        let probe = row["probe"].as_str().unwrap();
        let wire = serde_json::to_string(&[&row["contribution"]]).unwrap();
        let enabled = semio_s_artifact_cad_cad_inferences::accepted_cad_computer_stat_ids(&wire);
        assert_eq!(enabled, vec![expected]);
        let target = format!("cad-play-inspector.computer.{id}.{probe}");
        for (locale, lang) in [(Locale::En, "en"), (Locale::De, "de")] {
            let panel = render(locale, &enabled);
            assert!(panel.contains(row["label"][lang].as_str().unwrap()), "{panel}");
            assert!(panel.contains(&target), "{panel}");
            assert!(!panel.contains(&format!("cad-play-inspector.computer.{other_id}")), "{panel}");
        }
        let forest = &row["forest"];
        let output = forest["output"].as_str().unwrap();
        let target = format!("cad-play-inspector.computer.{id}.{output}");
        let labels = cad_labels(&ViewModel::new(Locale::En, Terminology::Native));
        let model = projected(build_properties_panel_with_computers(&crate::context::forest_view(), labels, None, &TreeWindows::unhosted(), &enabled).expect("forest AEC model"));
        assert!(model.contains(&target) && model.contains(forest["formatted"].as_str().unwrap()), "{model}");
        let forest_selection = forest["selection"].as_str().unwrap();
        let selected = view_with_interaction(forest_play_scene(), CadPlayRuntime::default(), selecting(&[forest_selection]));
        let selection = projected(build_properties_panel_with_computers(&selected, labels, None, &TreeWindows::unhosted(), &enabled).expect("forest AEC selection"));
        assert!(selection.contains(&target), "{selection}");
        let swapped = [(other["module"].as_str().unwrap().to_owned(), id.to_owned())];
        assert!(!render(Locale::En, &swapped).contains(&target));
    }
}
