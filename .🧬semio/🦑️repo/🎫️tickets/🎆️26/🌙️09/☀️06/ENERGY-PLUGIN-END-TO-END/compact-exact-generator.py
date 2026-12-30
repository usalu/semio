"""🧩️ Generate the detached exact compact schedule patch against the current owner."""
from pathlib import Path
from difflib import unified_diff
ROOT=Path(__file__).parent
REL="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any"
owner=REL+"/🗓️schedules/🦀️.rs"
test=REL+"/🧪️tests/schedule-identity/🦀️.rs"
fixture=REL+"/🧪️tests/schedule-identity/compact-exact.json"
old=Path(owner).read_text()
helper='''/// 🕰️ Admits exactly representable complete-year daily profiles before assigning their identity.
fn exact_compact_day(items: &[Value]) -> bool {
    let (mut stage, mut last, mut pending, mut interpolated) = (0u8, 0usize, None, false);
    for item in items {
        let Some(entry) = row_text(item) else { return false };
        if let Some(end) = pending.take() {
            if entry.parse::<f64>().ok().is_none_or(|value| !value.is_finite()) { return false; }
            last = end;
            continue;
        }
        if stage == 0 {
            if !after(&entry, "Through").is_some_and(|date| date == "12/31") { return false; }
            stage = 1;
        } else if stage == 1 {
            if !after(&entry, "For").is_some_and(|days| days.eq_ignore_ascii_case("AllDays")) { return false; }
            stage = 2;
        } else if let Some(mode) = after(&entry, "Interpolate") {
            if interpolated || last != 0 || !mode.eq_ignore_ascii_case("No") { return false; }
            interpolated = true;
        } else if let Some(time) = after(&entry, "Until") {
            let mut parts = time.split(':');
            let (Some(hour), Some(minute), None) = (parts.next(), parts.next(), parts.next()) else { return false };
            let (hour, minute) = (hour.trim(), minute.trim());
            if hour.is_empty() || hour.len() > 2 || !hour.bytes().all(|c| c.is_ascii_digit()) || minute.is_empty() || minute.len() > 2 || !minute.bytes().all(|c| c.is_ascii_digit()) { return false; }
            let (Ok(hour), Ok(minute)) = (hour.parse::<usize>(), minute.parse::<usize>()) else { return false };
            if minute != 0 || hour > 24 || hour <= last { return false; }
            pending = Some(hour);
        } else { return false; }
    }
    stage == 2 && last == 24 && pending.is_none()
}

'''
anchor='/// 📅️ Decodes every schedule of the document into the model and returns their names.\n'
assert old.count(anchor)==1
new=old.replace(anchor,helper+anchor)
a='    let compacts: Vec<_> = compacts.iter().copied().filter(|(name, _)| !ambiguous(name)).collect();\n'
b='''    let compacts: Vec<_> = compacts.iter().copied().filter(|(name, _)| !ambiguous(name)).filter(|(name, fields)| {
        let items = fields.get("data").and_then(Value::as_array).map_or::<&[Value], _>(&[], Vec::as_slice);
        if exact_compact_day(items) { true } else {
            notices.push(notice("epjson.schedule.unsupported-compact", "Schedule:Compact", name, "The schedule is incomplete or cannot be represented exactly. It is skipped.", "Der Zeitplan ist unvollständig oder kann nicht exakt dargestellt werden. Er wird übersprungen."));
            false
        }
    }).collect();
'''
assert new.count(a)==1
new=new.replace(a,b)
oldtest=Path(test).read_text()
newtest=oldtest+'''
#[test]
fn exact_compact_public_import_preserves_zero_and_refuses_partial_schedules() {
    let fixture=parse(include_str!("compact-exact.json"),JsonMemberPolicy::Reject).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let rows=case["fields"].as_array().unwrap().iter().map(|value|format!(r#"{{"field":{}}}"#,semio_framework_pack_json::to_string(value))).collect::<Vec<_>>().join(",");
        let document=format!(r#"{{"Building":{{"Fixture":{{}}}},"Zone":{{"Zone A":{{}}}},"Schedule:Compact":{{"Schedule 0":{{"data":[{}]}}}},"Lights":{{"valid":{{"zone_or_zonelist_or_space_or_spacelist_name":"Zone A","schedule_name":"sChEdUlE 0","design_level_calculation_method":"Watts/Area","watts_per_floor_area":8.0}}}}}}"#,rows);
        let imported=import_bytes(document.as_bytes()).unwrap();
        let expected=case["hourly"].as_array();
        assert_eq!(imported.model.schedules.daily.len(),if expected.is_some() { 1 } else { 0 },"{:?}",case["name"]);
        assert_eq!(imported.model.lighting.len(),if expected.is_some() { 1 } else { 0 },"{:?}",case["name"]);
        if let Some(hours)=expected {
            let daily=&imported.model.schedules.daily[0];
            assert_eq!(daily.id.0,0);
            assert_eq!(imported.model.lighting[0].schedule_id.0,0);
            assert_eq!(daily.hourly_values.as_slice(),hours.iter().map(|v|v.as_f64().unwrap()).collect::<Vec<_>>().as_slice());
        } else {
            assert!(imported.model.schedules.constants.is_empty());
            assert!(imported.model.schedules.weekly.is_empty());
            assert!(imported.model.schedules.annual.is_empty());
            assert_eq!(imported.diagnostics.iter().filter(|n|n.code.as_str()=="epjson.schedule.unsupported-compact").count(),1);
            assert_eq!(imported.diagnostics.iter().filter(|n|n.code.as_str()=="epjson.schedule.reference-missing").count(),1);
        }
    }
}
'''
def diff(a,b,path):return ''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+path,tofile='b/'+path))
patch=diff(old,new,owner)+diff(oldtest,newtest,test)+''.join(unified_diff([], (ROOT/'compact-exact.fixture.json').read_text().splitlines(True),fromfile='/dev/null',tofile='b/'+fixture))
(ROOT/'compact-exact-detached.patch').write_text(patch)
print('PASS exact schedule patch prepared against current owner and public test')
