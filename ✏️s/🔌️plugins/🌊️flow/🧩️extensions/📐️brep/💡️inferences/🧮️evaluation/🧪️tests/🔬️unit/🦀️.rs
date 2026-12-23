//! 🔬️ Whole-flow evaluation laws over the language-agnostic fixture, with parry3d and ajv as oracles.

use super::*;
use semio_framework_artifact_flow_flow::{SynapseSpec, Widget};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn host_snapshot(fixture: &serde_json::Value) -> FlowHostSnapshot {
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let rows = |key: &str| fixture[key].as_array().unwrap().iter();
    let mut widgets = Vec::new();
    for row in rows("sliders") {
        widgets.push(Widget::InputSlider { id: text(&row["id"]), label: text(&row["id"]), value: row["value"].as_f64().unwrap(), min: 0.0, max: 10.0, step: 1.0 });
    }
    for row in rows("notes") {
        widgets.push(Widget::InputNote { id: text(&row["id"]), text: text(&row["text"]) });
    }
    for row in rows("neurons") {
        widgets.push(Widget::Neuron { id: text(&row["id"]), neuron_kind: text(&row["kind"]), params: Dictionary::new(), input_ports: vec![], output_ports: vec![], preview: true });
    }
    let synapses = rows("synapses").enumerate().map(|(index, row)| SynapseSpec { id: format!("s{index}"), from: text(&row["from"]), to: text(&row["to"]), from_port: text(&row["fromPort"]), to_port: text(&row["toPort"]) }).collect();
    FlowHostSnapshot { schema: "flow.host_snapshot".into(), camera: default_window_camera(), widgets, synapses, layout: Default::default() }
}

fn evaluate(neuron_id: Option<&str>) -> (serde_json::Value, Vec<serde_json::Value>) {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let session = semio_s_artifact_stdio_step::geometry::session::geometry_session();
    let snapshot = host_snapshot(&fixture);
    let mut run = FlowEvaluationRun::new(flow_evaluation_registry(crate::module_registry(&session)), &snapshot, neuron_id).unwrap();
    snapshot.retire_cold();
    let read = |json: Json| serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&json)).unwrap();
    let mut partials = Vec::new();
    while !run.done() {
        run.advance();
        partials.push(read(run.result(true)));
    }
    let result = read(run.result(false));
    drop(run);
    session.close();
    (result, partials)
}

fn neuron<'a>(result: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    result["neurons"].as_array().unwrap().iter().find(|row| row["neuronId"] == id).unwrap()
}

#[test]
fn a_failing_neuron_blocks_only_what_depends_on_it() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let (result, partials) = evaluate(None);
    for (id, status) in fixture["expected"]["status"].as_object().unwrap() {
        assert_eq!(&neuron(&result, id)["status"], status, "{id}");
    }
    assert_eq!(neuron(&result, "after-broken")["error"]["code"], "flow.evaluation.upstream-failed");
    let half: Vec<f64> = fixture["expected"]["halfExtents"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    let oracle = parry3d::shape::Shape::mass_properties(&parry3d::shape::Cuboid::new(parry3d::math::Vector::new(half[0] as f32, half[1] as f32, half[2] as f32)), 1.0).mass() as f64;
    let volume = neuron(&result, "volume")["outputs"]["volume"]["value"].as_f64().unwrap();
    assert!((volume - oracle).abs() < 1e-4);
    assert!((volume - fixture["expected"]["volume"].as_f64().unwrap()).abs() < 1e-9);
    assert!((neuron(&result, "sum")["outputs"]["sum"]["value"].as_f64().unwrap() - fixture["expected"]["sum"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(neuron(&result, "box")["geometry"][0]["port"], "solid");
    assert_eq!(result["complete"], true);
    for value in partials.iter().chain([&result]) {
        assert_eq!(value["neurons"].as_array().unwrap().len() as u64, value["progress"]["total"].as_u64().unwrap());
    }
    ajv(partials.into_iter().chain([result]).collect());
}

fn ajv(values: Vec<serde_json::Value>) {
    use std::io::Write;
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/../../💡️inferences/🧮️evaluation/🧪️tests/🔮️ajv/🟦️.ts");
    let mut child = std::process::Command::new("bun").arg(oracle).stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("bun");
    child.stdin.take().expect("stdin").write_all(serde_json::Value::Array(values).to_string().as_bytes()).expect("values");
    let output = child.wait_with_output().expect("oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn a_named_neuron_limits_the_result_to_its_dependencies() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let limit = &fixture["expected"]["limitedTo"];
    let (result, _) = evaluate(limit["neuronId"].as_str());
    let mut ids: Vec<&str> = result["neurons"].as_array().unwrap().iter().map(|row| row["neuronId"].as_str().unwrap()).collect();
    ids.sort_unstable();
    assert_eq!(ids, limit["neurons"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>());
}

fn refusal_cases(fixture: &serde_json::Value) -> Vec<(Vec<(String, Vec<u8>)>, String)> {
    fixture["documentRefusals"]
        .as_array()
        .expect("document refusals")
        .iter()
        .map(|case| {
            let pack = case["pack"].as_array().map(|bytes| bytes.iter().map(|byte| byte.as_u64().expect("octet") as u8).collect::<Vec<u8>>());
            (pack.map(|pack| (semio_framework::INFERENCE_DOCUMENT_DEPENDENCY.to_string(), pack)).into_iter().collect(), case["code"].as_str().expect("code").to_string())
        })
        .collect()
}

#[test]
fn a_missing_or_undecodable_document_is_refused_by_name() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    for (dependencies, code) in refusal_cases(&fixture) {
        assert_eq!(bound_flow(&dependencies).err().expect("refused").code, code);
    }
    let binding = FLOW_EVALUATION_INFERENCE_CONTRACT.artifact_binding.expect("artifact binding");
    assert_eq!((binding.field, binding.encoding, binding.required), ("", semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, true));
    let request: serde_json::Value = serde_json::from_str(FLOW_EVALUATION_INFERENCE_CONTRACT.input_schema).unwrap();
    assert!(request["properties"].get("document").is_none());
}
