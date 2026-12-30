//! 🧪️ Raw graph and post-commit ownership cases for the detached native importer.
use super::*;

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
fn raw_air_admission_matches_neutral_cases_and_commits_ownership() {
    let vectors = semio_framework_pack_json::parse(include_str!("🧫️cases.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let template = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let input = renamed(&renamed(&renamed(&template, "Central Run Switch", "Schedule 11"), "Central Supply Temperature", "Schedule 12"), "Central Always On", "Schedule 13");
    for row in vectors.get("cases").and_then(Value::as_array).unwrap() {
        let change = row.get("change").and_then(Value::as_str).unwrap();
        let mut document = input.clone();
        match change {
            "none" | "missing_native_schedule" | "conflicting_hvac" => {},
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
        let root = document.as_object().unwrap();
        let mut model = Model::default();
        let mut ignored = Vec::new();
        let schedules = decode_schedules(root, &mut model, &mut ignored);
        decode_zones(root, &mut model);
        if change == "missing_native_schedule" { model.schedules.constants.retain(|schedule| schedule.id != ScheduleId(11)); }
        if change == "conflicting_hvac" { model.thermostats.push(Thermostat { id: EntityId(6000), zone_id: EntityId(1), heating_setpoint_schedule_id: ScheduleId(11), cooling_setpoint_schedule_id: ScheduleId(12), heating_throttle_range_k: 0.0, cooling_throttle_range_k: 0.0 }); }
        let fan_name = if change == "case_renamed" { "cENTRAL fAN" } else { "Central Fan" };
        let adu_ref = if change == "adu_reference_case" { "cENTRAL aDU" } else { "Central ADU" };
        let mut notices = vec![notice("epjson.object.unknown-type", "Fan:ConstantVolume", fan_name, "original", "ursprünglich"), notice("epjson.zone-equipment.unsupported-type", "ZoneHVAC:AirDistributionUnit", adu_ref, "original", "ursprünglich"), notice("epjson.unrelated", "Fan:ConstantVolume", fan_name, "keep", "behalten")];
        let initial_count = notices.len();
        let staged = air_native_reader::stage(root, &schedules);
        let commit = row.get("commit").and_then(Value::as_bool).unwrap();
        let accepted = if commit {
            staged.and_then(|staged| air_native_commit::commit(staged, &mut model)).map(|ownership| air_native_commit::remove_owned_notices(&mut notices, &ownership)).is_ok()
        } else { false };
        assert_eq!(accepted, row.get("accepted").and_then(Value::as_bool).unwrap(), "{row:?}");
        if accepted {
            assert_eq!(model.air_loops.len(), 1); assert_eq!(model.setpoint_managers.len(), 1); assert_eq!(model.air_system_designs.len(), 1);
            let design = &model.air_system_designs[0]; assert_eq!(design.air_loop_id, EntityId(6000)); assert_eq!(design.id, EntityId(6001));
            assert_eq!(design.availability_schedule_id, ScheduleId(11)); assert_eq!(design.setpoint_manager_id, EntityId(6002));
            assert_eq!(design.fan_pressure_pa, 300.0); assert_eq!(design.terminals[0].supply_flow_m3_s, 0.5);
            assert_eq!(notices.len(), 1); assert_eq!(notices[0].code.as_str(), "epjson.unrelated");
        } else { assert!(model.air_loops.is_empty() && model.setpoint_managers.is_empty() && model.air_system_designs.is_empty()); assert_eq!(notices.len(), initial_count); }
    }
}

#[test]
fn public_import_preserves_unrelated_notices_and_refuses_extra_equipment() {
    let source = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = renamed(&renamed(&renamed(&source, "Central Run Switch", "Schedule 11"), "Central Supply Temperature", "Schedule 12"), "Central Always On", "Schedule 13");
    let accepted = decode_model(&document).unwrap();
    assert_eq!(accepted.model.air_loops.len(), 1);
    assert_eq!(accepted.model.air_system_designs.len(), 1);
    assert!(accepted.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system.identity-remapped"));
    assert!(accepted.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system.approximated"));
    assert!(accepted.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.object.unknown-type" && crate::export::report::object_of(notice).0 == "OtherEquipment"));
    assert!(!accepted.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.zone-equipment.unsupported-type" && crate::export::report::object_of(notice).0 == "ZoneHVAC:AirDistributionUnit"));
    let mut group = Object::new(); group.insert("Extra", Value::Object(Object::new())); object(&mut document, &[]).insert("Coil:Cooling:Water", Value::Object(group));
    let rejected = decode_model(&document).unwrap();
    assert!(rejected.model.air_loops.is_empty() && rejected.model.air_system_designs.is_empty());
    assert!(rejected.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.air-system-unsupported"));
    assert!(rejected.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.zone-equipment.unsupported-type" && crate::export::report::object_of(notice).0 == "ZoneHVAC:AirDistributionUnit"));
}
