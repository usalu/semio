"""🧩 Generate a detached shared-encoder diagnostic and public-bridge regression patch."""
from pathlib import Path
from difflib import unified_diff
HERE=Path(__file__).parent
BASE=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any')
encoder=BASE/'🧬️encoder/🦀️.rs';test=BASE/'🧪️tests/🔬️unit/🦀️.rs';fixture=BASE/'🧪️tests/🔬️unit/central-air-diagnostics.json'
old=encoder.read_text();anchor='    unwritten("RoomAirModel", model.room_air_models.iter().map(|row| id(row.zone_id)).collect());\n'
assert old.count(anchor)==1
new=old.replace(anchor,anchor+'''    for design in &model.air_system_designs {
        diagnostics.push(notice("epjson.air-system-design-unsupported", "AirSystemDesign", &id(design.id), "the central-air design cannot be represented in EnergyPlus export; save the complete model as native JSON", "die zentrale Lüftungsauslegung kann im EnergyPlus-Export nicht dargestellt werden; speichern Sie das vollständige Modell als natives JSON"));
    }
''')
test_old=test.read_text();assert 'fn central_air_diagnostics_cover_every_authored_design' not in test_old
addition='''
#[test]
fn central_air_diagnostics_cover_every_authored_design() {
    use crate::model::{AirSystemDesign, ModelAirLoop, SpaceList};
    use crate::schedule::ScheduleId;
    let rows = semio_framework_pack_json::parse(include_str!("central-air-diagnostics.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.get("cases").and_then(Value::as_array).unwrap() {
        let mut model = case("600");
        model.space_lists.push(SpaceList { id: EntityId(900), name: "Preserved list".into(), space_ids: Vec::new() });
        for id in row.get("loops").and_then(Value::as_array).unwrap() {
            let id = id.as_u64().unwrap() as u32;
            model.air_loops.push(ModelAirLoop { id: EntityId(id), name: format!("Central {id}"), supply_node_id: 1, return_node_id: 2, design_supply_air_flow_m3_s: 0.5, terminal_zone_ids: vec![model.zones[0].id] });
        }
        for id in row.get("designs").and_then(Value::as_array).unwrap() {
            model.air_system_designs.push(AirSystemDesign { id: EntityId(id.as_u64().unwrap() as u32), air_loop_id: EntityId(400), availability_schedule_id: ScheduleId(1), setpoint_manager_id: EntityId(402), minimum_supply_temperature_c: 12.0, maximum_supply_temperature_c: 36.0, fan_pressure_pa: 300.0, fan_efficiency: 0.6, heating: None, cooling: None, economizer: None, heat_recovery_effectiveness: None, terminals: Vec::new() });
        }
        let json = semio_framework_pack_json::to_json_string(&model);
        let output = epjson_diagnostics_json(&json).unwrap();
        let notices = semio_framework_pack_json::parse(&output, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let fields = |value: &Value| ["code", "kind", "name"].map(|key| value.get(key).and_then(Value::as_str).unwrap().to_string());
        let actual: Vec<_> = notices.as_array().unwrap().iter().filter(|notice| matches!(notice.get("kind").and_then(Value::as_str), Some("AirLoop" | "AirSystemDesign"))).map(fields).collect();
        let expected: Vec<_> = row.get("expected").and_then(Value::as_array).unwrap().iter().map(fields).collect();
        assert_eq!(actual, expected, "{row:?}");
        assert_eq!(notices.as_array().unwrap().iter().filter(|notice| notice.get("code").and_then(Value::as_str) == Some("epjson.entity.not-written") && notice.get("kind").and_then(Value::as_str) == Some("SpaceList") && notice.get("name").and_then(Value::as_str) == Some("Preserved list")).count(), 1);
        for notice in notices.as_array().unwrap().iter().filter(|notice| notice.get("kind").and_then(Value::as_str) == Some("AirSystemDesign")) {
            let text = notice.get("text").unwrap();
            assert!(text.get("en").and_then(Value::as_str).is_some_and(|s| !s.is_empty()));
            assert!(text.get("de").and_then(Value::as_str).is_some_and(|s| !s.is_empty()));
        }
        let refuse = !model.air_loops.is_empty() || !model.air_system_designs.is_empty();
        assert_eq!(epjson_from_model_json(&json).is_err(), refuse);
        assert_eq!(crate::idf::idf_from_model_json(&json).is_err(), refuse);
    }
}
'''
fixture_body=(HERE/'central-air-diagnostic.fixture.json').read_text()
def diff(old,new,path):return ''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path)))
patch=diff(old,new,encoder)+diff(test_old,test_old+addition,test)+''.join(unified_diff([],fixture_body.splitlines(True),fromfile='/dev/null',tofile='b/'+str(fixture)))
(HERE/'central-air-diagnostic-draft.patch').write_text(patch)
print('PASS exact source anchors and detached three-file patch')
