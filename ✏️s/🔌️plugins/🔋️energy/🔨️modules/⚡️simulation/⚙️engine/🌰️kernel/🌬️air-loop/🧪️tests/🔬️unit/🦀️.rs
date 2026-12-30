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
fn scheduled_and_reset_setpoints_respect_design_limits() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/supply-limits.json")).unwrap();
    let case = fixture().steps.remove(0);
    for row in rows.as_array().unwrap() {
        let value = |name| row[name].as_f64().expect(name);
        let mut design = case.design.clone();
        design.minimum_supply_temperature_c = value("low_c");
        design.maximum_supply_temperature_c = value("high_c");
        let mut input = case.input.clone();
        input.outdoor_temperature_c = value("outdoor_c");
        let manager = if row["manager"] == "scheduled" {
            input.scheduled_setpoint_c = Some(value("requested_c"));
            SetpointManagerKind::Scheduled
        } else {
            SetpointManagerKind::OutdoorAirReset {
                low_outdoor_c: value("low_outdoor_c"),
                high_outdoor_c: value("high_outdoor_c"),
                low_setpoint_c: value("low_reset_c"),
                high_setpoint_c: value("high_reset_c"),
            }
        };
        let output = central_air_step(&design, manager, &input).expect("valid step");
        assert!((output.setpoint_c - value("expected_c")).abs() < 1e-12, "{}", row["name"]);
    }
    let mut invalid = case.input.clone();
    invalid.scheduled_setpoint_c = Some(f64::NAN);
    assert!(AirStepWork::new(&case.design, SetpointManagerKind::Scheduled, &invalid).is_none());
    let mut invalid_design = case.design.clone();
    invalid_design.minimum_supply_temperature_c = invalid_design.maximum_supply_temperature_c + 1.0;
    assert!(AirStepWork::new(&invalid_design, SetpointManagerKind::Scheduled, &case.input).is_none());
    invalid_design.minimum_supply_temperature_c = f64::NAN;
    assert!(AirStepWork::new(&invalid_design, SetpointManagerKind::Scheduled, &case.input).is_none());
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

#[test]
fn balanced_recovery_preserves_passthrough_and_effectiveness_cap() {
    let input = fixture().steps.remove(0).input;
    assert_eq!(recovered_temperature_c(0.7, &input, 24.0, 0.008, 1.0e-10), input.outdoor_temperature_c);
    let capacity = 0.1 * input.standard_air_density_kg_m3 * CP_DRY_AIR;
    let expected = input.outdoor_temperature_c + 0.95 * capacity * (24.0 - input.outdoor_temperature_c) / capacity;
    assert_eq!(recovered_temperature_c(1.0, &input, 24.0, 0.008, 0.1 * input.standard_air_density_kg_m3), expected);
}

#[test]
fn bounded_work_requires_capacity_and_retires_output() {
    let case = fixture().steps.remove(0);
    let mut grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    assert!(AirStepWork::admit(&case.design, case.manager, &case.input, grant).expect("admission").is_none());
    grant.maximum_capacity_bytes = 4096;
    let (mut work, admission) = AirStepWork::admit(&case.design, case.manager, &case.input, grant).expect("admission").expect("funded");
    while !work.advance_funded(&case.design, case.manager, &case.input, grant).expect("step").0 {}
    assert_eq!(work.close_funded(grant).0, false);
    assert_eq!(work.close_funded(grant).0, false);
    assert_eq!(work.close_funded(grant).0, false);
    grant.maximum_release_bytes = 4096;
    let (done, release) = work.close_funded(grant);
    assert!(done);
    assert_eq!(release.released_bytes, admission.retained_capacity_bytes);
}

#[test]
fn funded_step_restores_lost_backing_after_decode() {
    let case = fixture().steps.remove(0);
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/air-output-restoration.json")).expect("restoration law");
    assert_eq!(Some(case.name.as_str()), law["step"].as_str());
    let mut work = AirStepWork::new(&case.design, case.manager, &case.input).expect("step");
    for _ in 0..=case.design.terminals.len() + 1 { work.advance(&case.design, case.manager, &case.input).expect("step"); }
    let encoded = serde_json::to_string(&work).expect("encode");
    let mut work: AirStepWork = serde_json::from_str(&encoded).expect("decode");
    work.output.zones.shrink_to_fit();
    assert_eq!(serde_json::to_value(work.output.zones.iter().map(|zone| zone.zone_id.0).collect::<Vec<_>>()).unwrap(), law["partialZoneIds"]);
    let mut grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let before_denial = serde_json::to_value(&work).expect("state before denial");
    assert_eq!(work.advance_funded(&case.design, case.manager, &case.input, grant).expect("denied").1.copied_items, 0);
    assert_eq!(serde_json::to_value(&work).expect("state after denial"), before_denial);
    grant.maximum_capacity_bytes = 4096;
    grant.maximum_release_bytes = 4096;
    work.advance_funded(&case.design, case.manager, &case.input, grant).expect("allocate");
    work.advance_funded(&case.design, case.manager, &case.input, grant).expect("copy");
    let encoded = serde_json::to_string(&work).expect("encode restoration");
    let mut work: AirStepWork = serde_json::from_str(&encoded).expect("decode restoration");
    work.restoration.as_mut().expect("restoration").zones.shrink_to_fit();
    let mut turns = 0;
    while !work.advance_funded(&case.design, case.manager, &case.input, grant).expect("step").0 {
        turns += 1;
        assert!(turns < 100);
    }
    let output = work.finish();
    assert_eq!(serde_json::to_value(output.zones.iter().map(|zone| zone.zone_id.0).collect::<Vec<_>>()).unwrap(), law["completedZoneIds"]);
    assert_close(&serde_json::to_value(output).expect("output"), &case.expected, &case.name);
}

