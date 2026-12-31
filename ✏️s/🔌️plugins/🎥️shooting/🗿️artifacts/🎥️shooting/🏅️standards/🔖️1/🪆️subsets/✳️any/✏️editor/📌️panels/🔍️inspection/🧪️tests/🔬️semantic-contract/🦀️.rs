use crate::editor::shooting::config::ShootingConfig;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_contract::BuiltNode;
#[allow(unused_imports)]
use crate::editor::shooting::terminology::ShootingLabels;
#[allow(unused_imports)]
use crate::{editor::shooting::ui_helpers_and_io::shooting_action, editor::shooting::ui_helpers_and_io::ui_capacity_error, editor::shooting::ui_helpers_and_io::ui_label, editor::shooting::ui_helpers_and_io::ui_text, editor::shooting::ui_helpers_and_io::ui_value_list, editor::shooting::ui_helpers_and_io::ui_value_map, editor::shooting::ui_helpers_and_io::ui_value_text};
#[allow(unused_imports)]
use semio_plugin::ui_node_list;
#[allow(unused_imports)]
use crate::{ShootingShot, ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
#[allow(unused_imports)]
use semio_plugin::{plugin_app_close_prelude::Buildable, plugin_app_close_prelude::HasBase, plugin_app_close_prelude::HasChildren, plugin_app_close_prelude::InputKind, plugin_app_close_prelude::Trigger};
#[allow(unused_imports)]
use semio_plugin::tree_item;
#[allow(unused_imports)]
use semio_plugin::tree_item_desc;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
#[allow(unused_imports)]
use semio_ui_contract::input;
use crate::editor::shooting::panels::inspection::*;
use crate::editor::shooting::transient::ShootingTransient;

fn project(node: BuiltNode) -> serde_json::Value {
    let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("retire inspected semantic tree");
    serde_json::from_str(&text).expect("independent semantic JSON oracle")
}

fn view_state(locale: &str) -> semio_plugin::ViewModel {
    let locale = match locale {
        "en" => semio_ui_locale::Locale::En,
        "de" => semio_ui_locale::Locale::De,
        value => panic!("unexpected fixture locale {value}"),
    };
    semio_plugin::ViewModel { locale, ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) }
}

