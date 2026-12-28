//! 📏️ Ruler guide drag cases shared with TypeScript.
use super::*;
use serde_json::Value;

fn axis(value: &Value) -> usize {
    usize::from(value.as_str() == Some("y"))
}

#[test]
fn guide_drags_match_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let number = |value: &Value| value.as_f64().unwrap();
    let flag = |value: &Value| value.as_bool().unwrap();
    let pointer = |value: &Value| CanvasGuidePointer { point: [number(&value["x"]), number(&value["y"])], alt: flag(&value["alt"]), shift: flag(&value["shift"]) };
    let scene = |patch: &Value| {
        let field = |key: &str| patch.get(key).unwrap_or(&fixture["scene"][key]);
        CanvasGuideScene {
            camera: [number(&field("camera")["x"]), number(&field("camera")["y"]), number(&field("camera")["zoom"])],
            size: [number(field("width")), number(field("height"))],
            insets: [number(&field("insets")["left"]), number(&field("insets")["top"])],
            rulers: flag(field("rulers")),
            visible: flag(field("visible")),
            view_locked: flag(field("viewLocked")),
            guides: field("guides").as_array().unwrap().iter().map(|guide| CanvasGuide { id: guide["id"].as_str().unwrap().into(), axis: axis(&guide["axis"]), position: number(&guide["position"]), locked: flag(&guide["locked"]) }).collect(),
        }
    };
    let expected = |command: &Value| {
        let args = &command["args"];
        command["action"].as_str().map(|action| match action {
            "addGuide" => CanvasGuideCommand::Add { axis: axis(&args["axis"]), value: number(&args["value"]) },
            "moveGuide" => CanvasGuideCommand::Move { id: args["id"].as_str().unwrap().into(), axis: axis(&args["axis"]), value: number(&args["value"]) },
            _ => CanvasGuideCommand::Remove { id: args["id"].as_str().unwrap().into() },
        })
    };
    for case in fixture["cases"].as_array().unwrap() {
        let scene = scene(&case["scene"]);
        let drag = canvas_guide_press(pointer(&case["press"]), &scene);
        assert_eq!(drag.is_some(), flag(&case["grabbed"]), "{}", case["name"]);
        let Some(mut drag) = drag else { continue };
        for sample in case["moves"].as_array().unwrap() {
            drag = canvas_guide_move(drag, pointer(sample), &scene);
        }
        assert_eq!(canvas_guide_release(drag), expected(&case["command"]), "{}", case["name"]);
    }
    for case in fixture["entries"].as_array().unwrap() {
        let entry = canvas_guide_entry([number(&case["x"]), number(&case["y"])], &scene(&Value::Null));
        assert_eq!(entry.is_some(), flag(&case["opened"]), "{}", case["name"]);
        if let Some(entry) = entry {
            assert_eq!(canvas_guide_enter(&entry, case["text"].as_str().unwrap()), expected(&case["command"]), "{}", case["name"]);
        }
    }
}
