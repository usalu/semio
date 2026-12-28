use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::preparation::testkit;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneError, DocumentSceneJob, DocumentSceneLimits, DocumentScenePlan, SCENE_INDEX_DOMAIN, SCENE_SEGMENT_DOMAIN};
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🐘️large/🔣️.json")).unwrap()
}

fn layer(id: String, kind: &str, transform: Value, content: Value) -> Value {
    let mut layer = json!({"id":id,"name":"layer","kind":kind,"visible":true,"locked":false,"opacity":1,"blendMode":"normal","transform":transform,"attributes":{"fillRule":"nonzero","fill":{"kind":"solid","color":[1,0,0,1]}}});
    for (key, value) in content.as_object().unwrap() {
        layer[key] = value.clone();
    }
    layer
}

fn document(layers: usize, group_size: usize, group: &Value) -> DrawingSnapshot {
    let leaf = |at: usize| layer(format!("layer-{at}"), "shape", json!({"x":at % 1000,"y":at / 1000,"scaleX":1,"scaleY":1,"shear":0,"rotation":0}), json!({"shapeKind":"rect","rect":{"x":0,"y":0,"width":2,"height":1}}));
    let roots: Vec<Value> = if group_size == 0 {
        (0..layers).map(leaf).collect()
    } else {
        (0..layers.div_ceil(group_size)).map(|at| layer(format!("group-{at}"), "group", group.clone(), json!({"isolation":false,"children":(at * group_size..layers.min((at + 1) * group_size)).map(leaf).collect::<Vec<_>>()}))).collect()
    };
    serde_json::from_value(json!({"schema":"drawing.document","id":"document","layers":roots,"assets":{}})).unwrap()
}

fn limits(nodes: usize) -> DocumentSceneLimits {
    DocumentSceneLimits { max_nodes: nodes, max_segments: SCENE_SEGMENT_DOMAIN, max_references: SCENE_INDEX_DOMAIN, ..Default::default() }
}

/// 🎟️ Drives the job with one fresh, fixed grant per turn; the wallet asserts that every receipt and every heap request stays inside it.
fn prepare(document: &DrawingSnapshot, limits: DocumentSceneLimits, items: usize) -> Result<DocumentScenePlan, DocumentSceneError> {
    let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: 1 << 27, maximum_capacity_bytes: 1 << 27, maximum_release_bytes: 1 << 27, maximum_depth: 64 };
    let mut job = DocumentSceneJob::new(document, limits)?;
    let (mut layers, mut work, mut result) = (0, 0, None);
    for _ in 0..20_000_000_usize {
        let mut wallet = testkit::Wallet::from_grant(grant, 1);
        match wallet.turn_effect(items, |ledger, effect| job.advance(items, ledger, effect)) {
            Ok(progress) => {
                assert!(progress.layers >= layers && progress.work >= work && progress.work - work <= items as u64, "progress went backwards or past its grant");
                (layers, work) = (progress.layers, progress.work);
                if progress.done {
                    result = Some(job.result());
                    break;
                }
            }
            Err(error) => {
                result = Some(Err(error));
                break;
            }
        }
    }
    let (mut closing, plan) = job.into_retirement();
    semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(closing, 1);
    drop(plan);
    result.expect("preparation did not terminate")
}

#[test]
fn large_drawings_are_prepared_whole_in_funded_turns() {
    let fixture = fixture();
    let items = fixture["items"].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap() {
        let (layers, group_size, nodes) = (case["layers"].as_u64().unwrap() as usize, case["groupSize"].as_u64().unwrap() as usize, case["nodes"].as_u64().unwrap() as usize);
        let document = document(layers, group_size, &fixture["group"]);
        let plan = prepare(&document, limits(nodes), items).unwrap();
        assert_eq!(plan.nodes.len(), nodes, "{}", case["name"]);
        let leaves: Vec<&str> = plan.nodes.iter().map(|node| node.id.as_str()).filter(|id| id.starts_with("layer-")).collect();
        assert!(leaves.len() == layers && leaves.iter().enumerate().all(|(at, id)| **id == format!("layer-{at}")), "{}: a layer is missing or out of order", case["name"]);
        let expected: Vec<f64> = serde_json::from_value(case["last"].clone()).unwrap();
        assert_eq!(plan.nodes.last().unwrap().transform.to_vec(), expected, "{}", case["name"]);
    }
}

#[test]
fn a_drawing_past_the_node_limit_is_refused_and_never_cut() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap().iter().take(3) {
        let document = document(case["layers"].as_u64().unwrap() as usize, case["groupSize"].as_u64().unwrap() as usize, &fixture["group"]);
        assert!(prepare(&document, limits(case["nodes"].as_u64().unwrap() as usize - 1), 1024).is_err(), "{}", case["name"]);
    }
    assert!(DocumentSceneJob::new(&document(1, 0, &fixture["group"]), limits(SCENE_INDEX_DOMAIN + 1)).is_err());
}

#[test]
fn a_repeated_identity_is_found_among_ten_thousand_layers() {
    let mut value = serde_json::to_value(document(10_000, 0, &fixture()["group"])).unwrap();
    value["layers"][9_999]["id"] = json!("layer-17");
    assert!(prepare(&serde_json::from_value(value).unwrap(), limits(10_000), 1024).is_err());
}

#[test]
#[ignore = "release bench: repo cargo --configuration=release -- test -p semio-s-artifact-draw-drawing-scene-tests large_preparation_bench -- --ignored --nocapture"]
fn large_preparation_bench() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let document = document(case["layers"].as_u64().unwrap() as usize, case["groupSize"].as_u64().unwrap() as usize, &fixture["group"]);
        let started = std::time::Instant::now();
        let plan = prepare(&document, limits(case["nodes"].as_u64().unwrap() as usize), 1024).unwrap();
        println!("{}: {} nodes in {:?}", case["name"], plan.nodes.len(), started.elapsed());
    }
}