#[test]
fn shooting_semantic_panels_match_the_json_oracle() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️panels.json")).expect("neutral UI vectors");
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let cfg = ShootingConfig::default();
    for row in vectors["cases"].as_array().expect("locales") {
        let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state(row["locale"].as_str().expect("locale")));
        let node = render(&snapshot, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).expect("shot inspector");
        let fields = &node.children[0].children;
        let bindings: Vec<serde_json::Value> = [0, 7, 8].into_iter().map(|i| serde_json::to_value(&fields[i].children[0].bindings[0]).expect("independent binding oracle")).collect();
        let mut manual = snapshot.clone();
        manual.shots.iter_mut().for_each(|shot| shot.auto_fit = Some(false));
        let manual = render(&manual, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).expect("manually framed inspector");
        for (source, section, key) in [(&node, 1, "framedProjectionFields"), (&manual, 1, "projectionFields"), (&node, 4, "drawingFields")] {
            let actual: Vec<_> = source.children[section].children.iter().filter(|row| !row.children.is_empty()).map(|row| {
                let binding = serde_json::to_value(&row.children[0].bindings[0]).expect("field action");
                assert_eq!(binding["args"]["shotIds"][0], snapshot.active_shot_id);
                let field = &binding["args"]["field"];
                let checks = &vectors["numericLimits"][field.as_str().expect("field name")];
                if let semio_plugin::Component::Input(props) = &row.children[0].component {
                    assert!(props.number_range_is_valid(), "{field}: shared number range");
                    for (key, refused) in [("allow", false), ("refuse", true)] {
                        for value in checks[key].as_array().into_iter().flatten() {
                            let bound = props.limits.as_ref().expect("hard numeric bounds");
                            assert_eq!(bound.crossed(value.as_f64().unwrap()).is_some(), refused, "{field}: {value}");
                        }
                    }
                }
                field.clone()
            }).collect();
            assert_eq!(serde_json::Value::Array(actual), vectors[key]);
        }
        let tree = project(node);
        assert_eq!(tree["children"][0]["component"]["label"], row["shot"]);
        let fields = tree["children"][0]["children"].as_array().expect("shot fields");
        assert_eq!(serde_json::Value::Array(fields.iter().map(|field| field["component"]["label"].clone()).collect()), row["fields"]);
        for (index, binding) in bindings.iter().enumerate() {
            assert_eq!(binding["args"]["field"], vectors["editableFields"][index]);
            assert_eq!(binding["args"]["shotIds"][0], snapshot.active_shot_id);
            assert_eq!(binding["trigger"], "commit");
        }
    }
    for node in [crate::editor::shooting::modes::edit::windows::scene::render(&snapshot, &cfg, "select", semio_ui_locale::Locale::En, &ShootingTransient::default(), &[]).expect("editor scene"), crate::viewer::shooting::modes::view::windows::scene::render(&snapshot, crate::active_shot(&snapshot), semio_ui_locale::Locale::En).expect("viewer scene")] {
        let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assembled scene");
        let frame: serde_json::Value = serde_json::from_str(scene.frame_json.as_deref().expect("active frame")).expect("independent frame oracle");
        assert_eq!(frame, vectors["frame"]);
        project(node);
    }
    let node = crate::editor::shooting::modes::edit::windows::icon::render(&snapshot, &cfg, semio_ui_locale::Locale::En).expect("icon scene");
    let semio_plugin::Component::Surface(props) = &node.component else { panic!("icon surface") };
    let scene: semio_plugin::IconRenderScene = semio_ui_scene::decode(props).expect("packed icon");
    let request: serde_json::Value = serde_json::from_str(&scene.request_json).expect("independent icon request oracle");
    assert_eq!(request["assetUrl"], vectors["iconAssetUrl"]);
    project(node);
    let layers = &vectors["layers"];
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_owned();
    let mappings = layers["mappings"].as_array().expect("mappings").iter().map(|row| crate::ShootingLayerMapping {
        target: row["target"].as_str().map(str::to_owned),
        visible: row["visible"].as_bool().unwrap_or(true),
        ..crate::ShootingLayerMapping::new(text(&row["source"]))
    }).collect();
    let active = snapshot.active_shot_id.clone();
    let shot = snapshot.shots.iter_mut().find(|shot| shot.id == active).expect("active shot");
    shot.format = "svg".into();
    shot.drawing = Some(crate::ShootingDrawing { fill_style: "tones".into(), layer_mappings: mappings, ..Default::default() });
    let url = crate::active_asset(&snapshot).expect("active asset").url.clone();
    let report: Vec<String> = layers["report"].as_array().expect("report").iter().map(&text).collect();
    let read = ShootingTransient::default().with_report(&crate::editor::shooting::transient::layers_token(&url), &report, false, &[]);
    for row in vectors["cases"].as_array().expect("locales") {
        let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state(row["locale"].as_str().expect("locale")));
        for (key, transient) in [("unread", ShootingTransient::default()), ("read", read.clone())] {
            let node = render(&snapshot, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &transient).expect("layer inspector");
            let drawing = &node.children[4].children;
            let tail: Vec<_> = (drawing.len() - 2..drawing.len()).map(|index| serde_json::to_value(&drawing[index].children[0].bindings[0]).expect("field action")["args"]["field"].clone()).collect();
            assert_eq!(serde_json::Value::Array(tail), vectors["toneDrawingFields"]);
            let tree = project(node);
            let section = |index: usize| tree["children"][index]["children"].as_array().expect("section rows").clone();
            assert_eq!(tree["children"][6]["component"]["label"], row["sections"]["layers"]);
            assert_eq!(tree["children"][7]["component"]["label"], row["sections"]["styles"]);
            let mut switches = section(6);
            if key == "unread" {
                assert_eq!(switches.remove(0)["component"]["label"], row["reading"]);
            }
            let expected = layers[key]["switches"].as_array().expect("switches");
            assert_eq!(switches.len(), expected.len());
            for (actual, expected) in switches.iter().zip(expected) {
                assert_eq!(actual["component"]["label"], expected["label"]);
                assert_eq!(actual["children"][0]["component"]["on"], expected["on"]);
                assert_eq!(actual["children"][0]["bindings"][0]["args"]["field"], expected["field"]);
            }
            let styles: Vec<_> = section(7).iter().map(|entry| entry["component"]["label"].clone()).collect();
            assert_eq!(serde_json::Value::Array(styles), layers[key]["styles"]);
            let orphans = layers[key]["orphans"].as_array().cloned().unwrap_or_default();
            assert_eq!(tree["children"][8].is_null(), orphans.is_empty());
            for (index, orphan) in orphans.iter().enumerate() {
                assert_eq!(tree["children"][8]["component"]["label"], row["sections"]["orphans"]);
                let entry = section(8)[index].clone();
                assert_eq!(entry["component"]["label"], orphan["label"]);
                assert_eq!(entry["children"][0]["component"]["label"], row["remove"]);
                assert_eq!(entry["children"][0]["bindings"][0]["args"]["field"], orphan["field"]);
            }
        }
    }
    let token = crate::editor::shooting::transient::layers_token(&url);
    for (transient, asked) in [(ShootingTransient::default(), true), (read, false)] {
        let node = crate::editor::shooting::modes::edit::windows::scene::render(&snapshot, &cfg, "select", semio_ui_locale::Locale::En, &transient, &[]).expect("editor scene");
        let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assembled scene");
        let meshes: serde_json::Value = serde_json::from_str(&scene.meshes_json).expect("independent mesh oracle");
        let asks: Vec<_> = meshes.as_array().expect("meshes").iter().filter(|mesh| mesh["url"] == url.as_str()).map(|mesh| mesh["layersToken"].clone()).collect();
        assert_eq!(asks, [if asked { serde_json::Value::String(token.clone()) } else { serde_json::Value::Null }]);
        project(node);
    }
    snapshot.shots.clear();
    snapshot.active_shot_id.clear();
    for row in vectors["cases"].as_array().expect("locales") {
        let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state(row["locale"].as_str().expect("locale")));
        let tree = project(render(&snapshot, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).expect("empty inspector"));
        assert_eq!(tree["children"][0]["component"]["label"], row["summary"]);
    }
}

