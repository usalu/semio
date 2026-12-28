use super::*;

#[derive(Deserialize)]
struct Fixture {
    steps: Vec<Step>,
    reheats: Vec<Reheat>,
    model: serde_json::Value,
    designs: Vec<AirSystemDesign>,
    refusals: Vec<Refusal>,
    findings: Vec<CoverageFinding>,
}

#[derive(Deserialize)]
struct Step {
    name: String,
    design: AirSystemDesign,
    manager: SetpointManagerKind,
    input: AirStepInput,
    expected: serde_json::Value,
}

#[derive(Deserialize)]
struct Reheat {
    terminal: AirTerminalDesign,
    supply: AirZoneSupply,
    supply_temperature_c: f64,
    remaining_heating_w: f64,
    heat_w: f64,
    heating_electric_w: f64,
    heating_gas_w: f64,
}

#[derive(Deserialize)]
struct Refusal {
    field: String,
    value: serde_json::Value,
    code: String,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("air loop fixture")
}

fn assert_close(actual: &serde_json::Value, expected: &serde_json::Value, path: &str) {
    match expected {
        serde_json::Value::Number(number) => {
            let (want, got) = (number.as_f64().expect("number"), actual.as_f64().expect(path));
            assert!((got - want).abs() <= 1.0e-6 * want.abs().max(1.0), "{path}: {got} != {want}");
        }
        serde_json::Value::Object(map) => map.iter().for_each(|(key, value)| assert_close(&actual[key], value, &format!("{path}.{key}"))),
        serde_json::Value::Array(items) => {
            assert_eq!(actual.as_array().map(Vec::len), Some(items.len()), "{path}");
            items.iter().enumerate().for_each(|(index, value)| assert_close(&actual[index], value, &format!("{path}[{index}]")));
        }
        other => assert_eq!(actual, other, "{path}"),
    }
}

#[test]
fn central_steps_match_the_oracle() {
    for step in fixture().steps {
        let out = central_air_step(&step.design, step.manager, &step.input).expect("step");
        assert_close(&serde_json::to_value(out).expect("output"), &step.expected, &step.name);
    }
}

#[test]
fn terminal_reheat_matches_the_oracle() {
    for case in fixture().reheats {
        let (heat_w, bought) = terminal_reheat(&case.terminal, &case.supply, case.supply_temperature_c, 101_325.0, case.remaining_heating_w);
        assert!((heat_w - case.heat_w).abs() < 1.0e-6);
        assert!((bought.heating_electric_w - case.heating_electric_w).abs() < 1.0e-6);
        assert!((bought.heating_gas_w - case.heating_gas_w).abs() < 1.0e-6);
    }
}

#[test]
fn designs_are_validated_against_the_model() {
    let Fixture { model, designs, refusals, .. } = fixture();
    let model: Model = serde_json::from_value(model).expect("model");
    assert_eq!(designs[0].validate(&model), Ok(()));
    for refusal in refusals {
        let mut design = serde_json::to_value(&designs[0]).expect("design");
        design[&refusal.field] = refusal.value;
        let design: AirSystemDesign = serde_json::from_value(design).expect("probed design");
        assert_eq!(design.validate(&model), Err(refusal.code.as_str()), "{}", refusal.field);
        assert!(air_text(&refusal.code, "en").is_some() && air_text(&refusal.code, "de").is_some());
    }
}

#[test]
fn findings_report_what_is_not_simulated_in_both_languages() {
    let Fixture { model, designs, findings, .. } = fixture();
    let model: Model = serde_json::from_value(model).expect("model");
    assert_eq!(air_findings(&model, &designs), findings);
    for finding in findings {
        assert!(air_text(&finding.code, "en").is_some() && air_text(&finding.code, "de").is_some());
        assert!(air_text(&finding.code, "fr").is_none());
    }
}

#[test]
fn manager_requires_resolvable_schedule_and_ordered_reset() {
    let Fixture { model, designs, .. } = fixture();
    let mut model: Model = serde_json::from_value(model).expect("model");
    model.setpoint_managers[0].schedule_id = Some(crate::schedule::ScheduleId(999));
    assert_eq!(designs[0].validate(&model), Err("air-design-setpoint-manager"));
    model.setpoint_managers[0].kind = SetpointManagerKind::OutdoorAirReset { low_outdoor_c: 10.0, high_outdoor_c: 10.0, low_setpoint_c: 20.0, high_setpoint_c: 25.0 };
    assert_eq!(designs[0].validate(&model), Err("air-design-setpoint-manager"));
}

#[test]
fn bounded_steps_match_the_same_fixture() {
    for case in fixture().steps {
        let mut work = AirStepWork::new(&case.design, case.manager, &case.input).expect("valid step");
        let mut turns = 0;
        while !work.advance(&case.design, case.manager, &case.input).expect("aligned terminals") {
            turns += 1;
            assert!(turns <= case.design.terminals.len() * 2 + 2);
        }
        assert_close(&serde_json::to_value(work.finish()).expect("output"), &case.expected, &case.name);
    }
}

#[test]
fn bounded_step_rejects_mismatched_terminal() {
    let mut case = fixture().steps.remove(0);
    case.input.zones[1].zone_id = EntityId(999);
    let mut work = AirStepWork::new(&case.design, case.manager, &case.input).expect("matching lengths");
    assert_eq!(work.advance(&case.design, case.manager, &case.input), Ok(false));
    assert_eq!(work.advance(&case.design, case.manager, &case.input), Err(()));
}
