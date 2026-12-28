use super::*;
use semio_s_artifact_raster_raster_model::RasterTransform;
use semio_plugin::ViewModel;

fn body(name: &str, locked: bool) -> String {
    let layer = RasterLayerNode::Pixel { id: "pixel-1".into(), name: name.into(), visible: true, locked, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(64), height: Some(64), image_key: None, content: None, style: None };
    let document = RasterDocument { layers: vec![layer], ..Default::default() };
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let node = render(&document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS)).expect("render the raster layer tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the raster layer tree")
}

/// ✏️ Editable rows carry the `patchLayer` name commit the tree renames through; locked rows carry none.
#[test]
fn editable_rows_rename_in_place_and_locked_rows_do_not() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✏️rename/🔣️.json")).expect("rename fixture");
    let action = fixture["action"].as_str().expect("action");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let renamable = case["renamable"].as_bool().expect("renamable");
        let json = body(name, case["locked"].as_bool().expect("locked"));
        assert_eq!(json.contains(action), renamable, "{name}: {json}");
    }
}
