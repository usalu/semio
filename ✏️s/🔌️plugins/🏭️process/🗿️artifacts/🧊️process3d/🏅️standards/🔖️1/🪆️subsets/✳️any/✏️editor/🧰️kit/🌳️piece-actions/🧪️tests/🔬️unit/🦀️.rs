use semio_s_artifact_process_process3d_kit::piece_actions::{delete_branch_plan, delete_step_plan, DeletePlan};
use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Process3dSnapshot, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, Workshop};

const CASES: &str = include_str!("../../../../🧪️tests/🧫️fixtures/process-tree-ui.json");

fn document(cases: &serde_json::Value, name: &str) -> Process3dSnapshot {
    let steps = cases["documents"][name].as_array().unwrap_or_else(|| panic!("document {name}")).iter().map(|step| ProcessStep {
        id: step["id"].as_str().expect("id").into(),
        label: step["id"].as_str().expect("id").into(),
        input: step["input"].as_str().expect("input").into(),
        enabled: true,
        origin: None,
        measure: ProcessMeasure::Drill { radius: 0.01, depth: 0.02, pose: Default::default() },
    });
    process_working_scene_to_snapshot(&ProcessWorkingScene { stock: Stock::default(), steps: steps.collect() }, Workshop::default())
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|text| text.as_str().expect("text").to_owned()).collect()
}

/// 🗑️ Language-agnostic cases: deleting one step deletes the consumers of its other outputs leaf-first and rebinds the consumer of its first output to the step's input.
#[test]
fn delete_step_cascades_as_the_shared_cases_say() {
    let cases: serde_json::Value = serde_json::from_str(CASES).expect("cases");
    for case in cases["deleteStep"].as_array().expect("cases") {
        let snapshot = document(&cases, case["document"].as_str().expect("document"));
        let expected = case["delete"].as_array().map(|_| DeletePlan {
            delete: texts(&case["delete"]),
            rebind: case["rebind"].as_array().map(|pair| (pair[0].as_str().unwrap().to_owned(), pair[1].as_str().unwrap().to_owned())),
        });
        assert_eq!(delete_step_plan(&snapshot, case["step"].as_str().expect("step")), expected, "{case}");
    }
}

#[test]
fn delete_branch_removes_the_subtree_leaf_first() {
    let cases: serde_json::Value = serde_json::from_str(CASES).expect("cases");
    for case in cases["deleteBranch"].as_array().expect("cases") {
        let snapshot = document(&cases, case["document"].as_str().expect("document"));
        let plan = delete_branch_plan(&snapshot, case["step"].as_str().expect("step")).expect("plan");
        assert_eq!(plan, DeletePlan { delete: texts(&case["delete"]), rebind: None }, "{case}");
    }
}