#[test]
fn restoration_cancellation_releases_both_backings() {
    let case = fixture().steps.remove(0);
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/air-output-restoration.json")).expect("restoration law");
    let mut work = AirStepWork::new(&case.design, case.manager, &case.input).expect("step");
    for _ in 0..=case.design.terminals.len() + 1 { work.advance(&case.design, case.manager, &case.input).expect("step"); }
    work.output.zones.shrink_to_fit();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 };
    let admitted = work.advance_funded(&case.design, case.manager, &case.input, grant).expect("allocate").1.retained_capacity_bytes;
    work.advance_funded(&case.design, case.manager, &case.input, grant).expect("copy");
    let original = work.output.zones.capacity() * std::mem::size_of::<AirZoneSupply>();
    let denied_release = semio_framework_value::RetainedCloneGrant { maximum_release_bytes: 0, ..grant };
    assert!(!work.close_funded(denied_release).0);
    let (done, denied) = work.close_funded(denied_release);
    assert!(!done);
    assert_eq!(denied.released_bytes, 0);
    let mut released = 0;
    for _ in 0..100 {
        let (done, progress) = work.close_funded(grant);
        released += progress.released_bytes;
        if done { break; }
    }
    assert_eq!(released, admitted + original);
    assert_eq!(serde_json::to_value(work.output.zones.iter().map(|zone| zone.zone_id.0).collect::<Vec<_>>()).unwrap(), law["cancelledZoneIds"]);
}

#[test]
fn terminal_validation_is_funded_and_resumable() {
    let Fixture { model, designs, .. } = fixture();
    let model: Model = serde_json::from_value(model).expect("model");
    let design = &designs[0];
    let air_loop = &model.air_loops[0];
    let mut work = crate::model::AirTerminalValidationWork::default();
    let mut grant = semio_framework_value::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    assert_eq!(work.step(design, &model, air_loop, grant).expect("denied").1.copied_items, 0);
    grant.maximum_items = 1;
    let mut turns = 0;
    while !work.step(design, &model, air_loop, grant).expect("valid").0 { turns += 1; assert!(turns < 100); }
    assert!((work.total_m3_s() - air_loop.design_supply_air_flow_m3_s).abs() < 1e-12);
}

#[test]
fn site_standard_density_drives_terminal_and_zone_reset_independent_of_weather_pressure() {
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/standard-density.json")).expect("standard density cases");
    let original = fixture().steps.remove(0);
    for row in data["cases"].as_array().unwrap() {
        let number = |name| row[name].as_f64().unwrap();
        let density = crate::props::standard_air_density_at_elevation(number("elevation_m")).expect("valid elevation");
        assert!((density - number("density_kg_m3")).abs() < 1e-12);
        let mut design = original.design.clone();
        design.terminals.truncate(1);
        design.terminals[0].supply_flow_m3_s = number("flow_m3_s");
        let mut input = original.input.clone();
        input.zones.truncate(1);
        input.zones[0].multiplier = 1;
        input.zones[0].delivered_w = -1000.0;
        input.zones[0].conductance_w_k = 0.0;
        input.standard_air_density_kg_m3 = density;
        for pressure in row["weather_pressures_pa"].as_array().unwrap() {
            input.pressure_pa = pressure.as_f64().unwrap();
            for humidity in [0.001, 0.015] {
            input.outdoor_humidity_ratio = humidity;
            let output = central_air_step(&design, SetpointManagerKind::WarmestZone, &input).expect("valid central air step");
            assert!((output.zones[0].mass_flow_kg_s - number("mass_kg_s")).abs() < 1e-12);
            let expected = 26.0 - 1000.0 / (number("mass_kg_s") * CP_DRY_AIR);
            assert!((output.setpoint_c - expected).abs() < 1e-10);
            assert!((output.zones[0].conductance_w_k - number("mass_kg_s") * CP_DRY_AIR).abs() < 1e-10);
            let expected_heating = number("mass_kg_s") * CP_DRY_AIR * (expected - output.mixed_air_temperature_c) - output.purchases.fan_w;
            assert!(expected_heating > 0.0 && expected_heating < design.heating.unwrap().capacity_w);
            assert!((output.heating_coil_w - expected_heating).abs() < 1e-8);
            assert!((output.supply_temperature_c - expected).abs() < 1e-10);
            }
        }
    }
    for recorded in data["energyplus_25_2"].as_array().unwrap() {
        let density = crate::props::standard_air_density_at_elevation(recorded["elevation_m"].as_f64().unwrap()).unwrap();
        assert!((density - recorded["density_kg_m3"].as_f64().unwrap()).abs() < data["energyplus_density_tolerance_kg_m3"].as_f64().unwrap());
    }
    for invalid in [f64::NAN, f64::INFINITY, 1.0 / 2.25577e-5] { assert!(crate::props::standard_air_density_at_elevation(invalid).is_none()); }
    let mut invalid = original.input;
    invalid.standard_air_density_kg_m3 = 0.0;
    assert!(AirStepWork::new(&original.design, original.manager, &invalid).is_none());
}
