//! 🧫️ The shared Canvas2d gumball dispatch corpus (`🧫️fixtures/🧫️gumball-dispatch`) replayed through the wgpu twin — the
//! very cases React's `🧪️tests/🧪️gumball-dispatch` replays: the handle a press grabs and every dispatch the gesture sends,
//! numbers within the corpus tolerance.

use semio_renderer_wgpu_scene_state::{GumballHandle, GumballView};
use serde_json::{Value, json};
use super::{GumballMeta, begin, cancel, drag, handle_at, parse_meta, release};

pub const CORPUS: &str = include_str!("../🧫️fixtures/🧫️gumball-dispatch/🔣️.json");

/// 🏷️ A handle's corpus name (`moveX`, …).
fn handle_name(kind: GumballHandle) -> &'static str {
    match kind {
        GumballHandle::MoveBody => "moveBody",
        GumballHandle::MoveX => "moveX",
        GumballHandle::MoveY => "moveY",
        GumballHandle::Rotate => "rotate",
        GumballHandle::ScaleX => "scaleX",
        GumballHandle::ScaleY => "scaleY",
        GumballHandle::ScaleUniform => "scaleUniform",
    }
}

pub fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or_else(|| panic!("{key} is a number: {value}"))
}

pub fn view(case: &Value) -> GumballView {
    GumballView { camera_x: number(&case["camera"], "x"), camera_y: number(&case["camera"], "y"), zoom: number(&case["camera"], "zoom"), width: number(&case["viewport"], "width"), height: number(&case["viewport"], "height") }
}

/// ▶️ One case through the twin: the handle the press grabs and every dispatch as `{action, args}`.
pub fn replay(case: &Value) -> (Value, Vec<Value>) {
    let meta: GumballMeta = serde_json::from_value(case["layer"]["gumball"].clone()).expect("the corpus gumball decodes");
    let view = view(case);
    let (press_x, press_y) = (number(&case["press"], "x"), number(&case["press"], "y"));
    let Some(kind) = handle_at(&meta, &view, press_x, press_y) else { return (Value::Null, Vec::new()) };
    let mut gesture = begin(&meta, kind, press_x, press_y);
    let mut dispatches = Vec::new();
    for event in case["events"].as_array().expect("events") {
        match event["kind"].as_str() {
            Some("cancel") => {
                dispatches.extend(cancel(&gesture, if event["reason"] == "blur" { "blur" } else { "captureLost" }));
                break;
            }
            Some("release") => {
                dispatches.extend(release(&gesture, &view, number(event, "x"), number(event, "y")));
                break;
            }
            _ => dispatches.extend(drag(&mut gesture, &view, number(event, "x"), number(event, "y"))),
        }
    }
    (Value::from(handle_name(kind)), dispatches.into_iter().map(|dispatch| json!({ "action": dispatch.verb, "args": dispatch.args() })).collect())
}

pub fn assert_close(actual: &Value, expected: &Value, tolerance: f64, path: &str) {
    match expected {
        Value::Number(expected) => {
            let (actual, expected) = (actual.as_f64().unwrap_or_else(|| panic!("{path}: {actual} is no number")), expected.as_f64().expect("a finite expectation"));
            assert!((actual - expected).abs() <= tolerance, "{path}: {actual} vs {expected}");
        }
        Value::Array(expected) => {
            let actual = actual.as_array().unwrap_or_else(|| panic!("{path}: {actual} is no array"));
            assert_eq!(actual.len(), expected.len(), "{path}: {actual:?} vs {expected:?}");
            for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert_close(actual, expected, tolerance, &format!("{path}[{index}]"));
            }
        }
        Value::Object(expected) => {
            let actual = actual.as_object().unwrap_or_else(|| panic!("{path}: {actual} is no object"));
            assert_eq!(actual.keys().collect::<std::collections::BTreeSet<_>>(), expected.keys().collect::<std::collections::BTreeSet<_>>(), "{path}: the same keys");
            for (key, expected) in expected {
                assert_close(&actual[key], expected, tolerance, &format!("{path}.{key}"));
            }
        }
        expected => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn the_shared_gumball_corpus_replays_exactly_as_react_does() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("the corpus parses");
    let tolerance = number(&corpus, "tolerance");
    let cases = corpus["cases"].as_array().expect("cases");
    assert!(cases.len() >= 20, "the corpus covers every handle, phase and liveness");
    for case in cases {
        let name = case["name"].as_str().expect("a named case");
        let (handle, dispatches) = replay(case);
        assert_eq!(handle, case["expect"]["handle"], "{name}: the pressed handle");
        assert_close(&Value::Array(dispatches), &case["expect"]["dispatches"], tolerance, name);
    }
}

