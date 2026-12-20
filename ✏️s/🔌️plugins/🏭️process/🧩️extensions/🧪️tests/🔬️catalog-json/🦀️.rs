/// 🧮️ Cross-checks one capability with the independent serde_json tree: recipe and rule parameters resolve, and every default lies in range on its step grid.
fn check_capability(machine_id: &str, capability: &serde_json::Value) {
    let path = format!("{machine_id}.{}", capability["id"].as_str().unwrap());
    let parameters = capability["parameters"].as_array().unwrap();
    let ids: Vec<&str> = parameters.iter().map(|parameter| parameter["id"].as_str().unwrap()).collect();
    for (field, value) in capability["recipe"].as_object().unwrap() {
        let references: Vec<&str> = match value {
            serde_json::Value::String(id) if !["recipe", "process", "family", "requiredMaterial"].contains(&field.as_str()) => vec![id],
            serde_json::Value::Array(items) => items.iter().map(|item| item.as_str().unwrap()).collect(),
            _ => vec![],
        };
        for id in references {
            assert!(ids.contains(&id), "{path}: recipe field {field} references unknown parameter {id}");
        }
    }
    for rule in capability["rules"].as_array().unwrap() {
        for side in ["left", "right"] {
            let operand = &rule[side];
            if operand["operand"] == "parameter" {
                assert!(ids.contains(&operand["id"].as_str().unwrap()), "{path}: rule {} {side} references unknown parameter {operand}", rule["id"]);
            }
        }
        assert!(rule["factor"].as_f64().unwrap() > 0.0, "{path}: rule {} factor must be positive", rule["id"]);
        assert!(["error", "warning"].contains(&rule["severity"].as_str().unwrap()), "{path}: unknown severity");
    }
    for parameter in parameters {
        let [value, min, max, step] = ["value", "min", "max", "step"].map(|key| parameter[key].as_f64().unwrap());
        assert!(min <= value && value <= max && step > 0.0, "{path}.{}: default outside [min,max]", parameter["id"]);
        let steps = (value - min) / step;
        assert!((steps - steps.round()).abs() < 1e-6, "{path}.{}: default off the step grid", parameter["id"]);
    }
    for text in [&capability["label"], &capability["description"]] {
        assert!(!text["en"].as_str().unwrap().is_empty() && !text["de"].as_str().unwrap().is_empty(), "{path}: empty localized text");
    }
    assert!(capability["duration"]["setupSeconds"].as_f64().unwrap() > 0.0 && capability["duration"]["secondsPerCubicMeter"].as_f64().unwrap() > 0.0);
}

/// 📐️ Resolves one rule operand against the stock extent, the placement edge distance and the parameter values; `None` while a placement quantity is unavailable.
fn operand_value(operand: &serde_json::Value, parameters: &std::collections::BTreeMap<String, f64>, stock: [f64; 3], edge: Option<f64>) -> Option<f64> {
    match operand["operand"].as_str().unwrap() {
        "constant" => operand["value"].as_f64(),
        "parameter" => Some(*parameters.get(operand["id"].as_str().unwrap()).expect("rule references a known parameter")),
        "placement" => edge,
        "stock" => Some(match operand["quantity"].as_str().unwrap() {
            "width" => stock[0],
            "depth" => stock[1],
            "height" => stock[2],
            "maxDimension" => stock.into_iter().fold(f64::MIN, f64::max),
            "minDimension" => stock.into_iter().fold(f64::MAX, f64::min),
            other => panic!("unknown stock quantity {other}"),
        }),
        other => panic!("unknown operand {other}"),
    }
}

