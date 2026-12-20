fn shipped_extension_inputs() -> (String, Vec<(&'static str, Vec<WorkshopMachine>)>) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("✏️s/🔌️plugins/🏭️process/🧩️extensions").is_dir()).expect("workspace root");
    let mut entries = Vec::new();
    let mut expected = Vec::new();
    for (folder, id) in [("🪵️wood", "wood"), ("🔩️metal", "metal"), ("🧱️concrete", "concrete"), ("🤖️robotic", "robotic")] {
        let path = root.join("✏️s/🔌️plugins/🏭️process/🧩️extensions").join(folder).join("🧩️component/🔣️.json");
        let descriptor: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("extension descriptor")).expect("descriptor JSON");
        let manifest = &descriptor["manifest"];
        let topics = manifest["topicContributions"].as_array().expect("extension topics");
        assert_eq!(topics.len(), 1);
        assert_eq!(topics[0]["topic"], "process.machines");
        let payload = &topics[0]["payload"];
        assert_eq!(payload["appId"], PROCESS_3D_PLAY_APP_ID);
        assert_eq!(payload["moduleId"], id);
        let machines_json = payload["machinesJson"].as_str().expect("machines JSON");
        let oracle: serde_json::Value = serde_json::from_str(machines_json).expect("machine JSON oracle");
        let machines: Vec<WorkshopMachine> = semio_framework_pack_json::from_json_str(machines_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("machine payload");
        assert_eq!(oracle.as_array().expect("machine array").len(), machines.len());
        assert!(!machines.is_empty());
        expected.push((id, machines));
        entries.push(serde_json::json!({"pluginId": manifest["pluginId"], "topicContribution": topics[0]}));
    }
    (serde_json::to_string(&entries).expect("contribution pack"), expected)
}

/// 🧰️ Smallest stock that satisfies every rule of the capability, as `[width, depth, height]` metres.
fn stock_satisfying_rules(capability: &semio_s_artifact_process_process3d_model::snapshot::Capability) -> [f64; 3] {
    use semio_s_artifact_process_process3d_model::snapshot::{Comparison, RuleOperand, StockQuantity};
    let limit = |parameter: &str| capability.parameters.iter().find(|candidate| candidate.id == parameter).map_or(0.0, |candidate| candidate.value);
    let axes = |quantity| match quantity {
        StockQuantity::Width => vec![0],
        StockQuantity::Depth => vec![1],
        StockQuantity::Height => vec![2],
        StockQuantity::MaxDimension | StockQuantity::MinDimension => vec![0, 1, 2],
    };
    let mut dimensions: [f64; 3] = [0.1, 0.1, 0.02];
    for rule in &capability.rules {
        if let (RuleOperand::Stock { quantity }, RuleOperand::Parameter { id }, Comparison::AtMost) = (&rule.left, &rule.right, rule.comparison) {
            for axis in axes(*quantity) {
                dimensions[axis] = dimensions[axis].min((rule.factor * limit(id) - rule.margin) * 0.9);
            }
        }
    }
    for rule in &capability.rules {
        if let (RuleOperand::Stock { quantity }, RuleOperand::Parameter { id }, Comparison::AtLeast) = (&rule.left, &rule.right, rule.comparison) {
            for axis in axes(*quantity) {
                dimensions[axis] = dimensions[axis].max(rule.factor * limit(id) + rule.margin);
            }
        }
    }
    dimensions
}

/// 📐️ Every capability of every shipped extension machine, built by its recipe at the top-surface centre of a rule-satisfying stock, evaluates through the workpiece replay in the declared volume direction.
#[test]
fn every_shipped_extension_capability_recipe_replays_in_the_declared_volume_direction() {
    use semio_s_artifact_process_process3d_inferences::{measure_for_capability, processed_mesh, processed_volume, blocks, evaluate_capability, parameter_range_outcomes, validation_context_for_stock};
    use semio_s_artifact_process_process3d_model::snapshot::{ProcessStep, ProcessWorkingScene, Stock};

    let (_, extensions) = shipped_extension_inputs();
    let mut table = Vec::new();
    let mut failures = Vec::new();
    for (catalog_id, machines) in &extensions {
        for machine in machines {
            for capability in &machine.capabilities {
                let name = format!("{catalog_id} | {} | {}", machine.id, capability.id);
                let [width, depth, height] = stock_satisfying_rules(capability);
                let stock = Stock { solid: WorkingSolid::Box { width, depth, height }, ..Stock::default() };
                let context = validation_context_for_stock(&stock).expect("box stock extent");
                let mut refused = evaluate_capability(capability, &context);
                refused.extend(parameter_range_outcomes(capability));
                if blocks(&refused) {
                    failures.push(format!("{name}: the chosen stock violates its own rules: {refused:?}"));
                    continue;
                }
                let measure = measure_for_capability(capability, Some([0.0, 0.0, height / 2.0]));
                let additive = matches!(measure, ProcessMeasure::Attach { .. });
                let input = stock.id.clone();
                let scene = ProcessWorkingScene { stock, steps: vec![ProcessStep { id: "step".into(), label: "Step".into(), input, enabled: true, origin: None, measure }] };
                let (before, after, mesh) = (processed_volume(&scene, Some(0)), processed_volume(&scene, Some(1)), processed_mesh(&scene, None));
                let (Ok(before), Ok(after), Ok(Some(_))) = (&before, &after, &mesh) else {
                    failures.push(format!("{name}: preview failed: before {before:?}, after {after:?}, mesh {:?}", mesh.map(|mesh| mesh.is_some())));
                    table.push(format!("| {catalog_id} | {} | {} | {} | FAIL preview | |", machine.id, capability.id, if additive { "increase" } else { "decrease" }));
                    continue;
                };
                let delta = after - before;
                let correct = if additive { delta > before * 1e-9 } else { delta < -before * 1e-9 };
                if !correct {
                    failures.push(format!("{name}: expected {}, volume {before} -> {after}", if additive { "increase" } else { "decrease" }));
                }
                table.push(format!("| {catalog_id} | {} | {} | {} | {} stock {width}x{depth}x{height}, {before:.6e} -> {after:.6e}, delta {delta:.3e} | |", machine.id, capability.id, if additive { "increase" } else { "decrease" }, if correct { "ok" } else { "FAIL" }));
            }
        }
    }
    for row in &table {
        println!("CAPROW{row}");
    }
    assert!(failures.is_empty(), "{} capability failures:\n{}", failures.len(), failures.join("\n"));
}