#[test]
fn assembly_inspector_binds_localized_per_model_controls() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let asset_id = snapshot.assets[0].id.clone();
    let second = crate::ShootingAsset { id: "order-test".into(), name: "Second model".into(), ..snapshot.assets[0].clone() };
    snapshot.shots[0].sources = Some(vec![
        crate::ShootingShotSource { asset_id: asset_id.clone(), opacity: Some(0.375), role: None },
        crate::ShootingShotSource { asset_id: second.id.clone(), opacity: None, role: Some("cutter".into()) },
    ]);
    snapshot.assets.push(second);
    for (locale, title, order) in [("en", "Source models", "Drawing order"), ("de", "Quellmodelle", "Zeichnungsreihenfolge")] {
        let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state(locale));
        let node = render(&snapshot, &ShootingConfig::default(), labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).expect("source inspector");
        let tree = project(node).to_string();
        assert!(tree.contains(title));
        assert!(tree.contains("sourceMode"));
        assert!(tree.contains(&format!("source:enabled:{asset_id}")));
        assert!(tree.contains(&format!("source:opacity:{asset_id}")));
        assert!(tree.contains(order));
        assert!(tree.contains(&format!("source:order:{asset_id}")));
        assert!(tree.contains("source:order:order-test"));
        assert!(tree.contains("0.375"));
    }
}

#[test]
fn editable_plane_and_camera_coordinates_preserve_precision_and_mixed_state() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/section-coordinates.json")).expect("neutral coordinate vectors");
    let section = |key: &str| serde_json::from_value::<crate::ShootingSection>({
        let mut value = fixture[key].clone();
        value["hatch"] = serde_json::json!("none");
        value
    }).expect("section coordinates");
    let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let primary = &mut snapshot.shots[0];
    primary.camera_id = None;
    primary.auto_fit = Some(false);
    primary.section = Some(section("primary"));
    let secondary = ShootingShot { id: "precision-second".into(), section: Some(section("secondary")), ..primary.clone() };
    snapshot.shots.push(secondary);
    let mut cfg = ShootingConfig::default();
    cfg.camera.position[0] = fixture["cameraEyeX"].as_f64().expect("camera X");
    let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state("en"));
    for mode in ["single", "multiple"] {
        cfg.selected_shot_ids = if mode == "multiple" { vec![snapshot.shots[0].id.clone(), "precision-second".into()] } else { Vec::new() };
        let node = render(&snapshot, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).expect("coordinate inspector");
        for expected in fixture["fields"].as_array().expect("coordinate field values") {
            let (field, binding) = node.children.iter().flat_map(|group| group.children.iter()).flat_map(|row| row.children.iter()).find_map(|control| {
                let semio_plugin::Component::Input(props) = &control.component else { return None };
                let binding = serde_json::to_value(control.bindings.iter().next()?).expect("field binding");
                (binding["args"]["field"] == expected["field"]).then_some((props, binding))
            }).expect("editable coordinate");
            assert_eq!(field.value.as_str(), expected[mode].as_str().expect("editable number"), "{} {mode}", expected["field"]);
            assert_eq!(binding["args"]["shotIds"].as_array().expect("shot targets").len(), if mode == "multiple" { 2 } else { 1 });
        }
        project(node);
    }
}

