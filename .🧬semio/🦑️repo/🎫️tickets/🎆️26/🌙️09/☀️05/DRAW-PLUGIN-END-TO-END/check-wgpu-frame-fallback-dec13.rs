
struct Lane { lane: String, bytes: usize, hash: String }

struct Canvas {
    snapshot: Option<()>,
    layers_json: String,
    overlay_layers_json: Option<String>,
    lanes: Vec<Lane>,
}

struct UiComponentSceneNode { canvas_2d: Option<Canvas> }

impl Canvas {
    fn folded_layers_json(&self) -> std::borrow::Cow<'_, str> {
        fold_layers_json(&self.layers_json, self.overlay_layers_json.as_deref())
    }
}

fn main() {
    let source = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let data: serde_json::Value = serde_json::from_slice(&source).unwrap();
    let cases = data["cases"].as_array().unwrap();
    let mut failures = Vec::new();
    for case in cases {
        let layers_json = case["base"].to_string();
        let base_hash = ui_scene::scene_lane_hash(&layers_json);
        let leading = serde_json::json!([{"id":"frame","role":"meta","utility":"transformMove"}]);
        let overlay = if case["kind"] == "array" {
            leading
        } else {
            serde_json::json!({"kind":"canvas-frame-v1", "baseHash":base_hash, "leading":leading,"patches":[],"trailing":[]})
        };
        let lane = Lane {
            lane: "layers".into(),
            bytes: layers_json.len() + usize::from(case["wrongBytes"] == true),
            hash: if case["wrongDigest"] == true { "0000000000000000".into() } else { base_hash },
        };
        let scene = UiComponentSceneNode { canvas_2d: Some(Canvas {
            snapshot: (case["snapshot"] == true).then_some(()),
            layers_json,
            overlay_layers_json: Some(overlay.to_string()),
            lanes: vec![lane],
        }) };
        let actual = canvas_active_utility(&scene);
        let expected = case["expected"].as_str();
        if actual.as_deref() != expected {
            failures.push(format!("{} expected {expected:?}, got {actual:?}",case["name"]));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("{} typed frame boundary cases passed",cases.len());
}
