//! 🧪️ Checks Esri ASCII Grid admission, raster alignment and Terrain mutation publication.

use super::*;
use crate::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
use semio_framework_value::ToValue;
use semio_plugin::{ArtifactEditor, Effect, HistoryView};
use semio_framework_test_fixtures::fixture_text;

static SLOPE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🔼️slope.asc"));
#[test]
fn esri_ascii_picker_routes_the_result_to_one_invertible_terrain_edit() {
    use protocol::ColdMutation;

    let before = GisTerrainSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&before, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let picked = handle(&ImportElevationGrid::from_action(&DslValue::Null).unwrap(), &doc, &cfg).unwrap();
    assert!(matches!(picked.effects.as_slice(), [Effect::RequestFileOpen { accept, read_as: Some(kind), import_action, max_file_bytes: Some(MAX_PICK_BYTES), multiple: false, .. }] if accept == ".asc,.xyz,.hgt,.tif,.tiff,.png" && kind == "dataUrl" && import_action == FILE_ACTION));
    let mut args = Some(DslValue::object([
        ("payload".into(), (*SLOPE).to_value()),
        ("name".into(), "slope.asc".to_value()),
        ("chunk".into(), 0_u32.to_value()),
        ("chunkCount".into(), 1_u32.to_value()),
    ]));
    let command = Gis3dPlayApp::command_from_action(FILE_ACTION, &mut args, &mut None).unwrap();
    assert!(matches!(command, Gis3dCommand::ImportElevationGridFile(_)));
    assert_eq!(args.as_ref().and_then(|args| args.get("payload")).and_then(DslValue::as_str), Some(""));
    let emit = command.dispatch(&doc, &cfg).unwrap();
    let [mutation] = emit.artifact_mutations.as_slice() else { panic!("expected exactly one artifact mutation") };
    let next = protocol::apply_diff_cold(&mutation.diff(&before).into_parts().0, &before).unwrap();
    assert_eq!(next.elevation_source, Some(ascii_grid::decode(*SLOPE).unwrap()));
    let [undo]: [GisTerrainMutation; 1] = mutation.inverse(&before).unwrap().try_into().expect("one inverse");
    let restored = protocol::apply_diff_cold(&undo.diff(&next).into_parts().0, &next).unwrap();
    assert_eq!(restored, before);
}

/// 🎥️ A surface import asks the importing window to fit the new grid; an overlay import leaves its camera alone.
#[test]
fn only_surface_imports_frame_the_terrain_as_the_neutral_fixture_states() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🎮️commands/📥️import-elevation/🧪️tests/🧫️fixtures/🎥️framing.json")).unwrap();
    let before = GisTerrainSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&before, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    for case in fixture["cases"].as_array().unwrap() {
        let mut args = Some(DslValue::from(&case["args"]));
        let command = Gis3dPlayApp::command_from_action(case["action"].as_str().unwrap(), &mut args, &mut None).unwrap();
        let emit = command.dispatch(&doc, &cfg).unwrap();
        let framed = emit.effects.iter().any(|effect| matches!(effect, Effect::DispatchAction { action, .. } if action == "fitTerrainView"));
        assert_eq!(framed, case["frames"].as_bool().unwrap(), "{}", case["name"]);
        assert!(emit.window_config_mutations.is_empty(), "{}: the camera moves through the fit view action only", case["name"]);
    }
}
