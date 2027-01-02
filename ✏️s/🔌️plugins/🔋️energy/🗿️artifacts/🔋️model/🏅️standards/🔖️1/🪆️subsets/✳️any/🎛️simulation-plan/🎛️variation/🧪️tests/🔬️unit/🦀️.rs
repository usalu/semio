use super::*;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("variation fixture")
}

fn rows(value: &Value) -> &Vec<Value> {
    value.as_array().expect("fixture array")
}

fn model(law: &Value) -> Model {
    let mut model = crate::model::test_model_single_zone();
    model.fenestrations = serde_json::from_value(law["model"]["fenestrations"].clone()).expect("fixture fenestrations");
    model.infiltrations = serde_json::from_value(law["model"]["infiltrations"].clone()).expect("fixture infiltrations");
    model.lighting = serde_json::from_value(law["model"]["lighting"].clone()).expect("fixture lighting");
    model
}

fn parameter(value: &Value) -> Parameter {
    Parameter::from_id(value.as_str().expect("parameter id")).expect("known parameter")
}

fn target(value: &Value) -> Option<EntityId> {
    value.as_u64().map(|id| EntityId(id as u32))
}

fn axes(value: &Value) -> Vec<Axis> {
    rows(value).iter().map(|axis| Axis { parameter: parameter(&axis["parameter"]), target: target(&axis["target"]), values: rows(&axis["values"]).iter().map(|value| value.as_f64().expect("value")).collect() }).collect()
}

fn settings(value: &Value) -> Vec<Setting> {
    rows(value).iter().map(|setting| Setting { parameter: parameter(&setting["parameter"]), target: target(&setting["target"]), value: setting["value"].as_f64().expect("value") }).collect()
}

#[test]
fn admissibility_and_run_count_match_the_fixture() {
    let law = law();
    let model = model(&law);
    for case in rows(&law["cases"]) {
        let axes = axes(&case["axes"]);
        let faults: Vec<Value> = validate(&axes, &model).iter().map(|fault| serde_json::json!([fault.axis, fault.reason.code()])).collect();
        assert_eq!(&faults, rows(&case["faults"]), "{}", case["name"]);
        assert_eq!(run_count(&axes) as u64, case["runs"].as_u64().expect("runs"), "{}", case["name"]);
    }
}

#[test]
fn the_matrix_starts_with_the_baseline_and_varies_the_last_axis_fastest() {
    let law = law();
    let matrix = expand(&axes(&law["cases"][0]["axes"]));
    assert_eq!(matrix, rows(&law["matrix"]).iter().map(settings).collect::<Vec<_>>());
}

#[test]
fn settings_change_only_the_addressed_inputs_of_the_copy() {
    let law = law();
    for application in rows(&law["applications"]) {
        let base = model(&law);
        let mut varied = base.clone();
        let mut captured = [None; MAXIMUM_AXES];
        for (slot, setting) in captured.iter_mut().zip(settings(&application["settings"])) { *slot = Some(setting); }
        let mut cursor = CaptureSettingCursor::default();
        for _ in 0..32 {
            if !cursor.pending(&captured) { break; }
            cursor.step(&mut varied, &captured).expect("fixture variation must apply");
        }
        assert!(!cursor.pending(&captured));
        let after = serde_json::json!({
            "northAxisDeg": varied.site.north_axis_deg,
            "thicknessM": varied.materials[0].thickness_m,
            "conductivity": varied.materials[0].conductivity_w_m_k,
            "windows": varied.fenestrations.iter().map(|window| [window.u_value_w_m2k, window.shgc]).collect::<Vec<_>>(),
            "infiltrationAch": varied.infiltrations.iter().map(|object| object.design_flow_ach).collect::<Vec<_>>(),
            "lightingWPerM2": varied.lighting.iter().map(|object| object.watts_per_area).collect::<Vec<_>>(),
        });
        for (key, expected) in application["after"].as_object().expect("state") {
            assert!(same(&after[key], expected), "{key}: {} != {expected}", after[key]);
        }
    }
}