/// 🧮️ Evaluates every fixture rule case with the independent serde_json tree: the named rule keeps its severity and passes or fails exactly as the language-agnostic table states.
fn check_rule_cases(machines: &[serde_json::Value], expected: &serde_json::Value) {
    for case in expected["ruleCases"].as_array().unwrap() {
        let (machine_id, capability_id, rule_id) = (case["machineId"].as_str().unwrap(), case["capabilityId"].as_str().unwrap(), case["ruleId"].as_str().unwrap());
        let path = format!("{machine_id}.{capability_id}.{rule_id}");
        let machine = machines.iter().find(|machine| machine["id"] == machine_id).unwrap_or_else(|| panic!("{path}: unknown machine"));
        let capability = machine["capabilities"].as_array().unwrap().iter().find(|capability| capability["id"] == capability_id).unwrap_or_else(|| panic!("{path}: unknown capability"));
        let rule = capability["rules"].as_array().unwrap().iter().find(|rule| rule["id"] == rule_id).unwrap_or_else(|| panic!("{path}: unknown rule"));
        assert_eq!(rule["severity"], case["severity"], "{path}: severity");
        let mut parameters: std::collections::BTreeMap<String, f64> = capability["parameters"].as_array().unwrap().iter().map(|parameter| (parameter["id"].as_str().unwrap().to_owned(), parameter["value"].as_f64().unwrap())).collect();
        for (id, value) in case["parameters"].as_object().unwrap() {
            assert!(parameters.insert(id.clone(), value.as_f64().unwrap()).is_some(), "{path}: case overrides unknown parameter {id}");
        }
        let stock: [f64; 3] = std::array::from_fn(|axis| case["stock"][axis].as_f64().unwrap());
        let edge = case["edge"].as_f64();
        let left = operand_value(&rule["left"], &parameters, stock, edge).expect("case supplies the placement");
        let right = operand_value(&rule["right"], &parameters, stock, edge).expect("case supplies the placement");
        let (factor, margin) = (rule["factor"].as_f64().unwrap(), rule["margin"].as_f64().unwrap());
        let holds = match rule["comparison"].as_str().unwrap() {
            "atLeast" => left >= factor * right + margin,
            "atMost" => left <= factor * right - margin,
            other => panic!("unknown comparison {other}"),
        };
        assert_eq!(holds, case["passes"].as_bool().unwrap(), "{path}: expected passes={} for left {left}, right {right}", case["passes"]);
    }
}

/// 🧿️ Every audited capability needs a passing and a failing rule case; the shared rule ids must exist on every capability of the catalog (tool-tilt rules only where the capability carries the `toolTilt` parameter: vertical tools do not).
fn check_audit_coverage(machines: &[serde_json::Value], expected: &serde_json::Value) {
    let cases = expected["ruleCases"].as_array().unwrap();
    for audited in expected["auditedCapabilityIds"].as_array().unwrap() {
        let audited = audited.as_str().unwrap();
        let (machine_id, capability_id) = audited.split_once('.').unwrap();
        let of_capability: Vec<&serde_json::Value> = cases.iter().filter(|case| case["machineId"] == machine_id && case["capabilityId"] == capability_id).collect();
        assert!(of_capability.iter().any(|case| case["passes"] == true), "{audited}: no passing rule case");
        assert!(of_capability.iter().any(|case| case["passes"] == false), "{audited}: no failing rule case");
    }
    let ids: Vec<String> = machines.iter().flat_map(|machine| machine["capabilities"].as_array().unwrap().iter().map(|capability| format!("{}.{}", machine["id"].as_str().unwrap(), capability["id"].as_str().unwrap()))).collect();
    assert_eq!(serde_json::to_value(&ids).unwrap(), expected["capabilityIds"]);
    for common in expected["commonRuleIds"].as_array().into_iter().flatten() {
        for machine in machines {
            for capability in machine["capabilities"].as_array().unwrap() {
                let tilt_rule = ["wristSingularity", "toolTiltRecommended", "toolTiltLimit"].contains(&common.as_str().unwrap());
                if tilt_rule && !capability["parameters"].as_array().unwrap().iter().any(|parameter| parameter["id"] == "toolTilt") {
                    continue;
                }
                assert!(capability["rules"].as_array().unwrap().iter().any(|rule| rule["id"] == *common), "{}.{}: missing shared rule {common}", machine["id"], capability["id"]);
            }
        }
    }
}

/// 🔎️ Compares the current typed catalog JSON with neutral rows and the independent serde_json tree.
pub fn verify(catalog_id: &str, json: &str) {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let expected = cases.as_array().unwrap().iter().find(|row| row["catalogId"] == catalog_id).unwrap();
    let independent: serde_json::Value = serde_json::from_str(json).unwrap();
    let rows = independent.as_array().unwrap();
    let ids: Vec<&str> = rows.iter().map(|row| row["id"].as_str().unwrap()).collect();
    let counts: Vec<usize> = rows.iter().map(|row| row["capabilities"].as_array().unwrap().len()).collect();
    assert_eq!(serde_json::to_value(&ids).unwrap(), expected["machineIds"]);
    assert_eq!(serde_json::to_value(&counts).unwrap(), expected["capabilityCounts"]);
    for machine in rows {
        for capability in machine["capabilities"].as_array().unwrap() {
            check_capability(machine["id"].as_str().unwrap(), capability);
        }
    }
    check_audit_coverage(rows, expected);
    check_rule_cases(rows, expected);
    let owned = semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let first_party: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&owned)).unwrap();
    assert_eq!(first_party, independent);
}