#[test]
fn a_meta_layer_parses_only_when_active() {
    let armed = r#"[{"id":"meta:utility","role":"meta","utility":"transform"},{"id":"meta:gumball","role":"meta","gumball":{"active":true,"liveDispatch":true,"pivotLayer":[3,4],"selectionIds":["a"],"config":{"moveAxes":true,"rotate":false,"scaleAxes":true,"scaleUniform":false}}}]"#;
    let meta = parse_meta(armed).expect("an active gumball parses");
    assert!(meta.live_dispatch && meta.model_to_layer.is_none() && meta.pivot_layer == [3.0, 4.0]);
    assert!(parse_meta(&armed.replace("\"active\":true", "\"active\":false")).is_none(), "an inactive gumball is not armed");
    assert!(parse_meta("[]").is_none() && parse_meta("not json").is_none());
}

pub const BODY_CORPUS: &str = include_str!("../🧫️fixtures/🧫️gumball-body/🔣️.json");

/// 🧱️ The shared body corpus (`🧫️fixtures/🧫️gumball-body`) replayed through the wgpu twin: the same presses grab the same
/// handle or body, and the same drag streams and commits the same offset of both axes.
#[test]
fn the_shared_body_corpus_grabs_and_moves_exactly_as_react_does() {
    let corpus: Value = serde_json::from_str(BODY_CORPUS).expect("body corpus");
    let view = view(&corpus);
    let meta: GumballMeta = serde_json::from_value(corpus["layer"]["gumball"].clone()).expect("meta");
    for case in corpus["cases"].as_array().expect("cases") {
        let mut armed = meta.clone();
        if let Some(config) = case.get("config") {
            armed.config = serde_json::from_value(config.clone()).expect("config");
        }
        let grabbed = handle_at(&armed, &view, number(&case["press"], "x"), number(&case["press"], "y")).map_or(Value::Null, |kind| Value::from(handle_name(kind)));
        assert_eq!(grabbed, case["handle"], "{}", case["name"]);
    }
    let drag_case = &corpus["drag"];
    let (press, release_at) = (&drag_case["press"], &drag_case["release"]);
    let mut gesture = begin(&meta, GumballHandle::MoveBody, number(press, "x"), number(press, "y"));
    let streamed = drag(&mut gesture, &view, number(release_at, "x"), number(release_at, "y")).expect("a stream tick");
    assert_close(&json!({ "action": streamed.verb, "args": streamed.args() }), &drag_case["stream"], 1e-9, "stream");
    let committed = release(&gesture, &view, number(release_at, "x"), number(release_at, "y")).expect("a commit");
    assert_close(&json!({ "action": committed.verb, "args": committed.args() }), &drag_case["commit"], 1e-9, "commit");
}

#[test]
fn first_drag_ghost_projects_only_matching_circle_bodies() {
    let drag = semio_renderer_wgpu_scene_state::CanvasPickDrag { action: "translateSelection".into(), ids: vec!["handle:a".into()], from_x: 20.0, from_y: 10.0, pointer_x: 260.0, pointer_y: 200.0 };
    let layers = vec![json!({"id":"shape","pickId":"handle:a","kind":"circle","x":10.0,"y":0.0,"width":20.0,"height":20.0}), json!({"id":"other","kind":"circle","x":0.0,"y":0.0,"width":2.0,"height":2.0})];
    let ghosts = super::pick_drag_ghosts(&layers, &drag, semio_ui_theme::geometry::Rect::new(10.0, 20.0, 400.0, 300.0), (5.0, -3.0, 2.0));
    assert_eq!(ghosts, vec![super::CanvasPickGhost { from: [240.0, 196.0], to: [260.0, 200.0], radius: 20.0 }]);
}
