//! 🔬️ The shared new-drawing cases; `serde_json` independently reads the published request.

use semio_s_artifact_draw_drawing_editor_commands::{created, request, NewDrawing, NewDrawingAnswer};
use semio_framework_pack_json::to_json_string;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the shared new-drawing cases")
}

#[test]
fn typed_sizes_become_one_create_write() {
    let fixture = fixture();
    let mutation_id = fixture["mutationId"].as_str().expect("a mutation id");
    for case in fixture["requests"].as_array().expect("requests") {
        let (args, outcome) = (&case["args"], &case["outcome"]);
        let payload = NewDrawing { preset: args["preset"].as_str().expect("preset").into(), width: args["width"].as_f64().expect("width"), height: args["height"].as_f64().expect("height"), name: args["name"].as_str().expect("name").into() };
        match request(&payload, mutation_id) {
            Err(code) => assert_eq!(outcome["fault"], code, "{}", case["name"]),
            Ok(None) => assert_eq!(outcome["dialog"], "newDrawing", "{}", case["name"]),
            Ok(Some(published)) => {
                let published: serde_json::Value = serde_json::from_str(&to_json_string(&published)).expect("JSON");
                let write = &published["writes"][0];
                assert_eq!(write["name"], outcome["name"], "{}", case["name"]);
                for edge in ["width", "height"] {
                    assert_eq!(write["inputs"]["artboard"][edge].as_f64(), outcome[edge].as_f64(), "{}", case["name"]);
                }
            }
        }
    }
}

#[test]
fn answers_open_the_kept_drawing_or_name_why_not() {
    for case in fixture()["answers"].as_array().expect("answers") {
        let payload = NewDrawingAnswer { ok: case["ok"].as_bool().expect("ok"), value: case["value"].to_string(), code: case["code"].as_str().expect("code").into() };
        match created(&payload) {
            Ok(document_id) => assert_eq!(case["outcome"]["open"], document_id, "{}", case["name"]),
            Err(code) => assert_eq!(case["outcome"]["fault"], code, "{}", case["name"]),
        }
    }
}