#[test]
fn large_assemblies_keep_reported_bounds_when_layer_names_reach_the_budget() {
    let mut transient = ShootingTransient::default();
    let names = (0..256).map(|name| format!("{name:03}{}", "x".repeat(253))).collect::<Vec<_>>();
    for index in 0..24 {
        let token = crate::editor::shooting::transient::layers_token(&format!("{index}.glb"));
        transient = transient.with_report(&token, &names, false, &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    }
    assert_eq!(transient.models.len(), 24);
    assert!(transient.models.first().unwrap().truncated);
    assert!(transient.models.last().is_some_and(|model| !model.truncated));
    assert!(transient.models.iter().all(|model| model.bounds == Some([0.0, 0.0, 0.0, 1.0, 1.0, 1.0])));
    assert!(transient.models.iter().flat_map(|model| &model.layers).map(|name| name.len() + std::mem::size_of::<String>()).sum::<usize>() <= 128 * 1024);
}

#[test]
fn active_asset_has_absolute_axis_controls_in_both_locales(){
 let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();
 let snapshot=crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
 for locale in ["en","de"] {
  let labels=crate::editor::shooting::terminology::shooting_play_labels(&view_state(locale));
  let tree=project(render(&snapshot,&ShootingConfig::default(),labels,&semio_plugin::TreeWindows::unhosted(),&ShootingTransient::default()).unwrap()).to_string();
  for field in ["positionX","positionY","positionZ","scaleX","scaleY","scaleZ"] {assert!(tree.contains(&format!("shooting-play-inspector.asset.{field}.input")),"{locale}: {field}");}
 }
}

#[test]
fn section_controls_match_the_entire_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/section-selection.json")).expect("section selection vectors");
    for case in vectors["cases"].as_array().unwrap() {
        let mut snapshot = crate::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
        let original = snapshot.shots[0].clone();
        snapshot.shots = case["sections"].as_array().unwrap().iter().enumerate().map(|(index, normal)| {
            let mut shot = original.clone();
            shot.id = format!("selection-{index}");
            shot.section = if normal.is_null() { None } else { Some(serde_json::from_value(serde_json::json!({"origin": [0, 0, 0], "normal": normal, "hatch": "none"})).unwrap()) };
            shot
        }).collect();
        let mut cfg = ShootingConfig::default();
        cfg.selected_shot_ids = snapshot.shots.iter().map(|shot| shot.id.clone()).collect();
        for locale in ["en", "de"] {
            let labels = crate::editor::shooting::terminology::shooting_play_labels(&view_state(locale));
            let node = render(&snapshot, &cfg, labels, &semio_plugin::TreeWindows::unhosted(), &ShootingTransient::default()).unwrap();
            let rows = &node.children[3].children;
            let semio_plugin::Component::Select(preset) = &rows[0].children[0].component else { panic!("section preset") };
            assert_eq!(preset.value.as_str(), case["value"].as_str().unwrap(), "{case}");
            let binding = serde_json::to_value(&rows[0].children[0].bindings[0]).unwrap();
            assert_eq!(binding["args"]["shotIds"].as_array().unwrap().len(), snapshot.shots.len());
            for row in rows.iter().skip(1) {
                let binding = serde_json::to_value(&row.children[0].bindings[0]).unwrap();
                assert_eq!(binding["args"]["shotIds"].as_array().unwrap().len(), snapshot.shots.len());
            }
            let tree = project(node).to_string();
            for field in ["sectionHatch", "sectionFill", "sectionOriginX", "sectionOriginY", "sectionOriginZ", "sectionNormalX", "sectionNormalY", "sectionNormalZ"] {
                assert_eq!(tree.contains(&format!("shooting-play-inspector.shot.{field}.input")), case["fields"].as_bool().unwrap(), "{case}: {field}");
            }
            assert_eq!(tree.contains("shooting-play-inspector.shot.sectionRemove.input"), case["remove"].as_bool().unwrap(), "{case}");
        }
    }
}
