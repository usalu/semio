"""🧩 Assemble the detached typed export owner without changing public export routing."""
from pathlib import Path
D=Path(__file__).parent
contributor=(D/'central-air-cav-contributor.rs').read_text()
admission=(D/'central-air-typed-export-roundtrip.rs').read_text().replace('use super::*;\n','',1)
admission='\n'.join(line for line in admission.splitlines() if not line.startswith('//!'))+'\n'
patch=(D/'central-air-assembled-export.patch').read_text()
segment=patch.split('+// 🧩 Atomic export transaction for an admitted graph.\n',1)[1].split('*** Add File:',1)[0]
lines=[]
for line in segment.splitlines():
 assert line.startswith('+'),line
 lines.append(line[1:])
transaction='\n'.join(lines)+'\n'
a='''    let mut rows=cav_reference_objects(&plan)?;
    rows.push(("Schedule:Constant",admitted.always_on_schedule_name.clone(),Value::Object(Object::from_iter([field("schedule_type_limits_name",SCHEDULE_LIMITS_ANY),field("hourly_value",1.0)]))));'''
b='''    let rows=cav_reference_objects(&plan)?;'''
assert a in transaction;transaction=transaction.replace(a,b)
a='''    let schedule=existing.get("Schedule:Constant").and_then(|v|v.get(&admitted.setpoint_schedule_name)).ok_or("cav.schedule-owner")?;'''
b='''    let limits = existing.get("ScheduleTypeLimits").and_then(|v| v.get(SCHEDULE_LIMITS_ANY)).and_then(Value::as_object).ok_or("cav.schedule-owner")?;
    if limits.len() != 2 || limits.get("numeric_type").and_then(Value::as_str) != Some("Continuous") || limits.get("unit_type").and_then(Value::as_str) != Some("Dimensionless") { return Err("cav.schedule-owner"); }
    for name in [&admitted.availability_schedule_name, &admitted.always_on_schedule_name] {
        let row=existing.get("Schedule:Constant").and_then(|v|v.get(name)).ok_or("cav.schedule-owner")?;
        if row.get("hourly_value").and_then(Value::as_f64)!=Some(1.0) || row.get("schedule_type_limits_name").and_then(Value::as_str)!=Some(SCHEDULE_LIMITS_ANY) { return Err("cav.schedule-owner"); }
    }
    let schedule=existing.get("Schedule:Constant").and_then(|v|v.get(&admitted.setpoint_schedule_name)).ok_or("cav.schedule-owner")?;'''
assert a in transaction;transaction=transaction.replace(a,b)
(D/'central-air-export-owner.rs').write_text(contributor+'\n'+admission+'\n'+transaction)
print('PASS typed export owner reuses two existing constant-1 schedule records')
