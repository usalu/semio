
#[test]
fn mechanical_ventilation_annual_fan_ledger_and_cancel() {
    use crate::model::{EntityId, MechanicalVentilation};
    use crate::results::ledger::{Carrier, LedgerFigures};
    use crate::schedule::{DailySchedule, ScheduleId, ScheduleInterpolation};
    let law: serde_json::Value = serde_json::from_str(r#"{"native":{"id":64,"zone_id":1,"schedule_id":7,"design_flow_m3_s":0.4731,"fan_delta_pressure_pa":0,"fan_total_efficiency":1,"schedule":[1,1,1,1,1,1,1,0,0,0,0,0,0,0,0,0,0,0,1,1,1,1,1,1]},"cases":[{"id":"bestest-zero-fan","record":{"zone_or_zonelist_or_space_or_spacelist_name":"Zone","schedule_name":"Schedule 7","design_flow_rate_calculation_method":"Flow/Zone","design_flow_rate":0.4731,"ventilation_type":"Exhaust","fan_pressure_rise":0,"fan_total_efficiency":1,"constant_term_coefficient":1,"temperature_term_coefficient":0,"velocity_term_coefficient":0,"velocity_squared_term_coefficient":0,"minimum_indoor_temperature":-100,"maximum_indoor_temperature":100,"delta_temperature":-100,"minimum_outdoor_temperature":-100,"maximum_outdoor_temperature":100,"maximum_wind_speed":40,"density_basis":"Outdoor"},"zoneNames":["Zone"],"scheduleNames":["Schedule 7"],"admit":true,"powerW":0},{"id":"nonzero-fan","record":{"zone_or_zonelist_or_space_or_spacelist_name":"Zone","schedule_name":"Schedule 7","design_flow_rate_calculation_method":"Flow/Zone","design_flow_rate":0.4731,"ventilation_type":"Exhaust","fan_pressure_rise":300,"fan_total_efficiency":0.6,"constant_term_coefficient":1,"temperature_term_coefficient":0,"velocity_term_coefficient":0,"velocity_squared_term_coefficient":0,"minimum_indoor_temperature":-100,"maximum_indoor_temperature":100,"delta_temperature":-100,"minimum_outdoor_temperature":-100,"maximum_outdoor_temperature":100,"maximum_wind_speed":40,"density_basis":"Outdoor"},"zoneNames":["Zone"],"scheduleNames":["Schedule 7"],"admit":true,"powerW":236.55}]}"#).unwrap();
    let native = &law["native"];
    let schedule: [f64; 24] = std::array::from_fn(|hour| native["schedule"][hour].as_f64().unwrap());
    assert_eq!(schedule.iter().sum::<f64>() * 365.0, 4745.0);
    for case in law["cases"].as_array().unwrap() {
        let record = &case["record"];
        let mut model = test_model_single_zone();
        model.ideal_loads.clear();
        model.schedules.daily.push(DailySchedule { id: ScheduleId(7), hourly_values: schedule, interpolation: ScheduleInterpolation::Discrete, limits: None });
        model.mechanical_ventilations.push(MechanicalVentilation { id: EntityId(64), zone_id: EntityId(1), schedule_id: ScheduleId(7), design_flow_m3_s: record["design_flow_rate"].as_f64().unwrap(), fan_delta_pressure_pa: record["fan_pressure_rise"].as_f64().unwrap(), fan_total_efficiency: record["fan_total_efficiency"].as_f64().unwrap() });
        let config = SimulationConfig { warmup_days: 0, schedules: model.schedules.clone(), ..Default::default() };
        let operation = Operation::new(allocate_operation_id(), RevisionId(7), Generation(3), 11);
        let mut cancelled = NativeEnergyJob::from_preborn(EnergyJob::new(operation, model.clone(), config.clone()).expect("annual ventilation admission"));
        assert_eq!(fixture_step(&mut cancelled, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Cancelled), Seen::Cancelled);
        assert_eq!(cancelled.stage(), EnergyJobStage::Validate);
        close_owned_job(&mut cancelled);
        assert!(cancelled.terminal_is_empty());
        let result = crate::testing::run_preborn(model, config).expect("annual ventilation completion");
        let figures = LedgerFigures::read(&result.ledger.as_slice()).expect("published annual ledger");
        assert_eq!(figures.hours_filled, 8760);
        let fan: f64 = figures.meters.iter().filter(|meter| meter.end_use == EndUse::Fans && meter.carrier == Carrier::Electricity).map(|meter| meter.annual_kwh()).sum();
        let other_fan: f64 = figures.meters.iter().filter(|meter| meter.end_use == EndUse::Fans && meter.carrier != Carrier::Electricity).map(|meter| meter.annual_kwh()).sum();
        assert_eq!(other_fan, 0.0);
        let expected = case["powerW"].as_f64().unwrap() * 4745.0 / 1000.0;
        assert!((fan - expected).abs() < 1e-6, "{}: {fan} != {expected}", case["id"]);
        assert!((crate::results::ledger::end_use_kwh(&result.ledger, EndUse::Fans) - fan).abs() < 1e-9);
    }
}
