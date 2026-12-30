//! 🧪️ Detached public native central-air epJSON round-trip case.

#[test]
fn single_zone_electric_air_import_export_import() {
    let template = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let input = renamed(&renamed(&renamed(&template, "Central Run Switch", "Schedule 11"), "Central Supply Temperature", "Schedule 12"), "Central Always On", "Schedule 13");
    let first = decode_model(&input).expect("import reference graph");
    assert_eq!(first.model.air_system_designs.len(), 1);
    let native_json = semio_framework_pack_json::to_json_string(&first.model);
    let encoded = semio_s_artifact_energy_model_export::epjson::epjson_from_model_json(&native_json).expect("strict epJSON export");
    assert!(semio_s_artifact_energy_model_export::idf::idf_from_model_json(&native_json).is_err());
    let document = semio_framework_pack_json::parse(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let second = decode_model(&document).expect("reimport exported graph");
    for model in [&first.model, &second.model] {
        assert_eq!(model.zones.len(), 1);
        assert_eq!(model.zones[0].id.0, 1);
        assert_eq!(model.air_loops.len(), 1);
        assert_eq!(model.setpoint_managers.len(), 1);
        assert_eq!(model.air_system_designs.len(), 1);
        let air = &model.air_loops[0];
        let manager = &model.setpoint_managers[0];
        let design = &model.air_system_designs[0];
        assert_eq!((air.id.0, design.id.0, manager.id.0), (6000, 6001, 6002));
        assert_eq!((air.supply_node_id, air.return_node_id), (1, 2));
        assert_eq!(design.air_loop_id, air.id);
        assert_eq!(design.setpoint_manager_id, manager.id);
        assert_eq!(design.availability_schedule_id.0, 11);
        assert_eq!(manager.schedule_id.unwrap().0, 12);
        assert_eq!(air.terminal_zone_ids, vec![model.zones[0].id]);
        assert_eq!(design.terminals.len(), 1);
        assert_eq!(design.terminals[0].zone_id, model.zones[0].id);
        assert_eq!(air.design_supply_air_flow_m3_s, 0.5);
        assert_eq!(design.terminals[0].supply_flow_m3_s, 0.5);
        assert_eq!(design.fan_pressure_pa, 300.0);
        assert_eq!(design.fan_efficiency, 0.6);
        assert_eq!((design.minimum_supply_temperature_c, design.maximum_supply_temperature_c), (12.0, 36.0));
        let heat = design.heating.as_ref().unwrap();
        assert!(matches!(&heat.source, semio_s_plugin_energy_engine_model::HeatSourceKind::Electricity));
        assert_eq!((heat.capacity_w, heat.efficiency), (100000.0, 1.0));
        assert!(design.cooling.is_none() && design.economizer.is_none() && design.heat_recovery_effectiveness.is_none() && design.terminals[0].reheat.is_none());
        for (id, value) in [(11, 1.0), (12, 32.0), (13, 1.0)] {
            assert_eq!(model.schedules.constants.iter().find(|row| row.id.0 == id).map(|row| row.value), Some(value));
        }
    }
    assert!(second.diagnostics.iter().any(|n| n.code.as_str() == "epjson.air-system.identity-remapped"));
    assert!(second.diagnostics.iter().any(|n| n.code.as_str() == "epjson.air-system.approximated"));
    if let Some(path) = std::env::var_os("SEMIO_ENERGY_AIR_ROUNDTRIP_EPJSON") {
        std::fs::write(path, encoded).expect("write selected test artifact");
    }
}
