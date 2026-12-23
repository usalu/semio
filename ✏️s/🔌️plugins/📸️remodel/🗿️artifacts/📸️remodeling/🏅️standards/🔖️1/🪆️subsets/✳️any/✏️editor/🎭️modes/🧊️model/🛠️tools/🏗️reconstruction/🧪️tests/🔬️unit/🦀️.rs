use super::*;

const RUN_SCHEMA: &str = include_str!("../../../../../../🧵️reconstruction-session/🔣️.json");

#[test]
fn the_tool_declares_the_mutating_run_under_its_schema_id_and_label() {
    let schema: serde_json::Value = serde_json::from_str(RUN_SCHEMA).unwrap();
    let table = &schema["x-semio-toolRun"];
    let tool = definition();
    assert_eq!(tool.id, table["toolId"]);
    assert_eq!(tool.label, LocalizedLabel::native(table["label"]["en"].as_str().unwrap(), table["label"]["de"].as_str().unwrap()));
    assert_eq!(tool.keys, None, "the framework chords drive the run, never a tool-local binding");
    let run = tool.run.expect("the reconstruction tool declares its run");
    assert!(run.mutating, "a reconstruction result is document content");
    assert_eq!(run, reconstruction_run_definition());
    run.validate().expect("the run definition is valid");
}

#[test]
fn every_tick_refreshes_the_windows_that_show_the_run() {
    use crate::editor::remodeling::modes::{capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES, model::windows::model::REMODELING_PLAY_WINDOW_MAIN};
    let schema: serde_json::Value = serde_json::from_str(RUN_SCHEMA).unwrap();
    let windows = definition().run.expect("run").windows;
    assert_eq!(windows, [REMODELING_PLAY_WINDOW_MAIN, REMODELING_PLAY_WINDOW_FRAMES]);
    assert_eq!(serde_json::json!(windows), schema["x-semio-toolRun"]["windows"]);
}
