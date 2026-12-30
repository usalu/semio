//! 🧪 Draft source-bound public epJSON admission regressions; requires the unmounted typed bridge.
use super::*;
use crate::model::{AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, HeatSourceKind, ModelAirLoop, SetpointManager, SetpointManagerKind};
use crate::schedule::{ConstantSchedule, ScheduleId};

fn cav_model() -> Model {
    let mut model=crate::model::test_model_single_zone();
    model.people.clear(); model.lighting.clear(); model.equipment.clear(); model.infiltrations.clear();
    model.shading_surfaces.clear(); model.ideal_loads.clear(); model.zone_equipment.clear(); model.thermostats.clear();
    model.schedules.constants.clear(); model.schedules.daily.clear(); model.schedules.weekly.clear(); model.schedules.annual.clear(); model.schedules.time_series.clear();
    model.schedules.constants.push(ConstantSchedule{id:ScheduleId(11),value:1.0});
    model.schedules.constants.push(ConstantSchedule{id:ScheduleId(12),value:32.0});
    model.schedules.constants.push(ConstantSchedule{id:ScheduleId(13),value:1.0});
    let zone=model.zones[0].id;
    model.air_loops.push(ModelAirLoop{id:EntityId(6000),name:"Central Loop".into(),supply_node_id:1,return_node_id:2,design_supply_air_flow_m3_s:0.5,terminal_zone_ids:vec![zone]});
    model.setpoint_managers.push(SetpointManager{id:EntityId(6002),name:"Central Loop supply setpoint".into(),kind:SetpointManagerKind::Scheduled,schedule_id:Some(ScheduleId(12))});
    model.air_system_designs.push(AirSystemDesign{id:EntityId(6001),air_loop_id:EntityId(6000),availability_schedule_id:ScheduleId(11),setpoint_manager_id:EntityId(6002),minimum_supply_temperature_c:12.0,maximum_supply_temperature_c:36.0,fan_pressure_pa:300.0,fan_efficiency:0.6,heating:Some(AirHeatingCoilDesign{source:HeatSourceKind::Electricity,efficiency:1.0,capacity_w:100000.0}),cooling:None,economizer:None,heat_recovery_effectiveness:None,terminals:vec![AirTerminalDesign{zone_id:zone,supply_flow_m3_s:0.5,reheat:None}]});
    model
}

#[test]
fn admitted_reference_is_written_through_the_public_epjson_entry() {
    let model=cav_model();
    let model_json=semio_framework_pack_json::to_json_string(&model);
    let encoded=super::super::bridge::epjson_from_model_json(&model_json).expect("public strict export");
    assert!(encoded.contains("AirLoopHVAC"));
    assert!(crate::idf::idf_from_model_json(&model_json).is_err());
    let (document,diagnostics)=encode_model_with_diagnostics(&model);
    assert!(!diagnostics.iter().any(|d| d.code.as_str()=="epjson.air-system-design-unsupported"),"{diagnostics:?}");
    let root=document.as_object().unwrap();
    for kind in ["AirLoopHVAC","BranchList","Branch","Fan:ConstantVolume","Coil:Heating:Electric","SetpointManager:Scheduled","SetpointManager:MixedAir","ZoneHVAC:EquipmentConnections","ZoneHVAC:EquipmentList"] { assert!(root.get(kind).is_some(),"{kind}"); }
    let schedules=root.get("Schedule:Constant").and_then(Value::as_object).unwrap();
    assert_eq!(schedules.get("Schedule 12").and_then(|v|v.get("hourly_value")).and_then(Value::as_f64),Some(32.0));
    assert_eq!(schedules.get("Schedule 12").and_then(|v|v.get("schedule_type_limits_name")).and_then(Value::as_str),Some("Central Supply Temperature Limits"));
}

#[test]
fn unsupported_cav_fields_are_diagnosed_without_a_partial_graph() {
    for (name,mutate) in [
        ("flow",( |m: &mut Model| m.air_system_designs[0].terminals[0].supply_flow_m3_s=0.25 ) as fn(&mut Model)),
        ("bounds",|m: &mut Model| m.air_system_designs[0].maximum_supply_temperature_c=31.0),
        ("availability",|m: &mut Model| m.schedules.constants[0].value=0.5),
        ("missing manager",|m: &mut Model| m.setpoint_managers.clear()),
        ("node alias",|m: &mut Model| m.air_loops[0].return_node_id=1),
        ("shared schedule",|m: &mut Model| m.air_system_designs[0].availability_schedule_id=ScheduleId(12)),
        ("name collision",|m: &mut Model| m.zones[0].name="Central Fan".into()),
        ("duplicate schedule",|m: &mut Model| m.schedules.constants[2].id=ScheduleId(11)),
    ] {
        let mut model=cav_model();mutate(&mut model);
        let model_json=semio_framework_pack_json::to_json_string(&model);
        assert!(super::super::bridge::epjson_from_model_json(&model_json).is_err(),"{name} must refuse");
        let (document,diagnostics)=encode_model_with_diagnostics(&model);
        assert!(diagnostics.iter().any(|d| d.code.as_str()=="epjson.air-system-design-unsupported"),"{name} {diagnostics:?}");
        assert!(document.as_object().unwrap().get("AirLoopHVAC").is_none(),"{name} emitted partial graph");
    }
}

#[test]
fn nonfinite_fan_never_commits_a_graph() {
    let mut model=cav_model();
    model.air_system_designs[0].fan_efficiency=f64::NAN;
    let (document,diagnostics)=encode_model_with_diagnostics(&model);
    assert!(diagnostics.iter().any(|d| d.code.as_str()=="epjson.air-system-unsupported"));
    assert!(document.as_object().unwrap().get("AirLoopHVAC").is_none());
}
