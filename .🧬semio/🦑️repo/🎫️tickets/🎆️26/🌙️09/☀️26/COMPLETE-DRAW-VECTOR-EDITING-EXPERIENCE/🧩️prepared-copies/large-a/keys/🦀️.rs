use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::keys::{scene_delta, SceneKeyScan, SceneKeys};
use serde_json::{json, Value};

fn layer(id: String, kind: &str, x: usize, content: Value) -> Value {
    let mut layer = json!({"id":id,"name":"layer","kind":kind,"visible":true,"locked":false,"opacity":1,"blendMode":"normal","transform":{"x":x,"y":0,"scaleX":1,"scaleY":1,"shear":0,"rotation":0},"attributes":{"fillRule":"nonzero","fill":{"kind":"solid","color":[1,0,0,1]}}});
    for (key, value) in content.as_object().unwrap() {
        layer[key] = value.clone();
    }
    layer
}

fn document(case: &Value, moved: Option<usize>) -> DrawingSnapshot {
    let [roots, children, segments] = ["roots", "children", "segments"].map(|key| case[key].as_u64().unwrap() as usize);
    let leaf = |id: String, x: usize| {
        if segments == 0 {
            layer(id, "shape", x, json!({"shapeKind":"rect","rect":{"x":0,"y":0,"width":2,"height":1}}))
        } else {
            let lines: Vec<Value> = (0..segments).map(|at| if at == 0 { json!({"kind":"move","to":[0,0]}) } else { json!({"kind":"line","to":[at, x]}) }).collect();
            layer(id, "path", x, json!({"segments":lines}))
        }
    };
    let layers: Vec<Value> = (0..roots)
        .map(|root| {
            let x = usize::from(moved == Some(root));
            if children == 0 {
                leaf(format!("root-{root}"), x)
            } else {
                layer(format!("root-{root}"), "group", 0, json!({"isolation":false,"children":(0..children).map(|at| leaf(format!("leaf-{root}-{at}"), if at + 1 == children { x } else { 0 })).collect::<Vec<_>>()}))
            }
        })
        .collect();
    serde_json::from_value(json!({"schema":"drawing.document","id":"document","layers":layers,"assets":{}})).unwrap()
}

fn scan(document: &DrawingSnapshot, step_cost: u64) -> (SceneKeys, usize) {
    let mut scan = SceneKeyScan::new(65_536, 65_536);
    for steps in 1..1_000_000 {
        let (done, cost) = scan.step(document);
        assert!(cost <= step_cost, "a step spent {cost} units");
        if done {
            return (scan.finish(), steps);
        }
    }
    panic!("the key scan did not terminate")
}

#[test]
fn a_large_drawing_is_keyed_in_bounded_steps_and_one_edit_dirties_one_root() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔑️keys/🔣️.json")).unwrap();
    let step_cost = fixture["stepCost"].as_u64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let layers = case["layers"].as_u64().unwrap() as usize;
        let (before, steps) = scan(&document(case, None), step_cost);
        assert!(!before.refused && before.layers == layers && steps > layers, "{}", case["name"]);
        assert_eq!(before.roots.len() as u64, case["roots"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(scan(&document(case, None), step_cost).0.roots, before.roots, "{}", case["name"]);
        let edited = case["edited"].as_u64().unwrap() as usize;
        let delta = scene_delta(&before, &scan(&document(case, Some(edited)), step_cost).0).unwrap();
        assert_eq!((delta.roots, delta.geometry), (vec![edited], true), "{}", case["name"]);
    }
}
