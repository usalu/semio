//! 🧪️ Public EnergyPlus central-air import and diagnostic integration cases.
use semio_framework_pack_json::{Object, Value};
use semio_s_artifact_energy_model_import::epjson::decode_model;
use semio_s_artifact_energy_model_export::report::object_of;

fn renamed(value: &Value, old: &str, new: &str) -> Value {
    match value {
        Value::String(value) => Value::String(if value == old { new.to_string() } else { value.clone() }),
        Value::Array(values) => Value::Array(values.iter().map(|value| renamed(value, old, new)).collect()),
        Value::Object(object) => Value::Object(object.iter().map(|(key, value)| (if key == old { new.to_string() } else { key.to_string() }, renamed(value, old, new))).collect()),
        _ => value.clone(),
    }
}
fn object<'a>(value: &'a mut Value, path: &[&str]) -> &'a mut Object {
    let mut at = value;
    for key in path { at = at.as_object_mut().unwrap().get_mut(key).unwrap(); }
    at.as_object_mut().unwrap()
}
fn item<'a>(value: &'a mut Value, path: &[&str]) -> &'a mut Object {
    object(value, path).get_mut("equipment").unwrap().as_array_mut().unwrap()[0].as_object_mut().unwrap()
}

#[test]
fn public_air_graph_import_matches_neutral_vectors() {
    let vectors = semio_framework_pack_json::parse(include_str!("../🧪️tests/🧫️cases.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let template = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let input = renamed(&renamed(&renamed(&template, "Central Run Switch", "Schedule 11"), "Central Supply Temperature", "Schedule 12"), "Central Always On", "Schedule 13");
    let mut checked = 0;
    for row in vectors.get("cases").and_then(Value::as_array).unwrap() {
        if !row.get("commit").and_then(Value::as_bool).unwrap() { continue; }
        let change = row.get("change").and_then(Value::as_str).unwrap();
        let mut document = input.clone();
        match change {
            "none" => {},
            "missing_native_schedule" => { object(&mut document, &["Schedule:Constant"]).remove("Schedule 11"); },
            "conflicting_hvac" => {
                let mut dual = Object::new(); dual.insert("heating_setpoint_temperature_schedule_name", Value::from("Schedule 11")); dual.insert("cooling_setpoint_temperature_schedule_name", Value::from("Schedule 12"));
                let mut duals = Object::new(); duals.insert("Dual", Value::Object(dual)); object(&mut document, &[]).insert("ThermostatSetpoint:DualSetpoint", Value::Object(duals));
                let mut control = Object::new(); control.insert("zone_or_zonelist_name", Value::from("ZONE ONE")); control.insert("control_1_name", Value::from("Dual"));
                let mut controls = Object::new(); controls.insert("Control", Value::Object(control)); object(&mut document, &[]).insert("ZoneControl:Thermostat", Value::Object(controls));
            },
            "case_renamed" => document = renamed(&document, "Central Fan", "cENTRAL fAN"),
            "adu_reference_case" => { item(&mut document, &["ZoneHVAC:EquipmentList", "Central Zone Equipment"]).insert("zone_equipment_name", Value::from("cENTRAL aDU")); },
            "duplicate_node" => document = renamed(&document, "Central Terminal Inlet", "Central Zone Inlet"),
            "dangling_terminal" => { object(&mut document, &["ZoneHVAC:AirDistributionUnit", "Central ADU"]).insert("air_terminal_name", Value::from("Not present")); },
            "wrong_terminal_type" => { object(&mut document, &["ZoneHVAC:AirDistributionUnit", "Central ADU"]).insert("air_terminal_object_type", Value::from("AirTerminal:SingleDuct:ConstantVolume:Reheat")); },
            "duplicate_loop_case" => { object(&mut document, &["AirLoopHVAC"]).insert("CENTRAL LOOP", Value::Object(Object::new())); },
            "unknown_field" => { object(&mut document, &["Fan:ConstantVolume", "Central Fan"]).insert("unsupported_feature", Value::Bool(true)); },
            "extra_cooling" => { let mut group = Object::new(); group.insert("Extra", Value::Object(Object::new())); object(&mut document, &[]).insert("Coil:Cooling:Water", Value::Object(group)); },
            "numeric_schedule_alias" => { let mut fields = Object::new(); fields.insert("hourly_value", Value::from(1.0)); object(&mut document, &["Schedule:Constant"]).insert("schedule 011", Value::Object(fields)); },
            "invalid_schedule_number" => { let mut group = Object::new(); group.insert("Schedule 4294967296", Value::Object(Object::new())); object(&mut document, &[]).insert("Schedule:File", Value::Object(group)); },
            "foreign_schedule_alias" => { let mut group = Object::new(); group.insert("schedule 011", Value::Object(Object::new())); object(&mut document, &[]).insert("Schedule:File", Value::Object(group)); },
            "external_node_reference" => { object(&mut document, &["OtherEquipment", "Unrelated"]).insert("unknown_node_reference", Value::from("Central Terminal Inlet")); },
            "extra_fan" => { object(&mut document, &["Fan:ConstantVolume"]).insert("Extra", Value::Object(Object::new())); },
            "bad_fan_pressure" => { object(&mut document, &["Fan:ConstantVolume", "Central Fan"]).insert("pressure_rise", Value::from(f64::NAN)); },
            "bad_schedule_limits" => { object(&mut document, &["ScheduleTypeLimits", "Central Supply Temperature Limits"]).insert("upper_limit_value", Value::from(30.0)); },
            "dimensionless_limits" => { let limits = object(&mut document, &["ScheduleTypeLimits", "Central Any Number"]); limits.insert("numeric_type", Value::from("Continuous")); limits.insert("unit_type", Value::from("Dimensionless")); },
            "unusable_limits" => { object(&mut document, &["ScheduleTypeLimits", "Central Any Number"]).insert("lower_limit_value", Value::from(2.0)); },
            "malformed_zone_multiplier" => { object(&mut document, &["Zone", "ZONE ONE"]).insert("multiplier", Value::from("invalid")); },
            "extra_zone" => { let mut zone = Object::new(); zone.insert("multiplier", Value::from(1.0)); object(&mut document, &["Zone"]).insert("OTHER ZONE", Value::Object(zone)); },
            _ => panic!("unknown case: {change}"),
        }
        let result = decode_model(&document).unwrap();
        let accepted = !result.model.air_system_designs.is_empty();
        assert_eq!(accepted, row.get("accepted").and_then(Value::as_bool).unwrap(), "{row:?}");
        let remapped = result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system.identity-remapped");
        assert_eq!(remapped, accepted);
        assert_eq!(result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system.approximated"), accepted);
        assert!(result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.object.unknown-type" && object_of(notice).0 == "OtherEquipment"));
        if accepted {
            assert_eq!(result.model.air_loops.len(), 1);
            let design = &result.model.air_system_designs[0];
            assert_eq!(design.air_loop_id.0, 6000); assert_eq!(design.id.0, 6001); assert_eq!(design.setpoint_manager_id.0, 6002);
            assert_eq!(design.availability_schedule_id.0, 11); assert_eq!(design.fan_pressure_pa, 300.0);
            assert_eq!(design.terminals.len(), 1); assert_eq!(design.terminals[0].supply_flow_m3_s, 0.5);
            assert!(!result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.zone-equipment.unsupported-type" && object_of(notice).0 == "ZoneHVAC:AirDistributionUnit"));
        } else {
            assert!(result.model.air_loops.is_empty());
            assert!(result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system-unsupported"));
            assert!(result.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.zone-equipment.unsupported-type" && object_of(notice).0 == "ZoneHVAC:AirDistributionUnit"));
        }
        checked += 1;
    }
    assert_eq!(checked, vectors.get("cases").and_then(Value::as_array).unwrap().len() - 1);
}