fn same(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Array(actual), Value::Array(expected)) => actual.len() == expected.len() && actual.iter().zip(expected).all(|(actual, expected)| same(actual, expected)),
        _ => actual.as_f64() == expected.as_f64(),
    }
}

#[test]
fn labels_and_typed_values_match_the_fixture_in_both_languages() {
    let law = law();
    let model = model(&law);
    for case in rows(&law["labels"]) {
        let settings = settings(&case["settings"]);
        assert_eq!(variation_label(&model, &settings, Locale::En), case["en"].as_str().expect("en"));
        assert_eq!(variation_label(&model, &settings, Locale::De), case["de"].as_str().expect("de"));
    }
    for case in rows(&law["parsed"]) {
        let expected = case["values"].as_array().map(|values| values.iter().map(|value| value.as_f64().expect("value")).collect::<Vec<_>>());
        assert_eq!(parse_values(case["text"].as_str().expect("text")), expected);
    }
}

#[test]
fn captured_variant_steps_only_the_addressed_window_and_refuses_ineffective_or_missing_targets() {
    let base = model(&law());
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/capture-setting.json")).unwrap();
    let actual_ids = base.fenestrations.iter().map(|row| u64::from(row.id.0)).collect::<Vec<_>>();
    let expected_ids = rows(&fixture["rows"]).iter().map(|row| row["id"].as_u64().unwrap()).collect::<Vec<_>>();
    assert_eq!(actual_ids, expected_ids);
    for case in rows(&fixture["cases"]) {
        let mut captured = [None; MAXIMUM_AXES];
        captured[0] = Some(Setting { parameter: Parameter::WindowShgc, target: target(&case["target"]), value: case["value"].as_f64().unwrap() });
        let mut model = base.clone();
        let mut cursor = CaptureSettingCursor::default();
        let steps = case["steps"].as_u64().unwrap();
        let mut result = Ok(());
        for step in 0..steps {
            assert!(cursor.pending(&captured));
            result = cursor.step(&mut model, &captured);
            if step + 1 < steps { assert!(result.is_ok()); }
        }
        let reason = match result {
            Ok(()) => { assert!(!cursor.pending(&captured)); "complete" }
            Err(CaptureSettingRefusal::TargetMissing) => "targetMissing",
            Err(CaptureSettingRefusal::Ineffective) => "ineffective",
        };
        assert_eq!(reason, case["reason"].as_str().unwrap(), "{}", case["name"]);
        let changed = model.fenestrations.iter().zip(&base.fenestrations).filter(|(row, before)| row.shgc != before.shgc).map(|(row, _)| u64::from(row.id.0)).collect::<Vec<_>>();
        let expected = rows(&case["changed"]).iter().map(|id| id.as_u64().unwrap()).collect::<Vec<_>>();
        assert_eq!(changed, expected);
    }
}


#[test]
fn variant_labels_resolve_the_authored_target_and_choosers_keep_model_order() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/target-labels.json")).unwrap();
    let mut model = model(&law());
    let template = model.materials[0].clone();
    model.materials = rows(&fixture["catalog"][0]["rows"]).iter().map(|row| {
        let mut material = template.clone();
        material.id = target(&row["id"]).unwrap();
        material.name = row["name"].as_str().unwrap().to_string();
        material
    }).collect();
    for category in rows(&fixture["catalog"]) {
        let parameter = parameter(&category["parameter"]);
        let expected = rows(&category["rows"]).iter().map(|row| {
            let id = target(&row["id"]).unwrap();
            (id, row["name"].as_str().map_or_else(|| format!("#{}", id.0), str::to_owned))
        }).collect::<Vec<_>>();
        assert_eq!(parameter.targets(&model), expected, "{parameter:?}");
    }
    for case in rows(&fixture["cases"]) {
        let setting = Setting { parameter: parameter(&case["parameter"]), target: target(&case["target"]), value: case["value"].as_f64().unwrap() };
        assert_eq!(variation_label(&model, &[setting], Locale::En), case["en"].as_str().unwrap());
        assert_eq!(variation_label(&model, &[setting], Locale::De), case["de"].as_str().unwrap());
    }
}
