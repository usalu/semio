//! 🔬️ View command laws over the neutral step fixture.
use semio_s_artifact_draw_drawing_editor_commands::view_window::apply;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;

#[test]
fn view_commands_follow_the_neutral_steps() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut config = DrawingCanvasWindowConfig::default();
    for step in fixture["steps"].as_array().unwrap() {
        let command = step["command"].as_str().unwrap();
        let changed = apply(&mut config, command, step["pressed"].as_bool(), step["value"].as_f64(), step["hasSelection"].as_bool().unwrap()).unwrap();
        assert_eq!(changed, step["changed"].as_bool().unwrap(), "{command}");
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&config)).unwrap();
        for (key, expected) in step["expected"].as_object().unwrap() {
            match expected.as_object() {
                Some(viewport) => for (axis, value) in viewport { assert_eq!(actual[key][axis].as_f64(), value.as_f64(), "{command} {key}.{axis}"); },
                None if expected.is_number() => assert_eq!(actual[key].as_f64(), expected.as_f64(), "{command} {key}"),
                None => assert_eq!(&actual[key], expected, "{command} {key}"),
            }
        }
    }
    for spacing in fixture["refusedSpacings"].as_array().unwrap() {
        assert!(apply(&mut config, "setGridSpacing", None, spacing.as_f64(), false).is_err(), "{spacing}");
    }
}
