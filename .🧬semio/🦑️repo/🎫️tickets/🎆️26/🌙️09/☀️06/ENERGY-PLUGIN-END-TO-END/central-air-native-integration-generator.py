"""🧩 Derive an external public-import integration target from the shared neutral cases."""
from pathlib import Path
D=Path(__file__).parent
unit=(D/'central-air-native-reader-tests.rs').read_text()
helpers=unit[unit.index('fn renamed('):unit.index('\n#[test]')]
start=unit.index('        match change {');end=unit.index('        let root = document.as_object().unwrap();',start)
actions=unit[start:end]
actions=actions.replace('"none" | "missing_native_schedule" | "conflicting_hvac" => {},','''"none" => {},
            "missing_native_schedule" => { object(&mut document, &["Schedule:Constant"]).remove("Schedule 11"); },
            "conflicting_hvac" => {
                let mut dual = Object::new(); dual.insert("heating_setpoint_temperature_schedule_name", Value::from("Schedule 11")); dual.insert("cooling_setpoint_temperature_schedule_name", Value::from("Schedule 12"));
                let mut duals = Object::new(); duals.insert("Dual", Value::Object(dual)); object(&mut document, &[]).insert("ThermostatSetpoint:DualSetpoint", Value::Object(duals));
                let mut control = Object::new(); control.insert("zone_or_zonelist_name", Value::from("ZONE ONE")); control.insert("control_1_name", Value::from("Dual"));
                let mut controls = Object::new(); controls.insert("Control", Value::Object(control)); object(&mut document, &[]).insert("ZoneControl:Thermostat", Value::Object(controls));
            },''')
head='''//! 🧪️ Public EnergyPlus central-air import and diagnostic integration cases.
use semio_framework_pack_json::{Object, Value};
use semio_s_artifact_energy_model_import::epjson::decode_model;
use semio_s_artifact_energy_model_export::report::object_of;

'''
body='''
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
'''+actions+'''        let result = decode_model(&document).unwrap();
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
'''
(D/'central-air-native-integration.rs').write_text(head+helpers+body)
print('PASS public integration draft generated from shared case handlers')
