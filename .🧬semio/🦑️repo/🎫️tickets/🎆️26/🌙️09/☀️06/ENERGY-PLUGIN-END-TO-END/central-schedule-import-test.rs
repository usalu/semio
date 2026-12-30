//! 🗓️ Public epJSON import preserves valid schedule identity while skipping unresolved dependents.
use super::*;
use semio_framework_pack_json::{parse, JsonMemberPolicy};
#[test]
fn schedule_identity_controls_public_imported_rows() {
    let fixture=parse(include_str!("schedule-cases.json"),JsonMemberPolicy::Reject).unwrap();
    for case in fixture.get("cases").and_then(Value::as_array).unwrap() {
        let document=semio_framework_pack_json::to_string(case.get("document").unwrap());
        let imported=import_bytes(document.as_bytes()).unwrap();
        let numbers=|key: &str| case.get(key).and_then(Value::as_array).unwrap().iter().map(|v|v.as_u64().unwrap() as u32).collect::<Vec<_>>();
        let mut constants=imported.model.schedules.constants.iter().map(|v|v.id.0).collect::<Vec<_>>(); constants.sort();
        let mut lights=imported.model.lighting.iter().map(|v|v.schedule_id.0).collect::<Vec<_>>(); lights.sort();
        assert_eq!(constants,numbers("constantIds"),"{:?}",case.get("name"));
        assert_eq!(lights,numbers("lightScheduleIds"),"{:?}",case.get("name"));
        if let Some(expected)=case.get("peopleCount").and_then(Value::as_u64) { assert_eq!(imported.model.people.len(),expected as usize); }
        if let Some(expected)=case.get("thermostatCount").and_then(Value::as_u64) { assert_eq!(imported.model.thermostats.len(),expected as usize); }
        if let Some(expected)=case.get("invalidCompact").and_then(Value::as_u64) { assert_eq!(imported.diagnostics.iter().filter(|n|n.code.as_str()=="epjson.schedule.invalid-compact").count(),expected as usize); }
        for (key,code) in [("missing","epjson.schedule.reference-missing"),("ambiguous","epjson.schedule.ambiguous")] {
            assert_eq!(imported.diagnostics.iter().filter(|n|n.code.as_str()==code).count(),case.get(key).and_then(Value::as_u64).unwrap() as usize,"{:?}",case.get("name"));
        }
    }
}
